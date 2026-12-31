use crate::audio::{NativeAudioCapture, AAC_FRAME_SAMPLES, TARGET_SAMPLE_RATE};
use crate::input_overlay::InputOverlayTracker;
use crate::mp4_writer;
use crate::native_capture::{resolve_hmonitor_for_display, NativeGpuCapture, OverlayFrameRef};
use crate::native_encoder::{self, NativeAudioEncoder, NativeVideoEncoder};
use crate::overlay_renderer::{D2dOverlayRenderer, OverlayRenderSpec};
use crate::ring_buffer::{ReplayRingBuffer, RingBufferStats};
use crate::session_reel::{SessionReel, ValorantLogWatcher, ValorantMatchEvent};
use crate::settings::AppSettings;
use crate::valorant_kill::ValorantKillDetector;
use crate::wgc_capture::{find_foreground_monitor, WgcCapture};
use chrono::Local;
use parking_lot::Mutex;
use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const TICKS_PER_SEC: i64 = 10_000_000;

pub type AutoClipCallback = Arc<dyn Fn(SavedClipResult, String, bool) + Send + Sync>;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecorderStatus {
    pub is_recording: bool,
    pub active_encoder: Option<String>,
    pub active_capture_backend: Option<String>,
    pub active_game: Option<String>,
    pub ffmpeg_ready: bool,
    pub last_error: Option<String>,
    pub session_kills_detected: u32,
    pub session_auto_clips_saved: u32,
    pub reel_kills: u32,
    pub reel_segments: usize,
    pub reel_duration_sec: f64,
    pub buffer: RingBufferStats,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedClipResult {
    pub path: String,
    pub filename: String,
    pub size_bytes: u64,
    pub duration_hint_sec: f64,
    pub save_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncoderProbeResult {
    pub ffmpeg_ready: bool,
    pub ffmpeg_path: Option<String>,
    pub available_encoders: Vec<String>,
    pub recommended_encoder: String,
}

pub fn new_hidden_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Optional FFmpeg lookup (only used on-demand for Discord <10MB / 9:16 exports in ClipsView).
pub fn resolve_ffmpeg_path() -> Option<PathBuf> {
    if let Ok(output) = new_hidden_command("ffmpeg").arg("-version").output() {
        if output.status.success() {
            return Some(PathBuf::from("ffmpeg"));
        }
    }
    let sidecar_path = ffmpeg_sidecar::paths::ffmpeg_path();
    if sidecar_path.exists() {
        return Some(sidecar_path);
    }
    None
}

pub fn ensure_ffmpeg_installed() -> Result<PathBuf, String> {
    if let Some(p) = resolve_ffmpeg_path() {
        return Ok(p);
    }
    ffmpeg_sidecar::download::auto_download()
        .map_err(|e| format!("Failed downloading FFmpeg: {e}"))?;
    resolve_ffmpeg_path().ok_or_else(|| "FFmpeg downloaded but executable not found".to_string())
}

/// Probe native Windows Media Foundation Hardware Encoders (<20ms, zero FFmpeg!).
pub fn probe_encoders() -> EncoderProbeResult {
    let available = native_encoder::probe_native_encoders();
    let recommended = available
        .iter()
        .find(|n| {
            let l = n.to_lowercase();
            l.contains("intel") || l.contains("quick sync")
        })
        .or_else(|| available.first())
        .cloned()
        .unwrap_or_else(|| "Windows H.264 MFT".to_string());

    EncoderProbeResult {
        ffmpeg_ready: true,
        ffmpeg_path: Some("Native Windows Media Foundation".to_string()),
        available_encoders: available,
        recommended_encoder: recommended,
    }
}

struct HighResTimerGuard;
impl HighResTimerGuard {
    fn new() -> Self {
        #[cfg(target_os = "windows")]
        unsafe {
            windows::Win32::Media::timeBeginPeriod(1);
        }
        Self
    }
}
impl Drop for HighResTimerGuard {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        unsafe {
            windows::Win32::Media::timeEndPeriod(1);
        }
    }
}

pub struct ReplayRecorder {
    buffer: Arc<Mutex<ReplayRingBuffer>>,
    session_reel: Arc<Mutex<SessionReel>>,
    live_settings: Arc<Mutex<AppSettings>>,
    overlay_tracker: Arc<InputOverlayTracker>,
    want_recording: Arc<AtomicBool>,
    video_thread: Option<JoinHandle<()>>,
    audio_thread: Option<JoinHandle<()>>,
    active_encoder: Arc<Mutex<Option<String>>>,
    active_capture_backend: Arc<Mutex<Option<String>>>,
    active_game: Arc<Mutex<Option<String>>>,
    session_kills_detected: Arc<AtomicU32>,
    session_auto_clips_saved: Arc<AtomicU32>,
    on_auto_clip: Option<AutoClipCallback>,
    pub manually_started: bool,
    last_error: Arc<Mutex<Option<String>>>,
}

impl ReplayRecorder {
    pub fn new(initial_settings: AppSettings, overlay_tracker: Arc<InputOverlayTracker>) -> Self {
        let initial_lookback = initial_settings.lookback_seconds;
        Self {
            buffer: Arc::new(Mutex::new(ReplayRingBuffer::new(initial_lookback))),
            session_reel: Arc::new(Mutex::new(SessionReel::new())),
            live_settings: Arc::new(Mutex::new(initial_settings)),
            overlay_tracker,
            want_recording: Arc::new(AtomicBool::new(false)),
            video_thread: None,
            audio_thread: None,
            active_encoder: Arc::new(Mutex::new(None)),
            active_capture_backend: Arc::new(Mutex::new(None)),
            active_game: Arc::new(Mutex::new(None)),
            session_kills_detected: Arc::new(AtomicU32::new(0)),
            session_auto_clips_saved: Arc::new(AtomicU32::new(0)),
            on_auto_clip: None,
            manually_started: false,
            last_error: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_auto_clip_callback(&mut self, cb: AutoClipCallback) {
        self.on_auto_clip = Some(cb);
    }

    pub fn get_active_game(&self) -> Option<String> {
        self.active_game.lock().clone()
    }

    pub fn set_active_game(&self, game: Option<String>) {
        *self.active_game.lock() = game;
    }

    pub fn update_live_settings(&self, settings: &AppSettings) {
        *self.live_settings.lock() = settings.clone();
        self.buffer.lock().set_max_seconds(settings.lookback_seconds);
        self.overlay_tracker
            .set_recording_active(self.is_running() && settings.overlay_enabled);
    }

    pub fn update_lookback(&self, seconds: u64) {
        self.live_settings.lock().lookback_seconds = seconds;
        self.buffer.lock().set_max_seconds(seconds);
    }

    pub fn is_running(&self) -> bool {
        self.want_recording.load(Ordering::Relaxed)
    }

    pub fn status(&self) -> RecorderStatus {
        let stats = self.buffer.lock().stats();
        let (reel_kills, reel_segments, reel_duration_sec) = {
            let r = self.session_reel.lock();
            (
                r.total_kills,
                r.segment_count(),
                (r.total_duration_sec * 10.0).round() / 10.0,
            )
        };
        RecorderStatus {
            is_recording: self.is_running(),
            active_encoder: self.active_encoder.lock().clone(),
            active_capture_backend: self.active_capture_backend.lock().clone(),
            active_game: self.active_game.lock().clone(),
            ffmpeg_ready: true,
            last_error: self.last_error.lock().clone(),
            session_kills_detected: self.session_kills_detected.load(Ordering::Relaxed),
            session_auto_clips_saved: self.session_auto_clips_saved.load(Ordering::Relaxed),
            reel_kills,
            reel_segments,
            reel_duration_sec,
            buffer: stats,
        }
    }

    pub fn start(&mut self, settings: &AppSettings, manual: bool) -> Result<(), String> {
        if self.is_running() {
            if manual {
                self.manually_started = true;
            }
            return Ok(());
        }

        *self.live_settings.lock() = settings.clone();
        self.session_kills_detected.store(0, Ordering::Relaxed);
        self.session_auto_clips_saved.store(0, Ordering::Relaxed);

        let (out_w, out_h) = match settings.scale_height {
            720 => (1280u32, 720u32),
            1080 => (1920u32, 1080u32),
            1440 => (2560u32, 1440u32),
            0 => {
                // Native monitor resolution capped at 2K (2560x1440), even-aligned
                let displays = crate::native_capture::list_displays();
                let chosen = displays
                    .iter()
                    .find(|d| {
                        !settings.capture_display.eq_ignore_ascii_case("auto")
                            && d.id.eq_ignore_ascii_case(&settings.capture_display)
                    })
                    .or_else(|| displays.first());
                if let Some(d) = chosen {
                    let h = d.height.clamp(720, 1440) & !1;
                    let w = if settings.stretch_to_16_9 {
                        (((h as f64 * 16.0 / 9.0).round() as u32) & !1).min(2560)
                    } else {
                        ((d.width * h / d.height.max(1)) & !1).clamp(1280, 2560)
                    };
                    (w, h)
                } else {
                    (1920u32, 1080u32)
                }
            }
            _ => (1920u32, 1080u32),
        };
        let fps = settings.fps.clamp(30, 90);

        *self.last_error.lock() = None;
        self.buffer
            .lock()
            .configure_stream(out_w, out_h, fps, settings.lookback_seconds);

        let session_origin = Arc::new(Mutex::new(None::<Instant>));
        self.want_recording.store(true, Ordering::SeqCst);
        self.manually_started = manual;

        // 1. Spawn 100% Native GPU Video Capture + Hardware H.264 MFT + Valorant Auto-Kill Reel Engine
        let want_v = self.want_recording.clone();
        let buf_v = self.buffer.clone();
        let reel_v = self.session_reel.clone();
        let err_v = self.last_error.clone();
        let enc_name_arc = self.active_encoder.clone();
        let backend_arc = self.active_capture_backend.clone();
        let active_game_arc = self.active_game.clone();
        let live_cfg_arc = self.live_settings.clone();
        let kills_counter = self.session_kills_detected.clone();
        let autoclips_counter = self.session_auto_clips_saved.clone();
        let auto_clip_cb = self.on_auto_clip.clone();
        let overlay_tracker_v = self.overlay_tracker.clone();
        let origin_v = session_origin.clone();
        let settings_v = settings.clone();

        self.overlay_tracker
            .set_recording_active(settings.overlay_enabled);

        let (init_tx, init_rx) = std::sync::mpsc::channel::<Result<(), String>>();

        let video_thread = thread::spawn(move || {
            let _timer = HighResTimerGuard::new();
            native_encoder::init_com_and_mf();

            let use_wgc_window = settings_v.capture_method == "wgc-window";
            let use_wgc_monitor = settings_v.capture_method == "wgc-monitor";
            let use_wgc = use_wgc_window || use_wgc_monitor;

            let mut capture = match if use_wgc {
                NativeGpuCapture::new_for_wgc(
                    out_w,
                    out_h,
                    settings_v.stretch_to_16_9,
                    &settings_v.capture_display,
                )
            } else {
                NativeGpuCapture::new(
                    out_w,
                    out_h,
                    settings_v.stretch_to_16_9,
                    &settings_v.capture_display,
                )
            } {
                Ok(c) => c,
                Err(e) => {
                    *err_v.lock() = Some(e.clone());
                    let _ = init_tx.send(Err(e));
                    want_v.store(false, Ordering::SeqCst);
                    return;
                }
            };

            capture.target_fps = fps;

            let mut wgc_opt = if use_wgc {
                match WgcCapture::new(&capture.device) {
                    Ok(mut w) => {
                        let pref_hm = resolve_hmonitor_for_display(&settings_v.capture_display);
                        let _ = w.sync_target(use_wgc_window, &settings_v.watched_games, pref_hm);
                        Some(w)
                    }
                    Err(e) => {
                        *err_v.lock() = Some(e.clone());
                        let _ = init_tx.send(Err(e));
                        want_v.store(false, Ordering::SeqCst);
                        return;
                    }
                }
            } else {
                None
            };

            let mut encoder = match NativeVideoEncoder::new(
                &capture.device,
                out_w,
                out_h,
                fps,
                settings_v.bitrate_mbps,
                &settings_v.encoder,
            ) {
                Ok(e) => e,
                Err(e) => {
                    *err_v.lock() = Some(e.clone());
                    let _ = init_tx.send(Err(e));
                    want_v.store(false, Ordering::SeqCst);
                    return;
                }
            };

            let method_label = if use_wgc_window {
                "WGC Game Window"
            } else if use_wgc_monitor {
                "WGC Monitor"
            } else {
                "DXGI Zero-Copy"
            };
            let short_disp = capture
                .active_display_name
                .strip_prefix(r"\\.\")
                .unwrap_or(&capture.active_display_name);

            *enc_name_arc.lock() = Some(encoder.encoder_name.clone());
            *backend_arc.lock() = Some(format!(
                "{method_label} ({}, {short_disp}{})",
                if encoder.is_hardware { "GPU" } else { "CPU" },
                if settings_v.stretch_to_16_9 {
                    ", Stretch 16:9"
                } else {
                    ""
                }
            ));

            let _ = init_tx.send(Ok(()));

            let frame_dur_100ns = TICKS_PER_SEC / (fps as i64);
            let frame_interval = Duration::from_secs_f64(1.0 / (fps as f64));
            let mut frame_index: u64 = 0;

            let mut kill_detector = ValorantKillDetector::new();
            let mut log_watcher = ValorantLogWatcher::new();
            let mut overlay_renderer = D2dOverlayRenderer::new(&capture.device).ok();
            let mut last_roi_sample = Instant::now() - Duration::from_secs(1);
            let mut last_log_poll = Instant::now();
            let mut last_monitor_sync = Instant::now() - Duration::from_secs(2);
            let explicit_hmonitor = resolve_hmonitor_for_display(&settings_v.capture_display);

            while want_v.load(Ordering::Relaxed) {
                // Seamless GPU/display hot-recovery if Windows moved the primary monitor to another GPU
                // (e.g. NVIDIA Advanced Optimus / MUX Switch) or reset the device after Disable Monitor!
                if !use_wgc && capture.needs_full_recreate {
                    overlay_renderer = None;
                    thread::sleep(Duration::from_millis(250));
                    if let Ok(mut new_cap) = NativeGpuCapture::new(
                        out_w,
                        out_h,
                        settings_v.stretch_to_16_9,
                        &settings_v.capture_display,
                    ) {
                        new_cap.target_fps = fps;
                        if let Ok(new_enc) = NativeVideoEncoder::new(
                            &new_cap.device,
                            out_w,
                            out_h,
                            fps,
                            settings_v.bitrate_mbps,
                            &settings_v.encoder,
                        ) {
                            *enc_name_arc.lock() = Some(new_enc.encoder_name.clone());
                            overlay_renderer = D2dOverlayRenderer::new(&new_cap.device).ok();
                            capture = new_cap;
                            encoder = new_enc;
                        }
                    }
                    if capture.needs_full_recreate {
                        thread::sleep(Duration::from_millis(200));
                        continue;
                    }
                }

                // Sample the tiny top-right killfeed ROI at ~6.6Hz ONLY when Valorant Auto-Clip is active
                let cfg_now = live_cfg_arc.lock().clone();

                // Auto-follow whichever monitor hosts the active game window (2-monitor & RTX/AMD hybrid fix!)
                if !use_wgc && last_monitor_sync.elapsed() >= Duration::from_millis(750) {
                    last_monitor_sync = Instant::now();
                    if cfg_now.capture_display.eq_ignore_ascii_case("auto") {
                        capture.sync_target_monitor(find_foreground_monitor(&cfg_now.watched_games));
                    }
                }
                let is_valorant_active = active_game_arc
                    .lock()
                    .as_deref()
                    .map(|g| g.eq_ignore_ascii_case("VALORANT"))
                    .unwrap_or(false);
                let detect_enabled = cfg_now.auto_clip_valorant_kills
                    && (is_valorant_active || cfg_now.auto_clip_always_detect);
                let should_sample_roi =
                    detect_enabled && last_roi_sample.elapsed() >= Duration::from_millis(150);

                // Render studio-crisp Direct2D + DirectWrite overlay directly onto GPU texture
                // when enabled — the player's monitor stays 100% clean!
                let overlay_bundle = if cfg_now.overlay_enabled {
                    if let Some(ref mut d2d) = overlay_renderer {
                        let input_now = overlay_tracker_v.current_state();
                        let spec = OverlayRenderSpec::from_settings(&cfg_now);
                        if let Ok((tex, dirty)) = d2d.render_if_dirty(&input_now, &spec, out_h) {
                            let (dest_x, dest_y) = D2dOverlayRenderer::compute_dest_pos(
                                &spec,
                                out_w,
                                out_h,
                                d2d.width,
                                d2d.height,
                            );
                            Some((tex, d2d.width, d2d.height, dest_x, dest_y, dirty))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };

                let overlay_ref = overlay_bundle.as_ref().map(
                    |(tex, w, h, dest_x, dest_y, dirty)| OverlayFrameRef {
                        width: *w,
                        height: *h,
                        dest_x: *dest_x,
                        dest_y: *dest_y,
                        texture: tex,
                        dirty: *dirty,
                    },
                );

                let (tex_opt, roi_opt) = if let Some(ref mut wgc) = wgc_opt {
                    let _ = wgc.sync_target(
                        use_wgc_window,
                        &cfg_now.watched_games,
                        explicit_hmonitor,
                    );
                    match wgc.try_acquire_texture() {
                        Ok(Some(bgra_tex)) => capture
                            .process_external_bgra_frame(
                                &bgra_tex,
                                should_sample_roi,
                                overlay_ref.as_ref(),
                            )
                            .unwrap_or((None, None)),
                        _ => (
                            capture.last_nv12_frame_or_recomposite(overlay_ref.as_ref()),
                            None,
                        ),
                    }
                } else {
                    let dxgi_timeout_ms = if fps >= 90 { 4 } else { 8 };
                    match capture.capture_nv12_texture(
                        dxgi_timeout_ms,
                        should_sample_roi,
                        overlay_ref.as_ref(),
                    ) {
                        Ok(pair) => pair,
                        Err(_) => (None, None),
                    }
                };

                if roi_opt.is_some() {
                    last_roi_sample = Instant::now();
                }

                // Poll ShooterGame.log once per second (0% CPU, read-only) for exact Match End!
                let mut match_just_ended = false;
                if detect_enabled && last_log_poll.elapsed() >= Duration::from_secs(1) {
                    last_log_poll = Instant::now();
                    if log_watcher.poll() == ValorantMatchEvent::MatchEnded {
                        match_just_ended = true;
                    }
                    if let Some(ref mode) = log_watcher.detected_mode {
                        reel_v.lock().set_game_mode(mode);
                    }
                }

                // Run Vanguard-safe pixel-only Valorant killfeed detection (<0.05% CPU)
                if detect_enabled {
                    let mut pending = if let Some(ref roi) = roi_opt {
                        kill_detector.process_frame(
                            roi,
                            cfg_now.auto_clip_min_kills,
                            cfg_now.auto_clip_pre_seconds,
                            cfg_now.auto_clip_post_seconds,
                            cfg_now.lookback_seconds,
                        )
                    } else {
                        kill_detector.check_engagement_flush(
                            Instant::now(),
                            cfg_now.auto_clip_min_kills,
                            cfg_now.auto_clip_pre_seconds,
                            cfg_now.auto_clip_post_seconds,
                            cfg_now.lookback_seconds,
                        )
                    };

                    // If match just ended, immediately force-flush any final kill engagement!
                    if match_just_ended && pending.is_none() {
                        pending = kill_detector.check_engagement_flush(
                            Instant::now() + Duration::from_secs(30),
                            cfg_now.auto_clip_min_kills,
                            cfg_now.auto_clip_pre_seconds,
                            cfg_now.auto_clip_post_seconds,
                            cfg_now.lookback_seconds,
                        );
                    }

                    kills_counter.store(kill_detector.session_kills_detected, Ordering::Relaxed);

                    if let Some(auto_clip) = pending {
                        let (snap, buf_sec) = {
                            let guard = buf_v.lock();
                            (
                                guard.snapshot(Some(auto_clip.clip_seconds)),
                                guard.stats().buffered_seconds,
                            )
                        };

                        if cfg_now.auto_clip_combine_reel {
                            // 1-FILE HIGHLIGHT REEL MODE: spill segment to temp (~3ms, 0 MB RAM!)
                            let reel_arc = reel_v.clone();
                            let kc = auto_clip.kill_count;
                            if match_just_ended {
                                // Append synchronously before finalizing so the final kill is included!
                                let _ = reel_arc.lock().append_segment(&snap, kc);
                            } else {
                                thread::spawn(move || {
                                    if let Err(e) = reel_arc.lock().append_segment(&snap, kc) {
                                        eprintln!("[Rewind Reel] append error: {e}");
                                    }
                                });
                            }
                        } else {
                            // Separate clip per kill mode
                            autoclips_counter.fetch_add(1, Ordering::Relaxed);
                            let out_dir = PathBuf::from(&cfg_now.output_dir);
                            let label = auto_clip.label.clone();
                            let silent = cfg_now.auto_clip_silent;
                            let cb_opt = auto_clip_cb.clone();
                            let desired_sec = auto_clip.clip_seconds;

                            thread::spawn(move || {
                                let t0 = Instant::now();
                                let _ = std::fs::create_dir_all(&out_dir);
                                let ts = Local::now().format("%Y-%m-%d_%H-%M-%S");
                                let filename = format!("VALORANT_{label}_{ts}.mp4");
                                let output_path = out_dir.join(&filename);
                                match mp4_writer::write_snapshot_to_mp4(&snap, &output_path) {
                                    Ok(size_bytes) => {
                                        let saved = SavedClipResult {
                                            path: output_path.to_string_lossy().to_string(),
                                            filename,
                                            size_bytes,
                                            duration_hint_sec: (desired_sec as f64).min(buf_sec),
                                            save_ms: t0.elapsed().as_millis() as u64,
                                        };
                                        if let Some(cb) = cb_opt {
                                            cb(saved, label, silent);
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("[Rewind AutoClip] Failed writing {label} clip: {e}");
                                    }
                                }
                            });
                        }
                    }

                    // Match just finished! Automatically stitch ALL collected kills into 1 single MP4!
                    if match_just_ended && cfg_now.auto_clip_combine_reel && !reel_v.lock().is_empty()
                    {
                        let reel_arc = reel_v.clone();
                        let out_dir = PathBuf::from(&cfg_now.output_dir);
                        let cb_opt = auto_clip_cb.clone();
                        let autoclips_c = autoclips_counter.clone();
                        kill_detector.reset();

                        thread::spawn(move || {
                            let t0 = Instant::now();
                            match reel_arc.lock().finalize_to_mp4(&out_dir) {
                                Ok(Some((path, filename, size_bytes, kills, dur_sec))) => {
                                    autoclips_c.fetch_add(1, Ordering::Relaxed);
                                    let saved = SavedClipResult {
                                        path: path.to_string_lossy().to_string(),
                                        filename,
                                        size_bytes,
                                        duration_hint_sec: dur_sec,
                                        save_ms: t0.elapsed().as_millis() as u64,
                                    };
                                    if let Some(cb) = cb_opt {
                                        // Play subtle confirmation chime when the full match reel is ready!
                                        cb(saved, format!("{kills}K REEL"), false);
                                    }
                                }
                                Ok(None) => {}
                                Err(e) => eprintln!("[Rewind Reel] finalize error: {e}"),
                            }
                        });
                    }
                }

                let Some(nv12_tex) = tex_opt else {
                    thread::sleep(Duration::from_millis(8));
                    continue;
                };

                let origin = {
                    let mut guard = origin_v.lock();
                    *guard.get_or_insert_with(Instant::now)
                };

                // Use exact wall-clock timestamp shared with Audio thread so Video & Audio NEVER drift
                // even if actual capture FPS momentarily dips from 60 -> 54 fps during heavy fights!
                let pts_100ns = (origin.elapsed().as_nanos() / 100) as i64;

                match encoder.encode_frame(
                    &capture.context,
                    &nv12_tex,
                    pts_100ns,
                    frame_dur_100ns,
                    &want_v,
                ) {
                    Ok(samples) => {
                        if !samples.is_empty() {
                            let mut b = buf_v.lock();
                            for s in samples {
                                b.push_video(s);
                            }
                        }
                    }
                    Err(e) => {
                        *err_v.lock() = Some(format!("Native encoder error: {e}"));
                        break;
                    }
                }

                frame_index += 1;
                let target_elapsed = frame_interval.mul_f64(frame_index as f64);
                let now_elapsed = origin.elapsed();
                if target_elapsed > now_elapsed {
                    thread::sleep(target_elapsed - now_elapsed);
                } else if now_elapsed > target_elapsed + Duration::from_millis(80) {
                    frame_index = (now_elapsed.as_secs_f64() * (fps as f64)) as u64;
                }
            }

            want_v.store(false, Ordering::SeqCst);
            overlay_tracker_v.set_recording_active(false);
            *enc_name_arc.lock() = None;
            *backend_arc.lock() = None;
        });

        match init_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                let _ = video_thread.join();
                return Err(e);
            }
            Err(_) => {
                self.want_recording.store(false, Ordering::SeqCst);
                let _ = video_thread.join();
                return Err("Timeout inisialisasi Native GPU Encoder".into());
            }
        }

        // 2. Spawn 100% Native WASAPI + Media Foundation AAC-LC Audio Thread
        let audio_enabled = settings.capture_system_audio || settings.capture_mic;
        let audio_thread = if audio_enabled {
            let want_a = self.want_recording.clone();
            let buf_a = self.buffer.clone();
            let origin_a = session_origin.clone();
            let cap_sys = settings.capture_system_audio;
            let cap_mic = settings.capture_mic;
            let vol_sys = settings.system_volume;
            let vol_mic = settings.mic_volume;

            Some(thread::spawn(move || {
                let _timer = HighResTimerGuard::new();
                native_encoder::init_com_and_mf();

                let Ok(mut aac_enc) = NativeAudioEncoder::new() else {
                    eprintln!("[Rewind Audio] Windows AAC Encoder MFT unavailable");
                    return;
                };

                let mut audio_cap = NativeAudioCapture::start(cap_sys, cap_mic, vol_sys, vol_mic);

                let origin = loop {
                    if !want_a.load(Ordering::Relaxed) {
                        audio_cap.stop();
                        return;
                    }
                    if let Some(o) = *origin_a.lock() {
                        break o;
                    }
                    thread::sleep(Duration::from_millis(5));
                };

                audio_cap.flush();

                let aac_dur_100ns =
                    (AAC_FRAME_SAMPLES as i64 * TICKS_PER_SEC) / (TARGET_SAMPLE_RATE as i64);
                let mut total_audio_frames: u64 = 0;
                let mut pcm_buf = Vec::with_capacity(AAC_FRAME_SAMPLES * 4);

                while want_a.load(Ordering::Relaxed) {
                    let target_frames =
                        (origin.elapsed().as_secs_f64() * TARGET_SAMPLE_RATE as f64) as u64;

                    if target_frames < total_audio_frames + AAC_FRAME_SAMPLES as u64 {
                        thread::sleep(Duration::from_millis(4));
                        continue;
                    }

                    let mut blocks = 0;
                    while target_frames >= total_audio_frames + AAC_FRAME_SAMPLES as u64
                        && blocks < 4
                    {
                        let pts_100ns = (total_audio_frames as i64 * TICKS_PER_SEC)
                            / (TARGET_SAMPLE_RATE as i64);
                        audio_cap.pop_pcm_i16_bytes(AAC_FRAME_SAMPLES, &mut pcm_buf);

                        if let Ok(samples) = aac_enc.encode_pcm(&pcm_buf, pts_100ns, aac_dur_100ns)
                        {
                            if !samples.is_empty() {
                                let mut b = buf_a.lock();
                                for s in samples {
                                    b.push_audio(s);
                                }
                            }
                        }

                        total_audio_frames += AAC_FRAME_SAMPLES as u64;
                        blocks += 1;
                    }
                }

                audio_cap.stop();
            }))
        } else {
            None
        };

        self.video_thread = Some(video_thread);
        self.audio_thread = audio_thread;
        Ok(())
    }

    pub fn stop(&mut self) {
        self.want_recording.store(false, Ordering::SeqCst);
        self.overlay_tracker.set_recording_active(false);
        self.manually_started = false;

        if let Some(h) = self.video_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.audio_thread.take() {
            let _ = h.join();
        }

        // Auto-save any pending kill highlight reel so kills are never lost when stopping early!
        let _ = self.finalize_reel_now();

        *self.active_encoder.lock() = None;
        *self.active_capture_backend.lock() = None;
        self.buffer.lock().clear();
    }

    /// Manually stitch and save all kills collected in the current match into ONE single `.mp4` reel!
    pub fn finalize_reel_now(&self) -> Result<Option<SavedClipResult>, String> {
        let out_dir = PathBuf::from(&self.live_settings.lock().output_dir);
        let t0 = Instant::now();
        let res = self.session_reel.lock().finalize_to_mp4(&out_dir)?;
        if let Some((path, filename, size_bytes, kills, dur_sec)) = res {
            self.session_auto_clips_saved.fetch_add(1, Ordering::Relaxed);
            let saved = SavedClipResult {
                path: path.to_string_lossy().to_string(),
                filename,
                size_bytes,
                duration_hint_sec: dur_sec,
                save_ms: t0.elapsed().as_millis() as u64,
            };
            if let Some(ref cb) = self.on_auto_clip {
                cb(saved.clone(), format!("{kills}K REEL"), false);
            }
            Ok(Some(saved))
        } else {
            Ok(None)
        }
    }

    /// Snapshot the RAM Ring Buffer and write `.mp4` directly in **100% pure Rust** (<150ms, ZERO FFmpeg!).
    pub fn save_replay(
        &self,
        settings: &AppSettings,
        custom_seconds: Option<u64>,
    ) -> Result<SavedClipResult, String> {
        let start_time = Instant::now();

        let (snapshot, buffered_sec) = {
            let guard = self.buffer.lock();
            let stats = guard.stats();
            let snap = guard.snapshot(custom_seconds);
            (snap, stats.buffered_seconds)
        };

        if snapshot.video.is_empty() {
            return Err("Buffer masih kosong. Tunggu 2-3 detik setelah replay buffer aktif.".into());
        }

        let out_dir = PathBuf::from(&settings.output_dir);
        std::fs::create_dir_all(&out_dir)
            .map_err(|e| format!("Gagal membuat folder output: {e}"))?;

        let active_game = self.active_game.lock().clone();
        let prefix = active_game
            .as_deref()
            .unwrap_or("Replay")
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect::<String>();
        let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
        let filename = format!("{prefix}_{timestamp}.mp4");
        let output_path = out_dir.join(&filename);

        let size_bytes = mp4_writer::write_snapshot_to_mp4(&snapshot, &output_path)?;
        let save_ms = start_time.elapsed().as_millis() as u64;

        Ok(SavedClipResult {
            path: output_path.to_string_lossy().to_string(),
            filename,
            size_bytes,
            duration_hint_sec: custom_seconds
                .map(|s| (s as f64).min(buffered_sec))
                .unwrap_or(buffered_sec),
            save_ms,
        })
    }
}

impl Drop for ReplayRecorder {
    fn drop(&mut self) {
        self.stop();
    }
}
