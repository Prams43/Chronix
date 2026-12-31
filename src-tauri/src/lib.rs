pub mod audio;
pub mod clips;
pub mod game_detector;
pub mod hotkey;
pub mod input_overlay;
pub mod mp4_writer;
pub mod native_capture;
pub mod native_encoder;
pub mod overlay_renderer;
pub mod recorder;
pub mod ring_buffer;
pub mod session_reel;
pub mod settings;
pub mod single_instance;
pub mod tray;
pub mod valorant_kill;
pub mod wgc_capture;

use clips::ClipItem;
use hotkey::HotkeyManager;
use input_overlay::InputOverlayTracker;
use native_capture::DisplayInfo;
use parking_lot::Mutex;
use recorder::{EncoderProbeResult, RecorderStatus, ReplayRecorder, SavedClipResult};
use settings::AppSettings;
use single_instance::InstanceGuard;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};

pub struct AppState {
    pub settings: Arc<Mutex<AppSettings>>,
    pub recorder: Arc<Mutex<ReplayRecorder>>,
    pub hotkeys: Arc<HotkeyManager>,
    pub overlay_tracker: Arc<InputOverlayTracker>,
    pub should_exit: Arc<AtomicBool>,
}

/// Subtle, clean two-tone WASAPI chime when a replay is saved (works on all headsets/speakers
/// even when Windows System Sounds is muted and when UI is closed in System Tray).
fn play_save_chime(success: bool) {
    #[cfg(target_os = "windows")]
    {
        thread::spawn(move || {
            if audio::play_chime_wasapi(success).is_err() {
                #[link(name = "kernel32")]
                extern "system" {
                    fn Beep(dw_freq: u32, dw_duration: u32) -> i32;
                }
                unsafe {
                    if success {
                        Beep(880, 70);
                        Beep(1175, 95);
                    } else {
                        Beep(320, 140);
                    }
                }
            }
        });
    }
}

pub fn save_replay_internal(
    app: &AppHandle,
    custom_seconds: Option<u64>,
) -> Result<SavedClipResult, String> {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().clone();
    let result = {
        let rec = state.recorder.lock();
        rec.save_replay(&settings, custom_seconds)
    };

    match &result {
        Ok(saved) => {
            play_save_chime(true);
            let _ = app.emit("clip-saved", saved);
        }
        Err(err) => {
            play_save_chime(false);
            let _ = app.emit("clip-save-error", err);
        }
    }

    result
}

// ---------------------------------------------------------------------------
// Tauri Commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> AppSettings {
    state.settings.lock().clone()
}

#[tauri::command]
fn set_hotkey_capture_paused(state: State<'_, AppState>, paused: bool) {
    state.hotkeys.set_paused(paused);
}

#[tauri::command]
fn set_overlay_preview_active(state: State<'_, AppState>, active: bool) {
    state.overlay_tracker.set_preview_active(active);
}

#[tauri::command]
async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut new_settings: AppSettings,
) -> Result<AppSettings, String> {
    new_settings.sanitize();

    let prev = state.settings.lock().clone();
    let hotkey_changed = prev.save_hotkey != new_settings.save_hotkey;
    let capture_params_changed = prev.fps != new_settings.fps
        || prev.bitrate_mbps != new_settings.bitrate_mbps
        || prev.encoder != new_settings.encoder
        || prev.codec != new_settings.codec
        || prev.scale_height != new_settings.scale_height
        || prev.stretch_to_16_9 != new_settings.stretch_to_16_9
        || prev.capture_method != new_settings.capture_method
        || prev.capture_display != new_settings.capture_display
        || prev.capture_system_audio != new_settings.capture_system_audio
        || prev.capture_mic != new_settings.capture_mic
        || (prev.system_volume - new_settings.system_volume).abs() > 0.01
        || (prev.mic_volume - new_settings.mic_volume).abs() > 0.01;

    if hotkey_changed {
        let canonical = state.hotkeys.set_hotkey(&new_settings.save_hotkey)?;
        new_settings.save_hotkey = canonical;
    }

    new_settings.save()?;
    *state.settings.lock() = new_settings.clone();

    let recorder_arc = state.recorder.clone();
    let settings_clone = new_settings.clone();
    let app_clone = app.clone();

    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let mut rec = recorder_arc.lock();
        rec.update_live_settings(&settings_clone);

        if rec.is_running() && capture_params_changed {
            let was_manual = rec.manually_started;
            rec.stop();
            rec.start(&settings_clone, was_manual)?;
        }
        let _ = app_clone.emit("recorder-status", rec.status());
        Ok(())
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))??;

    Ok(new_settings)
}

#[tauri::command]
fn get_status(state: State<'_, AppState>) -> RecorderStatus {
    state.recorder.lock().status()
}

#[tauri::command]
async fn start_buffer(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RecorderStatus, String> {
    let settings = state.settings.lock().clone();
    let recorder_arc = state.recorder.clone();
    let app_clone = app.clone();

    tauri::async_runtime::spawn_blocking(move || -> Result<RecorderStatus, String> {
        let mut rec = recorder_arc.lock();
        rec.start(&settings, true)?;
        let status = rec.status();
        let _ = app_clone.emit("recorder-status", &status);
        Ok(status)
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
async fn stop_buffer(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RecorderStatus, String> {
    let recorder_arc = state.recorder.clone();
    let app_clone = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let mut rec = recorder_arc.lock();
        rec.stop();
        let status = rec.status();
        let _ = app_clone.emit("recorder-status", &status);
        status
    })
    .await
    .map_err(|e| format!("Task join error: {e}"))
}

#[tauri::command]
async fn save_replay_now(
    app: AppHandle,
    custom_seconds: Option<u64>,
) -> Result<SavedClipResult, String> {
    tauri::async_runtime::spawn_blocking(move || save_replay_internal(&app, custom_seconds))
        .await
        .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
async fn finalize_reel_now(state: State<'_, AppState>) -> Result<Option<SavedClipResult>, String> {
    let recorder_arc = state.recorder.clone();
    tauri::async_runtime::spawn_blocking(move || recorder_arc.lock().finalize_reel_now())
        .await
        .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
async fn probe_system_encoders() -> Result<EncoderProbeResult, String> {
    tauri::async_runtime::spawn_blocking(recorder::probe_encoders)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_ffmpeg_auto() -> Result<EncoderProbeResult, String> {
    tauri::async_runtime::spawn_blocking(|| {
        recorder::ensure_ffmpeg_installed()?;
        Ok(recorder::probe_encoders())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn list_displays() -> Vec<DisplayInfo> {
    native_capture::list_displays()
}

#[tauri::command]
fn list_clips(state: State<'_, AppState>) -> Vec<ClipItem> {
    let dir = state.settings.lock().output_dir.clone();
    clips::list_clips(&dir)
}

#[tauri::command]
fn delete_clip(
    state: State<'_, AppState>,
    path: String,
    permanent: Option<bool>,
) -> Result<(), String> {
    let is_perm = permanent.unwrap_or_else(|| state.settings.lock().permanent_delete_clips);
    clips::delete_clip(&path, is_perm)
}

#[tauri::command]
fn delete_clips(
    state: State<'_, AppState>,
    paths: Vec<String>,
    permanent: Option<bool>,
) -> Result<usize, String> {
    let is_perm = permanent.unwrap_or_else(|| state.settings.lock().permanent_delete_clips);
    clips::delete_clips(&paths, is_perm)
}

#[tauri::command]
fn open_clips_folder(state: State<'_, AppState>, custom_dir: Option<String>) -> Result<(), String> {
    let dir = custom_dir
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| state.settings.lock().output_dir.clone());
    clips::open_folder(&dir)
}

#[tauri::command]
async fn pick_clips_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    initial_dir: Option<String>,
) -> Result<Option<String>, String> {
    let start_dir = initial_dir
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| state.settings.lock().output_dir.clone());

    #[cfg(target_os = "windows")]
    let owner_hwnd = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize);

    #[cfg(not(target_os = "windows"))]
    let owner_hwnd: Option<isize> = None;

    tauri::async_runtime::spawn_blocking(move || clips::pick_folder(&start_dir, owner_hwnd))
        .await
        .map_err(|e| format!("Task join error: {e}"))?
}

#[tauri::command]
async fn trim_clip(path: String, start_sec: f64, end_sec: f64) -> Result<ClipItem, String> {
    tauri::async_runtime::spawn_blocking(move || clips::trim_clip(&path, start_sec, end_sec))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn compress_for_discord(
    path: String,
    start_sec: Option<f64>,
    end_sec: Option<f64>,
) -> Result<ClipItem, String> {
    tauri::async_runtime::spawn_blocking(move || {
        clips::compress_for_discord(&path, start_sec, end_sec)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn export_vertical_clip(
    path: String,
    start_sec: Option<f64>,
    end_sec: Option<f64>,
) -> Result<ClipItem, String> {
    tauri::async_runtime::spawn_blocking(move || {
        clips::export_vertical_9_16(&path, start_sec, end_sec)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn hide_to_tray_zero_ram(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        // Destroys the WebView2 process completely while Rust daemon keeps running in tray!
        let _ = win.close();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 0. Single-instance guard: if Chronix is already running (even in tray), wake it & exit!
    let Some(instance_guard) = InstanceGuard::acquire_or_wake_existing() else {
        return;
    };

    let initial_settings = AppSettings::load();
    let hotkeys = Arc::new(HotkeyManager::new(&initial_settings.save_hotkey));
    let overlay_tracker = Arc::new(InputOverlayTracker::new());

    let state = AppState {
        settings: Arc::new(Mutex::new(initial_settings.clone())),
        recorder: Arc::new(Mutex::new(ReplayRecorder::new(
            initial_settings.clone(),
            overlay_tracker.clone(),
        ))),
        hotkeys: hotkeys.clone(),
        overlay_tracker: overlay_tracker.clone(),
        should_exit: Arc::new(AtomicBool::new(false)),
    };

    let settings_for_detector = state.settings.clone();
    let recorder_for_detector = state.recorder.clone();
    let recorder_for_ticker = state.recorder.clone();
    let recorder_for_cb = state.recorder.clone();
    let hotkeys_for_setup = hotkeys.clone();
    let overlay_tracker_for_setup = overlay_tracker.clone();

    let app = tauri::Builder::default()
        .manage(state)
        .setup(move |app| {
            let handle = app.handle().clone();

            // Wake listener so double-clicking Chronix.exe while in tray immediately reopens the window
            instance_guard.spawn_wake_listener(handle.clone());

            // Wire Valorant Auto-Clip save callback so UI + optional chime fire on every auto-clipped kill
            let cb_handle = handle.clone();
            recorder_for_cb
                .lock()
                .set_auto_clip_callback(Arc::new(move |saved, _label, silent| {
                    if !silent {
                        play_save_chime(true);
                    }
                    let _ = cb_handle.emit("clip-saved", &saved);
                }));

            // 1. System tray
            tray::setup_tray(&handle)?;

            // 2. Conflict-free Win32 GetAsyncKeyState global hotkey poller (works in Admin games too!)
            let hk_handle = handle.clone();
            hotkeys_for_setup.spawn_poller(move || {
                let _ = save_replay_internal(&hk_handle, None);
            });

            // 2b. Native Raw Input keyboard & mouse tracker (composites into recorded video only; screen stays clean!)
            overlay_tracker_for_setup.spawn(handle.clone());

            // 3. Background game process detector (Valorant, CS2, Point Blank, etc.)
            game_detector::spawn_game_detector(
                handle.clone(),
                settings_for_detector,
                recorder_for_detector,
            );

            // 4. Status telemetry ticker (only emits when WebView window is open)
            let ticker_handle = handle.clone();
            thread::spawn(move || loop {
                thread::sleep(Duration::from_secs(1));
                if ticker_handle.get_webview_window("main").is_some() {
                    let status = recorder_for_ticker.lock().status();
                    let _ = ticker_handle.emit("recorder-status", status);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_hotkey_capture_paused,
            set_overlay_preview_active,
            save_settings,
            get_status,
            start_buffer,
            stop_buffer,
            save_replay_now,
            finalize_reel_now,
            probe_system_encoders,
            install_ffmpeg_auto,
            list_displays,
            list_clips,
            delete_clip,
            delete_clips,
            open_clips_folder,
            pick_clips_folder,
            trim_clip,
            compress_for_discord,
            export_vertical_clip,
            hide_to_tray_zero_ram,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Chronix Tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            let state = app_handle.state::<AppState>();
            let keep_in_tray = state.settings.lock().minimize_to_tray_on_close;
            let explicit_quit = state.should_exit.load(Ordering::SeqCst);

            // Keep the ultra-light Rust daemon alive in the System Tray after WebView2 closes
            if keep_in_tray && !explicit_quit {
                api.prevent_exit();
            } else {
                state.recorder.lock().stop();
            }
        }
    });
}
