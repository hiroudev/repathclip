//! Settings persistence (JSON): a serde struct written to `settings.json`
//! under the app's config dir.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::Manager;

/// Generates a locally-unique id for items created on the Rust side (import
/// only — the frontend uses `crypto.randomUUID()` for everything it creates
/// itself). Timestamp + a per-process counter is enough; these ids never
/// need to be globally unique, just distinct from whatever's already in the
/// user's settings.json.
fn fresh_id(prefix: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("{prefix}-{ts}-{n}")
}

/// One find→replace rule applied to clipboard text, e.g. turning
/// `\\hoge\hoge\test.txt` into `\\fuga\hoge\test.txt`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Rule {
    pub id: String,
    pub find: String,
    pub replace: String,
    pub case_sensitive: bool,
    pub enabled: bool,
    /// References a `NotificationTemplate.id` in `Settings.notify_templates`.
    /// `None` (or an id that no longer resolves, e.g. the template was
    /// deleted) falls back to `Settings.notify_default_template`.
    pub notify_template_id: Option<String>,
}

impl Default for Rule {
    fn default() -> Self {
        Rule {
            id: String::new(),
            find: String::new(),
            replace: String::new(),
            case_sensitive: false,
            enabled: true,
            notify_template_id: None,
        }
    }
}

/// A named, reusable notification message. Multiple rules can point at the
/// same template id, so editing the template's text updates every rule that
/// references it at once — the "集約したメッセージ" requirement — instead of
/// each rule carrying its own copy of the wording.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct NotificationTemplate {
    pub id: String,
    pub name: String,
    /// May contain the placeholders `{find}` and `{replace}`, substituted
    /// with the matched rule's own find/replace text — see
    /// `render_notification`.
    pub template: String,
}

impl Default for NotificationTemplate {
    fn default() -> Self {
        NotificationTemplate { id: String::new(), name: String::new(), template: String::new() }
    }
}

/// Groups several old "spellings" of the same thing (e.g. three legacy
/// server names) that should all normalize to one `canonical` string before
/// the normal rule list runs. This is the alias mechanism: instead of
/// writing N rules that each map straight to the final target, write N
/// alias patterns → one canonical string, then a single ordinary `Rule`
/// whose `find` is that canonical string → the real final target. Editing
/// the final target then only touches that one downstream rule.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AliasGroup {
    pub id: String,
    pub name: String,
    pub patterns: Vec<String>,
    pub canonical: String,
    pub case_sensitive: bool,
    pub enabled: bool,
}

impl Default for AliasGroup {
    fn default() -> Self {
        AliasGroup {
            id: String::new(),
            name: String::new(),
            patterns: Vec::new(),
            canonical: String::new(),
            case_sensitive: false,
            enabled: true,
        }
    }
}

fn default_notify_template() -> String {
    "「{find}」を「{replace}」に置換しました".into()
}

/// Substitutes `{find}`/`{replace}` in a template string. Plain
/// `str::replace` is enough — no loops, no conditionals — since this is a
/// message template, not a general expression language.
pub fn render_notification(template: &str, find: &str, replace: &str) -> String {
    template.replace("{find}", find).replace("{replace}", replace)
}

/// Resolves the notification text for a rule that just matched: its own
/// template if `notify_template_id` points at one that still exists,
/// otherwise the app-wide default template.
pub fn resolve_notification(settings: &Settings, rule: &Rule) -> String {
    let template = rule
        .notify_template_id
        .as_ref()
        .and_then(|id| settings.notify_templates.iter().find(|t| &t.id == id))
        .map(|t| t.template.as_str())
        .unwrap_or(&settings.notify_default_template);
    render_notification(template, &rule.find, &rule.replace)
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: String,
    pub rules: Vec<Rule>,
    /// Normalization groups consulted before `rules` — see `AliasGroup`.
    pub alias_groups: Vec<AliasGroup>,
    /// When true the clipboard watcher does not apply any rule (tray
    /// "一時停止⇄再開" toggles this; the frontend also has a matching toggle).
    pub paused: bool,
    pub launch_at_login: bool,
    /// Master switch for the Windows toast shown after a successful
    /// replacement. Rule-level template choice still applies when this is
    /// on; when it's off, no toast is shown regardless of template.
    pub notify_enabled: bool,
    /// Fallback message for any rule whose `notify_template_id` is unset or
    /// no longer resolves. May contain `{find}`/`{replace}`.
    #[serde(default = "default_notify_template")]
    pub notify_default_template: String,
    /// Named templates rules can opt into via `Rule.notify_template_id`.
    pub notify_templates: Vec<NotificationTemplate>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "flex-light".into(),
            rules: Vec::new(),
            alias_groups: Vec::new(),
            paused: false,
            launch_at_login: true,
            notify_enabled: true,
            notify_default_template: default_notify_template(),
            notify_templates: Vec::new(),
        }
    }
}

fn config_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

pub fn load_settings(app: &tauri::AppHandle) -> Settings {
    let path = config_dir(app).join("settings.json");
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .unwrap_or_default()
}

pub fn save_settings(app: &tauri::AppHandle, settings: &Settings) -> Result<(), String> {
    let dir = config_dir(app);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join("settings.json"),
        serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(app: tauri::AppHandle) -> Settings {
    load_settings(&app)
}

#[tauri::command]
pub fn set_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    save_settings(&app, &settings)
}

/// One detected conflict between two rules, surfaced by the settings UI as a
/// warning badge — never blocks saving (a deliberate containment relationship
/// is legitimate, since "first match wins" makes rule order meaningful).
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RuleConflict {
    pub rule_id: String,
    pub conflicts_with_id: String,
    /// "duplicate" (identical find text) or "overlap" (one find is a
    /// substring of the other).
    pub kind: String,
}

fn norm(s: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        s.to_string()
    } else {
        s.to_lowercase()
    }
}

/// Pure so it's unit-testable: for every enabled-rule pair, flag identical or
/// containing `find` strings. Case sensitivity is evaluated per the *less*
/// strict of the two rules (if either rule ignores case, a case-insensitive
/// comparison is used) — a real ambiguity should never be hidden by two
/// rules each swearing they're case-sensitive about different casings.
pub fn detect_conflicts(rules: &[Rule]) -> Vec<RuleConflict> {
    let mut out = Vec::new();
    for i in 0..rules.len() {
        let a = &rules[i];
        if !a.enabled || a.find.is_empty() {
            continue;
        }
        for b in rules.iter().skip(i + 1) {
            if !b.enabled || b.find.is_empty() {
                continue;
            }
            let case_sensitive = a.case_sensitive && b.case_sensitive;
            let (na, nb) = (norm(&a.find, case_sensitive), norm(&b.find, case_sensitive));
            let kind = if na == nb {
                Some("duplicate")
            } else if na.contains(&nb) || nb.contains(&na) {
                Some("overlap")
            } else {
                None
            };
            if let Some(kind) = kind {
                out.push(RuleConflict {
                    rule_id: a.id.clone(),
                    conflicts_with_id: b.id.clone(),
                    kind: kind.into(),
                });
            }
        }
    }
    out
}

#[tauri::command]
pub fn get_rule_conflicts(rules: Vec<Rule>) -> Vec<RuleConflict> {
    detect_conflicts(&rules)
}

// ---- export / import ----
//
// The exported file carries only the *portable* configuration (rules, alias
// groups, notification templates) — not device-local bits like `paused` or
// `launchAtLogin`, which wouldn't make sense to hand to a coworker.

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RuleBundle {
    pub rules: Vec<Rule>,
    pub alias_groups: Vec<AliasGroup>,
    pub notify_templates: Vec<NotificationTemplate>,
}

#[tauri::command]
pub fn export_rules(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let s = load_settings(&app);
    let bundle = RuleBundle {
        rules: s.rules,
        alias_groups: s.alias_groups,
        notify_templates: s.notify_templates,
    };
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

/// Imports a bundle by *appending* it to the current settings (rather than
/// replacing), so importing never silently destroys rules the user already
/// has. Every id is re-minted on the way in — both to avoid colliding with
/// existing ids and because two independently-exported files could
/// otherwise reuse the same id for unrelated rules. `Rule.notify_template_id`
/// is remapped to the new template ids so cross-references inside the same
/// bundle survive the re-mint; a reference to a template NOT included in the
/// bundle is dropped (falls back to the importing app's default template)
/// rather than silently pointing at a random unrelated template.
#[tauri::command]
pub fn import_rules(app: tauri::AppHandle, path: String) -> Result<Settings, String> {
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let bundle: RuleBundle = serde_json::from_str(&text).map_err(|e| e.to_string())?;

    let mut s = load_settings(&app);

    let mut template_id_map: HashMap<String, String> = HashMap::new();
    for mut t in bundle.notify_templates {
        let new_id = fresh_id("tpl");
        template_id_map.insert(std::mem::replace(&mut t.id, new_id.clone()), new_id);
        s.notify_templates.push(t);
    }
    for mut g in bundle.alias_groups {
        g.id = fresh_id("alias");
        s.alias_groups.push(g);
    }
    for mut r in bundle.rules {
        r.id = fresh_id("rule");
        r.notify_template_id = r.notify_template_id.and_then(|old| template_id_map.get(&old).cloned());
        s.rules.push(r);
    }

    save_settings(&app, &s)?;
    Ok(s)
}

/// `async` so this dispatches to the async runtime's thread pool rather
/// than the main/event-loop thread — the dialog plugin's own docs warn
/// against calling `blocking_*` there, since it would freeze the whole UI
/// for as long as the dialog is open.
#[tauri::command]
pub async fn pick_export_path(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("repathclip-rules.json")
        .blocking_save_file()
        .map(|p| p.to_string())
}

#[tauri::command]
pub async fn pick_import_path(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file()
        .map(|p| p.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(id: &str, find: &str, case_sensitive: bool) -> Rule {
        Rule { id: id.into(), find: find.into(), replace: "x".into(), case_sensitive, enabled: true, ..Rule::default() }
    }

    #[test]
    fn flags_exact_duplicate() {
        let rules = vec![rule("a", "\\\\hoge\\hoge", false), rule("b", "\\\\hoge\\hoge", false)];
        let out = detect_conflicts(&rules);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].kind, "duplicate");
    }

    #[test]
    fn flags_containment_overlap() {
        let rules = vec![rule("a", "\\\\hoge\\hoge", false), rule("b", "\\\\hoge", false)];
        let out = detect_conflicts(&rules);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].kind, "overlap");
    }

    #[test]
    fn no_conflict_for_unrelated_rules() {
        let rules = vec![rule("a", "\\\\hoge\\hoge", false), rule("b", "\\\\fuga\\fuga", false)];
        assert!(detect_conflicts(&rules).is_empty());
    }

    #[test]
    fn disabled_rules_are_ignored() {
        let mut rules = vec![rule("a", "\\\\hoge", false), rule("b", "\\\\hoge", false)];
        rules[1].enabled = false;
        assert!(detect_conflicts(&rules).is_empty());
    }

    #[test]
    fn case_insensitive_when_either_rule_ignores_case() {
        let rules = vec![rule("a", "\\\\HOGE", true), rule("b", "\\\\hoge", false)];
        assert_eq!(detect_conflicts(&rules).len(), 1);
    }

    #[test]
    fn renders_placeholders() {
        let out = render_notification("{find} → {replace} に置換", "\\\\hoge", "\\\\fuga");
        assert_eq!(out, "\\\\hoge → \\\\fuga に置換");
    }

    #[test]
    fn resolves_named_template_over_default() {
        let mut s = Settings::default();
        s.notify_default_template = "default: {find}".into();
        s.notify_templates.push(NotificationTemplate {
            id: "t1".into(),
            name: "移行A".into(),
            template: "named: {find}".into(),
        });
        let r = Rule { notify_template_id: Some("t1".into()), find: "x".into(), ..Rule::default() };
        assert_eq!(resolve_notification(&s, &r), "named: x");
    }

    #[test]
    fn falls_back_to_default_when_template_id_missing() {
        let mut s = Settings::default();
        s.notify_default_template = "default: {find}".into();
        let r = Rule { notify_template_id: Some("gone".into()), find: "x".into(), ..Rule::default() };
        assert_eq!(resolve_notification(&s, &r), "default: x");
    }

    #[test]
    fn import_remaps_rule_and_template_ids_and_appends() {
        let bundle = RuleBundle {
            rules: vec![Rule {
                id: "old-rule".into(),
                find: "a".into(),
                replace: "b".into(),
                notify_template_id: Some("old-tpl".into()),
                ..Rule::default()
            }],
            alias_groups: vec![AliasGroup { id: "old-alias".into(), name: "g".into(), ..AliasGroup::default() }],
            notify_templates: vec![NotificationTemplate { id: "old-tpl".into(), name: "t".into(), template: "hi".into() }],
        };
        let json = serde_json::to_string(&bundle).unwrap();

        // Exercise the same remap logic `import_rules` uses, without a real
        // AppHandle (that command is Tauri-only and needs an app to test).
        let parsed: RuleBundle = serde_json::from_str(&json).unwrap();
        let mut s = Settings { rules: vec![Rule { id: "existing".into(), ..Rule::default() }], ..Settings::default() };

        let mut template_id_map: HashMap<String, String> = HashMap::new();
        for mut t in parsed.notify_templates {
            let new_id = fresh_id("tpl");
            template_id_map.insert(std::mem::replace(&mut t.id, new_id.clone()), new_id);
            s.notify_templates.push(t);
        }
        for mut g in parsed.alias_groups {
            g.id = fresh_id("alias");
            s.alias_groups.push(g);
        }
        for mut r in parsed.rules {
            r.id = fresh_id("rule");
            r.notify_template_id = r.notify_template_id.and_then(|old| template_id_map.get(&old).cloned());
            s.rules.push(r);
        }

        // The pre-existing rule survives (append, not replace)...
        assert_eq!(s.rules.len(), 2);
        assert_eq!(s.rules[0].id, "existing");
        // ...the imported rule got a fresh id, not "old-rule"...
        assert_ne!(s.rules[1].id, "old-rule");
        // ...and its template reference now points at the fresh template id.
        let new_tpl_id = s.notify_templates[0].id.clone();
        assert_ne!(new_tpl_id, "old-tpl");
        assert_eq!(s.rules[1].notify_template_id, Some(new_tpl_id));
    }
}
