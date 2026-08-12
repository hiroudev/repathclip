//! Native tray icon + right-click menu: 設定 / 一時停止⇄再開 / 終了.
//! Left-click also opens the settings window — RepathClip has no other UI.

use std::sync::Arc;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::clipboard::ClipboardWatcher;
use crate::windows;

/// Kept in managed state so the click handler can flip the pause/resume
/// item's label live via `set_text` instead of rebuilding the whole menu.
pub struct TrayHandles {
    pub toggle_pause: MenuItem<tauri::Wry>,
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let settings_item = MenuItem::with_id(app, "settings", "設定", true, None::<&str>)?;
    let watcher = app.state::<Arc<ClipboardWatcher>>();
    let pause_label = if watcher.is_paused() { "変換を再開" } else { "変換を一時停止" };
    let toggle_pause_item =
        MenuItem::with_id(app, "toggle_pause", pause_label, true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(app, &[&settings_item, &toggle_pause_item, &sep1, &quit_item])?;

    app.manage(TrayHandles { toggle_pause: toggle_pause_item });

    TrayIconBuilder::new()
        .icon(app.default_window_icon().expect("no default window icon").clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = windows::show_settings(tray.app_handle().clone());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => {
                let _ = windows::show_settings(app.clone());
            }
            "toggle_pause" => {
                let watcher = app.state::<Arc<ClipboardWatcher>>();
                let now_paused = !watcher.is_paused();
                watcher.set_paused(now_paused);

                // Persist so the setting survives a restart and stays in
                // sync with the settings window's own toggle.
                let mut s = crate::settings::load_settings(app);
                s.paused = now_paused;
                let _ = crate::settings::save_settings(app, &s);

                if let Some(handles) = app.try_state::<TrayHandles>() {
                    let label = if now_paused { "変換を再開" } else { "変換を一時停止" };
                    let _ = handles.toggle_pause.set_text(label);
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}
