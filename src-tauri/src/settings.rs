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

fn default_capture_method() -> String {
    "dxgi".to_string()
}

fn default_capture_display() -> String {
    "auto".to_string()
}

fn default_overlay_style() -> String {
    "slant-wire".to_string()
}

fn default_overlay_keyboard_style() -> String {
    "slant-wire".to_string()
}

fn default_overlay_mouse_style() -> String {
    "tapered-wire".to_string()
}

fn default_overlay_scale() -> f32 {
    1.0
}

fn default_overlay_opacity() -> f32 {
    0.92
}

fn default_overlay_position() -> String {
    "bottom-left".to_string()
}

fn default_overlay_x() -> i32 {
    28
}

fn default_overlay_y() -> i32 {
    520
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
    /// Video capture backend: "dxgi" (zero-copy display), "wgc-monitor" (Windows Graphics Capture monitor),
    /// or "wgc-window" (Windows Graphics Capture active game window — prevents desktop-behind-game on RTX/Optimus).
    #[serde(default = "default_capture_method")]
    pub capture_method: String,
    /// Target monitor device name (e.g. "\\\\.\\DISPLAY1") or "auto" to follow the active game monitor.
    #[serde(default = "default_capture_display")]
    pub capture_display: String,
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
    /// Show live transparent always-on-top keyboard & mouse input overlay.
    #[serde(default)]
    pub overlay_enabled: bool,
    /// Legacy combined style field kept for smooth migration of older settings.json files.
    #[serde(default = "default_overlay_style")]
    pub overlay_style: String,
    /// Independent keyboard overlay visual style (10 built-in styles).
    #[serde(default)]
    pub overlay_keyboard_style: String,
    /// Independent mouse overlay visual style (10 built-in styles).
    #[serde(default)]
    pub overlay_mouse_style: String,
    /// When true, deleting clips permanently removes files instead of moving them to Windows Recycle Bin.
    #[serde(default)]
    pub permanent_delete_clips: bool,
    /// Scale multiplier (0.5 ..= 1.6).
    #[serde(default = "default_overlay_scale")]
    pub overlay_scale: f32,
    /// Overall overlay opacity (0.35 ..= 1.0).
    #[serde(default = "default_overlay_opacity")]
    pub overlay_opacity: f32,
    /// Show keyboard section on the overlay.
    #[serde(default = "default_true")]
    pub overlay_show_keyboard: bool,
    /// Show mouse silhouette + buttons on the overlay.
    #[serde(default = "default_true")]
    pub overlay_show_mouse: bool,
    /// Show live mouse movement direction indicator / radar on the mouse.
    #[serde(default = "default_true")]
    pub overlay_show_mouse_radar: bool,
    /// Use compact WASD-focused key layout instead of full FPS key cluster.
    #[serde(default)]
    pub overlay_compact_keys: bool,
    /// Anchor preset ("bottom-left", "bottom-right", "top-left", "top-right", "bottom-center", "custom").
    #[serde(default = "default_overlay_position")]
    pub overlay_position: String,
    /// Custom screen X coordinate when unlocked & dragged.
    #[serde(default = "default_overlay_x")]
    pub overlay_x: i32,
    /// Custom screen Y coordinate when unlocked & dragged.
    #[serde(default = "default_overlay_y")]
    pub overlay_y: i32,
    /// Click-through lock: true passes clicks straight to the game, false allows dragging.
    #[serde(default = "default_true")]
    pub overlay_locked: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            lookback_seconds: 180, // 3 minutes default!
            fps: 60,
            bitrate_mbps: 12,
            encoder: EncoderPreference::Auto,
            codec: VideoCodec::H264,
            scale_height: 1080,
            stretch_to_16_9: true,
            capture_method: default_capture_method(),
            capture_display: default_capture_display(),
            auto_clip_valorant_kills: true,
            auto_clip_min_kills: 1,
            auto_clip_pre_seconds: 6,
            auto_clip_post_seconds: 3,
            auto_clip_silent: true,
            auto_clip_always_detect: false,
            auto_clip_combine_reel: true,
            save_hotkey: "Alt+F8".to_string(),
            output_dir: Self::default_output_dir(),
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
            overlay_enabled: false,
            overlay_style: default_overlay_style(),
            overlay_keyboard_style: default_overlay_keyboard_style(),
            overlay_mouse_style: default_overlay_mouse_style(),
            permanent_delete_clips: false,
            overlay_scale: default_overlay_scale(),
            overlay_opacity: default_overlay_opacity(),
            overlay_show_keyboard: true,
            overlay_show_mouse: true,
            overlay_show_mouse_radar: true,
            overlay_compact_keys: false,
            overlay_position: default_overlay_position(),
            overlay_x: default_overlay_x(),
            overlay_y: default_overlay_y(),
            overlay_locked: true,
        }
    }
}

impl AppSettings {
    pub fn default_output_dir() -> String {
        UserDirs::new()
            .and_then(|u| u.video_dir().map(|p| p.join("Chronix")))
            .unwrap_or_else(|| PathBuf::from("ChronixClips"))
            .to_string_lossy()
            .to_string()
    }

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
        fs::create_dir_all(&self.output_dir)
            .map_err(|e| format!("Invalid or inaccessible clips folder '{}': {e}", self.output_dir))?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed serializing settings: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("Failed writing settings: {e}"))?;
        Ok(())
    }

    pub fn sanitize(&mut self) {
        self.lookback_seconds = self.lookback_seconds.clamp(15, 600);
        self.fps = self.fps.clamp(30, 90);
        self.bitrate_mbps = self.bitrate_mbps.clamp(4, 80);
        if !matches!(self.scale_height, 0 | 720 | 1080 | 1440) {
            self.scale_height = 1080;
        }
        let trimmed_dir = self.output_dir.trim();
        if trimmed_dir.is_empty() {
            self.output_dir = Self::default_output_dir();
        } else {
            self.output_dir = trimmed_dir.to_string();
        }
        self.system_volume = self.system_volume.clamp(0.0, 2.0);
        self.mic_volume = self.mic_volume.clamp(0.0, 2.0);
        self.auto_clip_min_kills = self.auto_clip_min_kills.clamp(1, 5);
        self.auto_clip_pre_seconds = self.auto_clip_pre_seconds.clamp(2, 30);
        self.auto_clip_post_seconds = self.auto_clip_post_seconds.clamp(2, 15);
        if self.save_hotkey.trim().is_empty() {
            self.save_hotkey = "Alt+F8".to_string();
        }
        const VALID_CAPTURE_METHODS: &[&str] = &["dxgi", "wgc-monitor", "wgc-window"];
        if !VALID_CAPTURE_METHODS.contains(&self.capture_method.as_str()) {
            self.capture_method = default_capture_method();
        }
        if self.capture_display.trim().is_empty() {
            self.capture_display = default_capture_display();
        }
        self.overlay_scale = self.overlay_scale.clamp(0.5, 1.6);
        self.overlay_opacity = self.overlay_opacity.clamp(0.35, 1.0);
        const VALID_KB_STYLES: &[&str] = &[
            "slant-wire",
            "tactile-3d",
            "chronix-crimson",
            "minimal-ghost",
            "arcade-contrast",
            "atk-f1",
            "scyrox",
            "wlmouse",
            "razer",
            "superlight",
        ];
        const VALID_MOUSE_STYLES: &[&str] = &[
            "tapered-wire",
            "ergo-3d",
            "chronix-taper",
            "ghost-ergo",
            "arcade-lr",
            "atk-f1",
            "scyrox",
            "wlmouse",
            "razer",
            "superlight",
        ];

        // Smooth migration from legacy style names to new brand styles
        self.overlay_keyboard_style = match self.overlay_keyboard_style.as_str() {
            "arctic-white" => "atk-f1".to_string(),
            "stealth-outline" => "scyrox".to_string(),
            "obsidian-gold" => "wlmouse".to_string(),
            "carbon-mech" => "razer".to_string(),
            "cyber-ice" => "superlight".to_string(),
            other => other.to_string(),
        };
        self.overlay_mouse_style = match self.overlay_mouse_style.as_str() {
            "arctic-pro" => "atk-f1".to_string(),
            "stealth-wire" => "scyrox".to_string(),
            "gold-taper" => "wlmouse".to_string(),
            "ice-ergo" => "razer".to_string(),
            "sym-pro" => "superlight".to_string(),
            other => other.to_string(),
        };

        // Smooth migration from legacy combined `overlay_style` if separate styles are missing
        if self.overlay_keyboard_style.is_empty() {
            self.overlay_keyboard_style = match self.overlay_style.as_str() {
                "tactile-3d" => "tactile-3d",
                "chronix-crimson" => "chronix-crimson",
                "minimal-ghost" => "minimal-ghost",
                "arcade-contrast" => "arcade-contrast",
                _ => "slant-wire",
            }
            .to_string();
        }
        if self.overlay_mouse_style.is_empty() {
            self.overlay_mouse_style = match self.overlay_style.as_str() {
                "tactile-3d" => "ergo-3d",
                "chronix-crimson" => "chronix-taper",
                "minimal-ghost" => "ghost-ergo",
                "arcade-contrast" => "arcade-lr",
                _ => "tapered-wire",
            }
            .to_string();
        }
        if !VALID_KB_STYLES.contains(&self.overlay_keyboard_style.as_str()) {
            self.overlay_keyboard_style = default_overlay_keyboard_style();
        }
        if !VALID_MOUSE_STYLES.contains(&self.overlay_mouse_style.as_str()) {
            self.overlay_mouse_style = default_overlay_mouse_style();
        }
        self.overlay_style = self.overlay_keyboard_style.clone();
        const VALID_POSITIONS: &[&str] = &[
            "bottom-left",
            "bottom-right",
            "top-left",
            "top-right",
            "bottom-center",
            "custom",
        ];
        if !VALID_POSITIONS.contains(&self.overlay_position.as_str()) {
            self.overlay_position = default_overlay_position();
        }
        if !self.overlay_show_keyboard && !self.overlay_show_mouse {
            self.overlay_show_keyboard = true;
        }
    }

    /// Estimated RAM footprint in megabytes for the configured lookback duration & bitrate.
    pub fn estimated_ram_mb(&self) -> f64 {
        // Video bitrate (Mbps -> MB/s = / 8) + ~0.192 Mbps audio (~0.024 MB/s) + ~8% MPEG-TS overhead
        let bytes_per_sec = ((self.bitrate_mbps as f64) / 8.0 + 0.024) * 1.08;
        bytes_per_sec * (self.lookback_seconds as f64)
    }
}
