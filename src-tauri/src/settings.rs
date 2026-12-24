use directories::UserDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EncoderPreference {
    Auto,
    Nvenc,
    Qsv,
    Amf,
    Cpu,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    H264,
    Hevc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedGame {
    pub name: String,
    pub process_name: String,
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

fn default_min_kills() -> u32 {
    1
}

fn default_pre_kill_sec() -> u64 {
    6
}

fn default_post_kill_sec() -> u64 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// How many seconds to keep in the RAM ring buffer (e.g. 30, 60, 180, 300).
    pub lookback_seconds: u64,
    /// Target capture FPS (30 or 60).
    pub fps: u32,
    /// Target video bitrate in Mbps (e.g. 8, 12, 16, 24).
    pub bitrate_mbps: u32,
    /// Hardware encoder preference.
    pub encoder: EncoderPreference,
    /// Video codec (h264 or hevc).
    pub codec: VideoCodec,
    /// Optional scale height (0 = native resolution, 1080 = 1080p, 720 = 720p).
    pub scale_height: u32,
    /// Stretch non-16:9 resolutions (e.g. 4:3 / 5:4 Valorant stretched res) to full 16:9 without black bars.
    #[serde(default = "default_true")]
    pub stretch_to_16_9: bool,
    /// Automatically clip VALORANT kill moments (100% Vanguard-safe pixel-only killfeed detection).
    #[serde(default = "default_true")]
    pub auto_clip_valorant_kills: bool,
    /// Minimum kills in one engagement to auto-save (1 = every kill for Deathmatch, 2 = 2K+, 3 = 3K+).
    #[serde(default = "default_min_kills")]
    pub auto_clip_min_kills: u32,
    /// Seconds to include BEFORE the first kill in an engagement.
    #[serde(default = "default_pre_kill_sec")]
    pub auto_clip_pre_seconds: u64,
    /// Seconds to wait AFTER the last kill (groups rapid multikills into 1 clip!).
    #[serde(default = "default_post_kill_sec")]
    pub auto_clip_post_seconds: u64,
    /// Silence confirmation beep on auto-clip saves so Deathmatch focus is never interrupted.
    #[serde(default = "default_true")]
    pub auto_clip_silent: bool,
    /// Also run killfeed detection outside VALORANT process (handy for testing on YouTube VODs).
    #[serde(default)]
    pub auto_clip_always_detect: bool,
    /// Combine all kills from a match/Deathmatch into ONE single highlight reel MP4 (true)
    /// instead of saving separate files per kill (false).
    #[serde(default = "default_true")]
    pub auto_clip_combine_reel: bool,
    /// Global shortcut string (e.g. "Alt+F8", "F8", "Ctrl+Shift+S").
    pub save_hotkey: String,
    /// Directory where saved MP4 clips are written.
    pub output_dir: String,
    /// Capture Windows desktop / game audio via WASAPI loopback.
    pub capture_system_audio: bool,
    /// Capture default microphone via WASAPI.
    pub capture_mic: bool,
    /// Desktop audio gain (0.0 ..= 1.5).
    pub system_volume: f32,
    /// Microphone gain (0.0 ..= 1.5).
    pub mic_volume: f32,
    /// Automatically start replay buffer when a watched game launches.
    pub auto_record_games: bool,
    /// Destroy WebView window on close so background RAM stays near zero.
    pub minimize_to_tray_on_close: bool,
    /// List of games monitored for auto-start.
    pub watched_games: Vec<WatchedGame>,
}

impl Default for AppSettings {
    fn default() -> Self {
        let default_dir = UserDirs::new()
            .and_then(|u| u.video_dir().map(|p| p.join("Chronix")))
            .unwrap_or_else(|| PathBuf::from("ChronixClips"));

        Self {
            lookback_seconds: 180, // 3 minutes default!
            fps: 60,
            bitrate_mbps: 12,
            encoder: EncoderPreference::Auto,
            codec: VideoCodec::H264,
            scale_height: 1080,
            stretch_to_16_9: true,
            auto_clip_valorant_kills: true,
            auto_clip_min_kills: 1,
            auto_clip_pre_seconds: 6,
            auto_clip_post_seconds: 3,
            auto_clip_silent: true,
            auto_clip_always_detect: false,
            auto_clip_combine_reel: true,
            save_hotkey: "Alt+F8".to_string(),
            output_dir: default_dir.to_string_lossy().to_string(),
            capture_system_audio: true,
            capture_mic: false,
            system_volume: 1.0,
            mic_volume: 1.0,
            auto_record_games: true,
            minimize_to_tray_on_close: true,
            watched_games: vec![
                WatchedGame {
                    name: "VALORANT".to_string(),
                    process_name: "VALORANT-Win64-Shipping.exe".to_string(),
                    enabled: true,
                },
                WatchedGame {
                    name: "Counter-Strike 2".to_string(),
                    process_name: "cs2.exe".to_string(),
                    enabled: true,
                },
                WatchedGame {
                    name: "Apex Legends".to_string(),
                    process_name: "r5apex.exe".to_string(),
                    enabled: true,
                },
                WatchedGame {
                    name: "League of Legends".to_string(),
                    process_name: "League of Legends.exe".to_string(),
                    enabled: true,
                },
                WatchedGame {
                    name: "Overwatch 2".to_string(),
                    process_name: "Overwatch.exe".to_string(),
                    enabled: true,
                },
            ],
        }
    }
}

impl AppSettings {
    pub fn config_path() -> PathBuf {
        let base = directories::ProjectDirs::from("com", "chronix", "Chronix")
            .map(|p| p.config_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let _ = fs::create_dir_all(&base);
        base.join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut parsed) = serde_json::from_str::<Self>(&raw) {
                parsed.sanitize();
                let _ = fs::create_dir_all(&parsed.output_dir);
                return parsed;
            }
        }
        let defaults = Self::default();
        let _ = fs::create_dir_all(&defaults.output_dir);
        let _ = defaults.save();
        defaults
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed creating config dir: {e}"))?;
        }
        let _ = fs::create_dir_all(&self.output_dir);
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed serializing settings: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("Failed writing settings: {e}"))?;
        Ok(())
    }

    pub fn sanitize(&mut self) {
        self.lookback_seconds = self.lookback_seconds.clamp(15, 600);
        self.fps = if self.fps <= 30 { 30 } else { 60 };
        self.bitrate_mbps = self.bitrate_mbps.clamp(2, 50);
        self.system_volume = self.system_volume.clamp(0.0, 2.0);
        self.mic_volume = self.mic_volume.clamp(0.0, 2.0);
        self.auto_clip_min_kills = self.auto_clip_min_kills.clamp(1, 5);
        self.auto_clip_pre_seconds = self.auto_clip_pre_seconds.clamp(2, 30);
        self.auto_clip_post_seconds = self.auto_clip_post_seconds.clamp(2, 15);
        if self.save_hotkey.trim().is_empty() {
            self.save_hotkey = "Alt+F8".to_string();
        }
    }

    /// Estimated RAM footprint in megabytes for the configured lookback duration & bitrate.
    pub fn estimated_ram_mb(&self) -> f64 {
        // Video bitrate (Mbps -> MB/s = / 8) + ~0.192 Mbps audio (~0.024 MB/s) + ~8% MPEG-TS overhead
        let bytes_per_sec = ((self.bitrate_mbps as f64) / 8.0 + 0.024) * 1.08;
        bytes_per_sec * (self.lookback_seconds as f64)
    }
}
