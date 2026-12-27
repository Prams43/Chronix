use crate::{save_replay_internal, AppState};
use std::sync::atomic::Ordering;
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// Open existing `main` window or recreate it from scratch (Zero-RAM tray architecture).
pub fn open_or_recreate_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }

    let _ = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Chronix: Instant Replay")
        .inner_size(1160.0, 760.0)
        .min_inner_size(920.0, 620.0)
        .center()
        .resizable(true)
        .build();
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItemBuilder::with_id("open", "Open Chronix").build(app)?;
    let save_item = MenuItemBuilder::with_id("save_replay", "Save Replay Now").build(app)?;
    let toggle_item =
        MenuItemBuilder::with_id("toggle_buffer", "Start / Stop Recording").build(app)?;
    let overlay_item =
        MenuItemBuilder::with_id("toggle_overlay", "Toggle Input Overlay").build(app)?;
    let folder_item = MenuItemBuilder::with_id("open_folder", "Open Clips Folder").build(app)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "Quit Chronix").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[
            &open_item,
            &save_item,
            &toggle_item,
            &overlay_item,
            &folder_item,
            &sep,
            &quit_item,
        ])
        .build()?;

    let icon = app
        .default_window_icon()
        .cloned()
        .expect("default window icon must exist");

    TrayIconBuilder::with_id("chronix-tray")
        .icon(icon)
        .tooltip("Chronix: Instant Replay")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open_or_recreate_main_window(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => open_or_recreate_main_window(app),
            "save_replay" => {
                let app_handle = app.clone();
                std::thread::spawn(move || {
                    let _ = save_replay_internal(&app_handle, None);
                });
            }
            "toggle_buffer" => {
                let state = app.state::<AppState>();
                let settings = state.settings.lock().clone();
                let mut rec = state.recorder.lock();
                if rec.is_running() {
                    rec.stop();
                } else {
                    let _ = rec.start(&settings, true);
                }
                let _ = app.emit("recorder-status", rec.status());
            }
            "toggle_overlay" => {
                let state = app.state::<AppState>();
                let updated = {
                    let mut cfg = state.settings.lock();
                    cfg.overlay_enabled = !cfg.overlay_enabled;
                    let clone = cfg.clone();
                    let _ = clone.save();
                    clone
                };
                crate::overlay_window::sync_overlay_window(app, &updated);
                let _ = app.emit_to("main", "settings-updated", &updated);
            }
            "open_folder" => {
                let state = app.state::<AppState>();
                let dir = state.settings.lock().output_dir.clone();
                let _ = crate::clips::open_folder(&dir);
            }
            "quit" => {
                let state = app.state::<AppState>();
                state.should_exit.store(true, Ordering::SeqCst);
                if let Some(ov) = app.get_webview_window("overlay") {
                    let _ = ov.close();
                }
                state.recorder.lock().stop();
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}
