//! Transparent, always-on-top, click-through Tauri v2 Input Overlay window manager.

use crate::settings::AppSettings;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};

/// Base logical dimensions of the overlay content at `scale = 1.0`.
pub fn compute_overlay_size(settings: &AppSettings) -> (f64, f64) {
    let kb_w = if settings.overlay_show_keyboard {
        if settings.overlay_compact_keys {
            246.0
        } else {
            344.0
        }
    } else {
        0.0
    };
    let mouse_w = if settings.overlay_show_mouse {
        136.0
    } else {
        0.0
    };
    let gap = if settings.overlay_show_keyboard && settings.overlay_show_mouse {
        18.0
    } else {
        0.0
    };
    let base_w = kb_w + gap + mouse_w + 32.0;
    let base_h = if settings.overlay_show_keyboard && !settings.overlay_compact_keys {
        244.0
    } else {
        214.0
    };

    let scale = settings.overlay_scale.clamp(0.5, 1.6) as f64;
    ((base_w * scale).ceil(), (base_h * scale).ceil())
}

/// Compute screen position from anchor preset or saved custom coordinates.
fn compute_overlay_position(app: &AppHandle, settings: &AppSettings, win_w: f64, win_h: f64) -> (f64, f64) {
    if settings.overlay_position == "custom" {
        return (settings.overlay_x as f64, settings.overlay_y as f64);
    }

    let (screen_w, screen_h) = primary_monitor_logical_size(app);
    let margin = 28.0;
    let bottom_margin = 58.0; // Clear Windows taskbar cleanly

    match settings.overlay_position.as_str() {
        "top-left" => (margin, margin),
        "top-right" => ((screen_w - win_w - margin).max(0.0), margin),
        "bottom-right" => (
            (screen_w - win_w - margin).max(0.0),
            (screen_h - win_h - bottom_margin).max(0.0),
        ),
        "bottom-center" => (
            ((screen_w - win_w) * 0.5).max(0.0),
            (screen_h - win_h - bottom_margin).max(0.0),
        ),
        _ => (margin, (screen_h - win_h - bottom_margin).max(0.0)), // bottom-left default
    }
}

fn primary_monitor_logical_size(app: &AppHandle) -> (f64, f64) {
    if let Ok(Some(mon)) = app.primary_monitor() {
        let size = mon.size();
        let sf = mon.scale_factor().max(1.0);
        return (size.width as f64 / sf, size.height as f64 / sf);
    }
    (1920.0, 1080.0)
}

/// Open, update, resize, reposition, or close the transparent overlay window based on `settings`.
pub fn sync_overlay_window(app: &AppHandle, settings: &AppSettings) {
    if !settings.overlay_enabled {
        if let Some(win) = app.get_webview_window("overlay") {
            let _ = win.close();
        }
        return;
    }

    let (win_w, win_h) = compute_overlay_size(settings);
    let (pos_x, pos_y) = compute_overlay_position(app, settings, win_w, win_h);

    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.set_size(LogicalSize::new(win_w, win_h));
        if settings.overlay_position != "custom" {
            let _ = win.set_position(LogicalPosition::new(pos_x, pos_y));
        }
        let _ = win.set_always_on_top(true);
        let _ = win.set_ignore_cursor_events(settings.overlay_locked);
        let _ = app.emit_to("overlay", "overlay-settings", settings);
        return;
    }

    let builder = WebviewWindowBuilder::new(
        app,
        "overlay",
        WebviewUrl::App("index.html?window=overlay".into()),
    )
    .title("Chronix Input Overlay")
    .inner_size(win_w, win_h)
    .position(pos_x, pos_y)
    .transparent(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .shadow(false)
    .focused(false);

    if let Ok(win) = builder.build() {
        let _ = win.set_ignore_cursor_events(settings.overlay_locked);
    }
}
