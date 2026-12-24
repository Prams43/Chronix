use crate::recorder::ReplayRecorder;
use crate::settings::AppSettings;
use parking_lot::Mutex;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter};

/// Background process monitor (polls every 3s, ~0% CPU) that detects when Valorant
/// or any watched game launches/closes and automatically manages the Replay Buffer.
pub fn spawn_game_detector(
    app: AppHandle,
    settings: Arc<Mutex<AppSettings>>,
    recorder: Arc<Mutex<ReplayRecorder>>,
) {
    thread::spawn(move || {
        let mut sys = System::new();
        let mut last_seen_game_at: Option<Instant> = None;

        loop {
            thread::sleep(Duration::from_secs(3));

            let current_settings = settings.lock().clone();
            let enabled_games: Vec<(String, String)> = current_settings
                .watched_games
                .iter()
                .filter(|g| g.enabled)
                .map(|g| (g.name.clone(), g.process_name.to_lowercase()))
                .collect();

            if enabled_games.is_empty() {
                continue;
            }

            sys.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing(),
            );

            let mut detected_game: Option<String> = None;
            for proc in sys.processes().values() {
                let pname = proc.name().to_string_lossy().to_lowercase();
                if let Some((game_name, _)) = enabled_games.iter().find(|(_, target)| *target == pname) {
                    detected_game = Some(game_name.clone());
                    break;
                }
            }

            let mut rec = recorder.lock();
            let prev_game = rec.get_active_game();
            rec.set_active_game(detected_game.clone());

            if let Some(ref game_name) = detected_game {
                last_seen_game_at = Some(Instant::now());

                if current_settings.auto_record_games && !rec.is_running() {
                    if let Err(e) = rec.start(&current_settings, false) {
                        eprintln!("[Chronix GameDetector] Auto-start failed for {game_name}: {e}");
                    } else {
                        let _ = app.emit("recorder-status", rec.status());
                    }
                } else if prev_game.as_deref() != Some(game_name.as_str()) {
                    let _ = app.emit("recorder-status", rec.status());
                }
            } else {
                // Game closed: wait 10s grace period before auto-stopping (unless manually started)
                if current_settings.auto_record_games && rec.is_running() && !rec.manually_started {
                    let should_stop = last_seen_game_at
                        .map(|t| t.elapsed() >= Duration::from_secs(10))
                        .unwrap_or(false);
                    if should_stop {
                        rec.stop();
                        last_seen_game_at = None;
                        let _ = app.emit("recorder-status", rec.status());
                    }
                } else if prev_game.is_some() {
                    let _ = app.emit("recorder-status", rec.status());
                }
            }
        }
    });
}
