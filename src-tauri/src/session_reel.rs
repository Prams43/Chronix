use crate::mp4_writer;
use crate::ring_buffer::{EncodedAudioSample, EncodedVideoSample, ReplaySnapshot};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const TICKS_PER_SEC: i64 = 10_000_000;

/// Disk-backed accumulator for a single Valorant match / Deathmatch highlight reel.
///
/// Spills each kill engagement segment to `%TEMP%\rewind_reel_<id>\` (0 MB extra RAM while gaming!)
/// and stitches ALL kills into **ONE SINGLE continuous `.mp4`** in ~100-200ms when the match ends!
pub struct SessionReel {
    temp_dir: PathBuf,
    segment_files: Vec<PathBuf>,
    pub total_kills: u32,
    pub total_duration_sec: f64,
    pub game_mode_tag: String, // "DM" or "MATCH"
}

impl SessionReel {
    pub fn new() -> Self {
        let id = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let temp_dir = std::env::temp_dir().join(format!("rewind_reel_{id}"));
        Self {
            temp_dir,
            segment_files: Vec::new(),
            total_kills: 0,
            total_duration_sec: 0.0,
            game_mode_tag: "REEL".to_string(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.segment_files.is_empty()
    }

    pub fn segment_count(&self) -> usize {
        self.segment_files.len()
    }

    pub fn set_game_mode(&mut self, mode_tag: &str) {
        self.game_mode_tag = mode_tag.to_string();
    }

    /// Spill one kill/multikill snapshot to temp storage (~3ms, 0 MB RAM retention!).
    pub fn append_segment(&mut self, snap: &ReplaySnapshot, kill_count: u32) -> Result<(), String> {
        if snap.video.is_empty() {
            return Ok(());
        }
        fs::create_dir_all(&self.temp_dir)
            .map_err(|e| format!("Gagal membuat folder temp reel: {e}"))?;

        let idx = self.segment_files.len();
        let seg_path = self.temp_dir.join(format!("seg_{idx:04}.bin"));
        write_segment_bin(&seg_path, snap)?;

        let seg_dur = if let (Some(f), Some(l)) = (snap.video.first(), snap.video.last()) {
            ((l.pts_100ns - f.pts_100ns).max(0) as f64) / TICKS_PER_SEC as f64
        } else {
            0.0
        };

        self.segment_files.push(seg_path);
        self.total_kills += kill_count;
        self.total_duration_sec += seg_dur;
        Ok(())
    }

    /// Stitch all collected kill segments into ONE single `.mp4` highlight reel and reset for next match!
    pub fn finalize_to_mp4(&mut self, output_dir: &Path) -> Result<Option<(PathBuf, String, u64, u32, f64)>, String> {
        if self.segment_files.is_empty() {
            return Ok(None);
        }

        let mut segments = Vec::with_capacity(self.segment_files.len());
        for path in &self.segment_files {
            if let Ok(seg) = read_segment_bin(path) {
                segments.push(seg);
            }
        }

        if segments.is_empty() {
            self.clear();
            return Ok(None);
        }

        fs::create_dir_all(output_dir)
            .map_err(|e| format!("Gagal membuat folder output: {e}"))?;

        let ts = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
        let kills = self.total_kills.max(1);
        let dur_hint = self.total_duration_sec;
        let filename = format!("VALORANT_{}_{}K_{ts}.mp4", self.game_mode_tag, kills);
        let output_path = output_dir.join(&filename);

        let size_bytes = mp4_writer::write_reel_segments_to_mp4(&segments, &output_path)?;
        self.clear();

        Ok(Some((output_path, filename, size_bytes, kills, dur_hint)))
    }

    pub fn clear(&mut self) {
        self.segment_files.clear();
        self.total_kills = 0;
        self.total_duration_sec = 0.0;
        let _ = fs::remove_dir_all(&self.temp_dir);
    }
}

impl Drop for SessionReel {
    fn drop(&mut self) {
        self.clear();
    }
}

/// Strictly read-only tailer for `%LOCALAPPDATA%\VALORANT\Saved\Logs\ShooterGame.log` (100% Vanguard-safe).
/// Detects Deathmatch vs Competitive mode and the exact instant a match finishes (`INGAME -> MENUS`)!
pub struct ValorantLogWatcher {
    log_path: PathBuf,
    offset: u64,
    last_match_end_at: Option<std::time::Instant>,
    pub detected_mode: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValorantMatchEvent {
    None,
    MatchEnded,
}

impl ValorantLogWatcher {
    pub fn new() -> Self {
        let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let log_path = PathBuf::from(local_app_data)
            .join("VALORANT")
            .join("Saved")
            .join("Logs")
            .join("ShooterGame.log");

        let initial_len = fs::metadata(&log_path).map(|m| m.len()).unwrap_or(0);
        Self {
            log_path,
            offset: initial_len,
            last_match_end_at: None,
            detected_mode: None,
        }
    }

    /// Poll newly appended lines from `ShooterGame.log` (~0.00% CPU, call once per second).
    pub fn poll(&mut self) -> ValorantMatchEvent {
        let Ok(meta) = fs::metadata(&self.log_path) else {
            return ValorantMatchEvent::None;
        };
        let len = meta.len();
        if len < self.offset {
            // Log rotated on Valorant restart
            self.offset = 0;
        }
        if len == self.offset {
            return ValorantMatchEvent::None;
        }

        let Ok(mut file) = File::open(&self.log_path) else {
            return ValorantMatchEvent::None;
        };
        if file.seek(SeekFrom::Start(self.offset)).is_err() {
            return ValorantMatchEvent::None;
        }

        // Read at most 256 KB per tick
        let to_read = (len - self.offset).min(256 * 1024) as usize;
        let mut buf = vec![0u8; to_read];
        let Ok(n) = file.read(&mut buf) else {
            return ValorantMatchEvent::None;
        };
        self.offset += n as u64;

        let text = String::from_utf8_lossy(&buf[..n]);
        let mut ended = false;

        for line in text.lines() {
            if line.contains("DeathmatchGameMode") {
                self.detected_mode = Some("DM".to_string());
            } else if line.contains("BombGameMode") {
                self.detected_mode = Some("COMP".to_string());
            } else if line.contains("HURMGameMode") {
                self.detected_mode = Some("TDM".to_string());
            }

            if line.contains("Transitioning from InGame to TransitionToMainMenu")
                || line.contains("Loopstate changed from INGAME to MENUS")
                || line.contains("[Map Complete: TRUE | Changed: TRUE]")
            {
                ended = true;
            }
        }

        if ended {
            // Cooldown 20s so [Map Complete: TRUE] + [INGAME -> MENUS] don't fire twice for 1 match!
            let recently_fired = self
                .last_match_end_at
                .map(|t| t.elapsed() < std::time::Duration::from_secs(20))
                .unwrap_or(false);
            if !recently_fired {
                self.last_match_end_at = Some(std::time::Instant::now());
                return ValorantMatchEvent::MatchEnded;
            }
        }
        ValorantMatchEvent::None
    }
}

// ---------------------------------------------------------------------------
// Fast compact binary serialization for temp reel segments (zero extra deps!)
// ---------------------------------------------------------------------------

fn write_opt_bytes<W: Write>(w: &mut W, opt: &Option<Vec<u8>>) -> Result<(), String> {
    match opt {
        Some(b) => {
            w.write_all(&(b.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?;
            w.write_all(b).map_err(|e| e.to_string())?;
        }
        None => {
            w.write_all(&0u32.to_le_bytes()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn read_opt_bytes<R: Read>(r: &mut R) -> Result<Option<Vec<u8>>, String> {
    let mut len_b = [0u8; 4];
    r.read_exact(&mut len_b).map_err(|e| e.to_string())?;
    let len = u32::from_le_bytes(len_b) as usize;
    if len == 0 {
        return Ok(None);
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(Some(buf))
}

fn write_segment_bin(path: &Path, snap: &ReplaySnapshot) -> Result<(), String> {
    let f = File::create(path).map_err(|e| e.to_string())?;
    let mut w = BufWriter::with_capacity(256 * 1024, f);
    w.write_all(&snap.width.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&snap.height.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&snap.fps.to_le_bytes()).map_err(|e| e.to_string())?;
    write_opt_bytes(&mut w, &snap.cached_sps)?;
    write_opt_bytes(&mut w, &snap.cached_pps)?;

    w.write_all(&(snap.video.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?;
    for v in &snap.video {
        w.write_all(&v.pts_100ns.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&v.duration_100ns.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&[if v.is_keyframe { 1 } else { 0 }]).map_err(|e| e.to_string())?;
        w.write_all(&(v.data.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&v.data).map_err(|e| e.to_string())?;
    }

    w.write_all(&(snap.audio.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?;
    for a in &snap.audio {
        w.write_all(&a.pts_100ns.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&a.duration_100ns.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&(a.data.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&a.data).map_err(|e| e.to_string())?;
    }

    w.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn read_segment_bin(path: &Path) -> Result<ReplaySnapshot, String> {
    let f = File::open(path).map_err(|e| e.to_string())?;
    let mut r = BufReader::with_capacity(256 * 1024, f);
    let mut u32b = [0u8; 4];
    let mut i64b = [0u8; 8];
    let mut flag = [0u8; 1];

    r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
    let width = u32::from_le_bytes(u32b);
    r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
    let height = u32::from_le_bytes(u32b);
    r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
    let fps = u32::from_le_bytes(u32b);
    let cached_sps = read_opt_bytes(&mut r)?;
    let cached_pps = read_opt_bytes(&mut r)?;

    r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
    let v_count = u32::from_le_bytes(u32b) as usize;
    let mut video = Vec::with_capacity(v_count);
    for _ in 0..v_count {
        r.read_exact(&mut i64b).map_err(|e| e.to_string())?;
        let pts_100ns = i64::from_le_bytes(i64b);
        r.read_exact(&mut i64b).map_err(|e| e.to_string())?;
        let duration_100ns = i64::from_le_bytes(i64b);
        r.read_exact(&mut flag).map_err(|e| e.to_string())?;
        let is_keyframe = flag[0] != 0;
        r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
        let dlen = u32::from_le_bytes(u32b) as usize;
        let mut data = vec![0u8; dlen];
        r.read_exact(&mut data).map_err(|e| e.to_string())?;
        video.push(EncodedVideoSample {
            pts_100ns,
            duration_100ns,
            is_keyframe,
            data,
        });
    }

    r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
    let a_count = u32::from_le_bytes(u32b) as usize;
    let mut audio = Vec::with_capacity(a_count);
    for _ in 0..a_count {
        r.read_exact(&mut i64b).map_err(|e| e.to_string())?;
        let pts_100ns = i64::from_le_bytes(i64b);
        r.read_exact(&mut i64b).map_err(|e| e.to_string())?;
        let duration_100ns = i64::from_le_bytes(i64b);
        r.read_exact(&mut u32b).map_err(|e| e.to_string())?;
        let dlen = u32::from_le_bytes(u32b) as usize;
        let mut data = vec![0u8; dlen];
        r.read_exact(&mut data).map_err(|e| e.to_string())?;
        audio.push(EncodedAudioSample {
            pts_100ns,
            duration_100ns,
            data,
        });
    }

    Ok(ReplaySnapshot {
        width,
        height,
        fps,
        cached_sps,
        cached_pps,
        video,
        audio,
    })
}
