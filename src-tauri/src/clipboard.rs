//! Clipboard watcher: polls the clipboard for text changes and rewrites it
//! in place when a rule matches. `arboard` is used for the get/set-clipboard
//! calls — a small, well-maintained cross-platform clipboard crate.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::settings::{self, AliasGroup, Rule, Settings};

/// Case-sensitive: exact substring replace-all. `None` if `find` isn't
/// present (so the caller can tell "no match" from "matched but produced
/// identical text", though the latter can't actually happen here).
fn replace_all_cs(text: &str, find: &str, replace: &str) -> Option<String> {
    if find.is_empty() || !text.contains(find) {
        return None;
    }
    Some(text.replace(find, replace))
}

/// Case-insensitive replace-all, ASCII-only comparison. UNC paths and server
/// names are ASCII, so a byte-window `eq_ignore_ascii_case` scan is enough
/// and sidesteps the length-changing hazards of `str::to_lowercase()` on
/// non-ASCII input.
fn replace_all_ci(text: &str, find: &str, replace: &str) -> Option<String> {
    if find.is_empty() {
        return None;
    }
    let bytes = text.as_bytes();
    let needle = find.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut found_any = false;
    while i < bytes.len() {
        if i + needle.len() <= bytes.len() && bytes[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            out.push_str(replace);
            i += needle.len();
            found_any = true;
        } else {
            // Advance one char at a time to stay on UTF-8 boundaries.
            let ch = text[i..].chars().next().expect("i is a valid char boundary");
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    if found_any {
        Some(out)
    } else {
        None
    }
}

fn replace_all(text: &str, find: &str, replace: &str, case_sensitive: bool) -> Option<String> {
    if case_sensitive {
        replace_all_cs(text, find, replace)
    } else {
        replace_all_ci(text, find, replace)
    }
}

/// Stage 1 of the alias pipeline: rewrites every alias pattern that
/// appears in `text` to its group's `canonical` string, so several old
/// spellings of the same thing collapse to one string before the ordinary
/// rule list (stage 2) ever runs. Every enabled group/pattern that matches
/// is applied (unlike `apply_rules`'s first-match-wins) since alias groups
/// normalize independent axes of the text (e.g. a server-name group and an
/// unrelated share-name group), not competing interpretations of the same
/// span.
fn normalize_aliases(text: &str, groups: &[AliasGroup]) -> String {
    let mut out = text.to_string();
    for g in groups {
        if !g.enabled || g.canonical.is_empty() {
            continue;
        }
        for pattern in &g.patterns {
            if pattern.is_empty() {
                continue;
            }
            if let Some(next) = replace_all(&out, pattern, &g.canonical, g.case_sensitive) {
                out = next;
            }
        }
    }
    out
}

/// Runs the full pipeline: alias normalization, then the first enabled rule
/// (in list order) whose `find` appears in the *normalized* text wins —
/// every occurrence of THAT rule's `find` is replaced, other rules are
/// never consulted. This is the "先勝ち" (first-match-wins) policy the
/// settings UI's conflict warnings are built around.
///
/// If alias normalization changed the text but no rule ends up matching the
/// result, this returns `None` rather than leaving the (meaningless to the
/// user) canonical placeholder text on the clipboard — alias groups are an
/// invisible authoring convenience, never something that should leak into
/// clipboard content on its own.
///
/// Pure/no I/O so it's directly unit-testable. Returns the rewritten text
/// plus a clone of the rule that matched (the caller needs it to resolve
/// the notification template).
pub fn apply_rules(text: &str, rules: &[Rule], alias_groups: &[AliasGroup]) -> Option<(String, Rule)> {
    let normalized = normalize_aliases(text, alias_groups);
    for r in rules {
        if !r.enabled || r.find.is_empty() {
            continue;
        }
        if let Some(new_text) = replace_all(&normalized, &r.find, &r.replace, r.case_sensitive) {
            return Some((new_text, r.clone()));
        }
    }
    None
}

pub struct ClipboardWatcher {
    paused: AtomicBool,
}

impl ClipboardWatcher {
    pub fn new(initially_paused: bool) -> Self {
        ClipboardWatcher { paused: AtomicBool::new(initially_paused) }
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }
}

const POLL_INTERVAL: Duration = Duration::from_millis(400);

/// Runs forever on a background thread. Tracks the last text it has seen
/// (whether typed by the user or written by this watcher itself) so that
/// writing a replacement back to the clipboard never gets re-read as a "new"
/// external change on the following tick — that's what prevents an infinite
/// replace loop, not a sequence-number check.
pub fn spawn_watcher(watcher: Arc<ClipboardWatcher>, app: AppHandle) {
    std::thread::spawn(move || {
        let mut clipboard = match arboard::Clipboard::new() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("RepathClip: failed to open clipboard: {e}");
                return;
            }
        };
        let mut last_seen: Option<String> = clipboard.get_text().ok();

        loop {
            std::thread::sleep(POLL_INTERVAL);

            let text = match clipboard.get_text() {
                Ok(t) => t,
                Err(_) => continue, // non-text clipboard content (image, files, ...)
            };
            if last_seen.as_deref() == Some(text.as_str()) {
                continue;
            }
            last_seen = Some(text.clone());

            if watcher.is_paused() {
                continue;
            }

            let s: Settings = settings::load_settings(&app);
            if let Some((new_text, rule)) = apply_rules(&text, &s.rules, &s.alias_groups) {
                if clipboard.set_text(new_text.clone()).is_ok() {
                    last_seen = Some(new_text);
                    if s.notify_enabled {
                        notify_replacement(&app, &settings::resolve_notification(&s, &rule));
                    }
                }
            }
        }
    });
}

fn notify_replacement(app: &AppHandle, body: &str) {
    let result = app
        .notification()
        .builder()
        .title("RepathClip")
        .body(body)
        .show();
    if let Err(e) = result {
        eprintln!("RepathClip: failed to show notification: {e}");
    }
}

#[tauri::command]
pub fn set_watcher_paused(app: AppHandle, paused: bool) {
    app.state::<Arc<ClipboardWatcher>>().set_paused(paused);
}

#[tauri::command]
pub fn is_watcher_paused(app: AppHandle) -> bool {
    app.state::<Arc<ClipboardWatcher>>().is_paused()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{AliasGroup, Rule};

    fn rule(find: &str, replace: &str, case_sensitive: bool) -> Rule {
        Rule { id: "r".into(), find: find.into(), replace: replace.into(), case_sensitive, enabled: true, ..Rule::default() }
    }

    fn apply(text: &str, rules: &[Rule]) -> Option<String> {
        apply_rules(text, rules, &[]).map(|(t, _)| t)
    }

    #[test]
    fn replaces_matching_rule() {
        let rules = vec![rule("\\\\hoge\\hoge", "\\\\fuga\\hoge", false)];
        let out = apply("\\\\hoge\\hoge\\test.txt", &rules);
        assert_eq!(out, Some("\\\\fuga\\hoge\\test.txt".to_string()));
    }

    #[test]
    fn no_match_returns_none() {
        let rules = vec![rule("\\\\hoge\\hoge", "\\\\fuga\\hoge", false)];
        assert_eq!(apply("hello world", &rules), None);
    }

    #[test]
    fn first_matching_rule_wins() {
        let rules = vec![
            rule("\\\\hoge\\hoge", "\\\\fuga\\hoge", false),
            rule("\\\\hoge", "\\\\other", false),
        ];
        let out = apply("\\\\hoge\\hoge\\test.txt", &rules);
        assert_eq!(out, Some("\\\\fuga\\hoge\\test.txt".to_string()));
    }

    #[test]
    fn disabled_rule_is_skipped() {
        let mut rules = vec![rule("\\\\hoge", "\\\\fuga", false)];
        rules[0].enabled = false;
        assert_eq!(apply("\\\\hoge\\test.txt", &rules), None);
    }

    #[test]
    fn case_insensitive_matches_regardless_of_case() {
        let rules = vec![rule("\\\\HOGE\\hoge", "\\\\fuga\\hoge", false)];
        let out = apply("\\\\hoge\\HOGE\\test.txt", &rules);
        assert_eq!(out, Some("\\\\fuga\\hoge\\test.txt".to_string()));
    }

    #[test]
    fn case_sensitive_requires_exact_case() {
        let rules = vec![rule("\\\\HOGE\\hoge", "\\\\fuga\\hoge", true)];
        assert_eq!(apply("\\\\hoge\\HOGE\\test.txt", &rules), None);
    }

    #[test]
    fn replaces_all_occurrences() {
        let rules = vec![rule("hoge", "fuga", false)];
        let out = apply("hoge and HOGE again", &rules);
        assert_eq!(out, Some("fuga and fuga again".to_string()));
    }

    fn alias(name: &str, patterns: &[&str], canonical: &str) -> AliasGroup {
        AliasGroup {
            id: name.into(),
            name: name.into(),
            patterns: patterns.iter().map(|s| s.to_string()).collect(),
            canonical: canonical.into(),
            case_sensitive: false,
            enabled: true,
        }
    }

    #[test]
    fn multi_stage_alias_group_feeds_into_final_rule() {
        let groups = vec![alias(
            "hoge-servers",
            &["\\\\hoge-old1", "\\\\hoge-old2", "\\\\hoge-old3"],
            "{hoge-canonical}",
        )];
        let rules = vec![rule("{hoge-canonical}", "\\\\fuga", false)];

        for variant in ["\\\\hoge-old1", "\\\\hoge-old2", "\\\\hoge-old3"] {
            let text = format!("{variant}\\share\\test.txt");
            let out = apply_rules(&text, &rules, &groups);
            assert_eq!(out.map(|(t, _)| t), Some("\\\\fuga\\share\\test.txt".to_string()), "variant {variant}");
        }
    }

    #[test]
    fn alias_normalization_alone_never_touches_clipboard_without_a_final_rule() {
        // No downstream rule consumes the canonical placeholder — the
        // canonical string must never leak into the result.
        let groups = vec![alias("hoge-servers", &["\\\\hoge-old1"], "{hoge-canonical}")];
        let out = apply_rules("\\\\hoge-old1\\share\\test.txt", &[], &groups);
        assert_eq!(out, None);
    }

    #[test]
    fn disabled_alias_group_is_ignored() {
        let mut groups = vec![alias("hoge-servers", &["\\\\hoge-old1"], "{hoge-canonical}")];
        groups[0].enabled = false;
        let rules = vec![rule("{hoge-canonical}", "\\\\fuga", false)];
        assert_eq!(apply_rules("\\\\hoge-old1\\test.txt", &rules, &groups), None);
    }

    #[test]
    fn notification_uses_the_matched_rule() {
        let rules = vec![rule("\\\\hoge", "\\\\fuga", false)];
        let (_, matched) = apply_rules("\\\\hoge\\test.txt", &rules, &[]).unwrap();
        assert_eq!(matched.find, "\\\\hoge");
        assert_eq!(matched.replace, "\\\\fuga");
    }
}
