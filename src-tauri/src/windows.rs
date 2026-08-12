//! Show/hide for RepathClip's single window (the settings window — there is
//! no separate main window; the app's only real "screen" is its rule list).
//! Declared in `tauri.conf.json` with `visible: false` and always exists —
//! this module only ever shows/hides/focuses it, never creates or destroys.

use tauri::{AppHandle, Manager, WebviewWindow};

fn settings_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window("settings")
        .ok_or_else(|| "no settings window".to_string())
}

#[tauri::command]
pub fn show_settings(app: AppHandle) -> Result<(), String> {
    let win = settings_window(&app)?;
    if win.is_minimized().map_err(|e| e.to_string())? {
        win.unminimize().map_err(|e| e.to_string())?;
    }
    win.show().map_err(|e| e.to_string())?;
    win.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hide_settings(app: AppHandle) -> Result<(), String> {
    settings_window(&app)?.hide().map_err(|e| e.to_string())
}
