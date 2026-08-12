mod clipboard;
mod settings;
mod tray;
mod windows;

use std::sync::Arc;

use tauri::Manager;

use clipboard::ClipboardWatcher;

/// Sets the process's AppUserModelID so Windows toast notifications are
/// attributed to RepathClip instead of whatever shell launched it (in dev,
/// `tauri dev`/`cargo run` otherwise leaves the notification identified by
/// the parent console host — e.g. "PowerShell" — since the app itself never
/// registered an identity). Matches `identifier` in `tauri.conf.json`. An
/// installed build additionally gets a Start Menu shortcut + registry
/// entry from the bundler, which is what makes the toast show RepathClip's
/// name and icon rather than just a bare, unregistered AUMID string — this
/// call alone fixes the *misattribution*, not the friendly name/icon.
#[cfg(windows)]
fn set_app_user_model_id() {
    // `::` prefix required: this crate's own `windows` module (src/windows.rs,
    // the settings-window show/hide commands) would otherwise shadow the
    // `windows` crate for an unqualified path.
    use ::windows::core::HSTRING;
    use ::windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(&HSTRING::from("com.repathclip.app"));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(windows)]
    set_app_user_model_id();

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::set_settings,
            settings::get_rule_conflicts,
            settings::export_rules,
            settings::import_rules,
            settings::pick_export_path,
            settings::pick_import_path,
            clipboard::set_watcher_paused,
            clipboard::is_watcher_paused,
            windows::show_settings,
            windows::hide_settings,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let s = settings::load_settings(&handle);

            let watcher = Arc::new(ClipboardWatcher::new(s.paused));
            app.manage(watcher.clone());

            tray::build_tray(&handle)?;

            // `settings.json` is the single source of truth for
            // launch-at-login — reconcile the actual Windows startup entry
            // to match it on every launch (fresh installs default `true`
            // but nothing has ever called `enable()` yet).
            {
                use tauri_plugin_autostart::ManagerExt;
                let autolaunch = handle.autolaunch();
                let currently_enabled = autolaunch.is_enabled().unwrap_or(false);
                if s.launch_at_login && !currently_enabled {
                    let _ = autolaunch.enable();
                } else if !s.launch_at_login && currently_enabled {
                    let _ = autolaunch.disable();
                }
            }

            clipboard::spawn_watcher(watcher, handle.clone());

            // RepathClip is a background utility — it always starts hidden
            // in the tray; the settings window only appears on demand.
            if let Some(settings_window) = handle.get_webview_window("settings") {
                let settings_for_events = settings_window.clone();
                settings_window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = settings_for_events.hide();
                    }
                });
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building RepathClip")
        .run(|_app_handle, event| {
            // The settings window's CloseRequested handler above turns
            // "close" into "hide". `ExitRequested` fires for both that
            // natural "all windows closed" path (code: None) AND explicit
            // `AppHandle::exit()` calls (code: Some(_), from the tray's
            // "終了") — only the code-less case gets vetoed here.
            if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}
