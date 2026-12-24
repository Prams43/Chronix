use crate::mp4_writer::split_annex_b_nals;
use std::collections::VecDeque;

const HARD_MAX_BYTES: usize = 1536 * 1024 * 1024; // 1.5 GB safety cap
const TICKS_PER_SEC: i64 = 10_000_000; // Media Foundation 100-nanosecond ticks

#[derive(Debug, Clone)]
pub struct EncodedVideoSample {
    pub pts_100ns: i64,
    pub duration_100ns: i64,
    pub is_keyframe: bool,
    pub data: Vec<u8>, // H.264 Annex-B NAL units
}

#[derive(Debug, Clone)]
pub struct EncodedAudioSample {
    pub pts_100ns: i64,
    pub duration_100ns: i64,
    pub data: Vec<u8>, // Raw AAC-LC frame
}

#[derive(Debug, Clone)]
pub struct ReplaySnapshot {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub cached_sps: Option<Vec<u8>>,
    pub cached_pps: Option<Vec<u8>>,
    pub video: Vec<EncodedVideoSample>,
    pub audio: Vec<EncodedAudioSample>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RingBufferStats {
    pub buffered_seconds: f64,
    pub target_seconds: u64,
    pub ram_bytes: usize,
    pub chunk_count: usize,
}

/// Pure-Rust RAM Ring Buffer storing native Media Foundation H.264 + AAC samples.
///
/// Caches SPS/PPS from the encoder's first keyframe so even hours into a gaming session
/// (long after frame 0 has been evicted), any last-30s / last-3m snapshot writes a 100% valid MP4!
pub struct ReplayRingBuffer {
    max_duration_100ns: i64,
    max_bytes: usize,
    width: u32,
    height: u32,
    fps: u32,
    cached_sps: Option<Vec<u8>>,
    cached_pps: Option<Vec<u8>>,
    video: VecDeque<EncodedVideoSample>,
    audio: VecDeque<EncodedAudioSample>,
    total_bytes: usize,
}

impl ReplayRingBuffer {
    pub fn new(max_seconds: u64) -> Self {
        Self {
            max_duration_100ns: (max_seconds.max(10) as i64) * TICKS_PER_SEC,
            max_bytes: HARD_MAX_BYTES,
            width: 1920,
            height: 1080,
            fps: 60,
            cached_sps: None,
            cached_pps: None,
            video: VecDeque::with_capacity(60 * 60),
            audio: VecDeque::with_capacity(48 * 60),
            total_bytes: 0,
        }
    }

    pub fn configure_stream(&mut self, width: u32, height: u32, fps: u32, max_seconds: u64) {
        self.clear();
        self.width = width;
        self.height = height;
        self.fps = fps;
        self.max_duration_100ns = (max_seconds.max(10) as i64) * TICKS_PER_SEC;
    }

    pub fn set_max_seconds(&mut self, seconds: u64) {
        self.max_duration_100ns = (seconds.max(10) as i64) * TICKS_PER_SEC;
        self.evict_old();
    }

    pub fn clear(&mut self) {
        self.video.clear();
        self.audio.clear();
        self.cached_sps = None;
        self.cached_pps = None;
        self.total_bytes = 0;
    }

    pub fn push_video(&mut self, sample: EncodedVideoSample) {
        // Cache SPS (NAL type 7) and PPS (NAL type 8) whenever emitted so evicting t=0 never breaks MP4 saving!
        if sample.is_keyframe || self.cached_sps.is_none() || self.cached_pps.is_none() {
            for nal in split_annex_b_nals(&sample.data) {
                if nal.is_empty() {
                    continue;
                }
                match nal[0] & 0x1F {
                    7 => self.cached_sps = Some(nal.to_vec()),
                    8 => self.cached_pps = Some(nal.to_vec()),
                    _ => {}
                }
            }
        }

        self.total_bytes += sample.data.len();
        self.video.push_back(sample);
        self.evict_old();
    }

    pub fn push_audio(&mut self, sample: EncodedAudioSample) {
        self.total_bytes += sample.data.len();
        self.audio.push_back(sample);
        self.evict_old();
    }

    fn evict_old(&mut self) {
        let Some(latest_v_pts) = self.video.back().map(|s| s.pts_100ns) else {
            if let Some(latest_a) = self.audio.back().map(|s| s.pts_100ns) {
                let cutoff = latest_a - 5 * TICKS_PER_SEC;
                while let Some(front) = self.audio.front() {
                    if front.pts_100ns < cutoff {
                        if let Some(rm) = self.audio.pop_front() {
                            self.total_bytes = self.total_bytes.saturating_sub(rm.data.len());
                        }
                    } else {
                        break;
                    }
                }
            }
            return;
        };

        // Keep 2.5s extra margin so the oldest retained keyframe fully covers the requested lookback
        let cutoff_pts = latest_v_pts - self.max_duration_100ns - (25 * TICKS_PER_SEC / 10);

        // Count keyframes so we NEVER evict the last remaining keyframe!
        let mut keyframe_count = self.video.iter().filter(|s| s.is_keyframe).count();

        while self.video.len() > 2 {
            let Some(front) = self.video.front() else {
                break;
            };
            let too_old = front.pts_100ns < cutoff_pts;
            let too_big = self.total_bytes > self.max_bytes;

            if too_old || too_big {
                if front.is_keyframe && keyframe_count <= 1 && !too_big {
                    // Don't drop the only keyframe in memory unless hitting hard RAM ceiling
                    break;
                }
                if let Some(rm) = self.video.pop_front() {
                    if rm.is_keyframe {
                        keyframe_count = keyframe_count.saturating_sub(1);
                    }
                    self.total_bytes = self.total_bytes.saturating_sub(rm.data.len());
                }
            } else {
                break;
            }
        }

        // Trim leading non-keyframes ONLY if there is another keyframe ahead in the queue!
        if keyframe_count >= 1 {
            while self.video.len() > 1 && !self.video.front().map(|s| s.is_keyframe).unwrap_or(true)
            {
                if let Some(rm) = self.video.pop_front() {
                    self.total_bytes = self.total_bytes.saturating_sub(rm.data.len());
                }
            }
        }

        // Evict audio older than the oldest retained video frame
        let min_video_pts = self.video.front().map(|s| s.pts_100ns).unwrap_or(cutoff_pts);
        while let Some(front) = self.audio.front() {
            if front.pts_100ns + front.duration_100ns < min_video_pts {
                if let Some(rm) = self.audio.pop_front() {
                    self.total_bytes = self.total_bytes.saturating_sub(rm.data.len());
                }
            } else {
                break;
            }
        }
    }

    /// Snapshot the exact last `seconds` (or entire configured lookback if `None`),
    /// starting cleanly at the IDR keyframe right at/before `latest_pts - target_seconds`.
    pub fn snapshot(&self, seconds: Option<u64>) -> ReplaySnapshot {
        let latest_pts = self.video.back().map(|s| s.pts_100ns).unwrap_or(0);
        let window_100ns = seconds
            .map(|s| (s as i64) * TICKS_PER_SEC)
            .unwrap_or(self.max_duration_100ns);
        let desired_start = latest_pts - window_100ns;

        // Pick the latest IDR keyframe at or before `desired_start`; if all keyframes are after
        // `desired_start`, pick the earliest available keyframe!
        let mut start_idx: Option<usize> = None;
        for (i, sample) in self.video.iter().enumerate() {
            if sample.is_keyframe {
                if sample.pts_100ns <= desired_start {
                    start_idx = Some(i);
                } else {
                    if start_idx.is_none() {
                        start_idx = Some(i);
                    }
                    break;
                }
            }
        }

        let video: Vec<EncodedVideoSample> = match start_idx {
            Some(idx) => self.video.iter().skip(idx).cloned().collect(),
            None => Vec::new(),
        };

        let first_v_pts = video.first().map(|s| s.pts_100ns).unwrap_or(0);
        let last_v_pts = video
            .last()
            .map(|s| s.pts_100ns + s.duration_100ns)
            .unwrap_or(0);

        let audio: Vec<EncodedAudioSample> = if video.is_empty() {
            Vec::new()
        } else {
            self.audio
                .iter()
                .filter(|a| a.pts_100ns >= first_v_pts && a.pts_100ns <= last_v_pts)
                .cloned()
                .collect()
        };

        ReplaySnapshot {
            width: self.width,
            height: self.height,
            fps: self.fps,
            cached_sps: self.cached_sps.clone(),
            cached_pps: self.cached_pps.clone(),
            video,
            audio,
        }
    }

    pub fn stats(&self) -> RingBufferStats {
        let buffered_sec = match (self.video.front(), self.video.back()) {
            (Some(first), Some(last)) => {
                let span = (last.pts_100ns - first.pts_100ns).max(0) as f64 / TICKS_PER_SEC as f64;
                span.min((self.max_duration_100ns / TICKS_PER_SEC) as f64)
            }
            _ => 0.0,
        };

        RingBufferStats {
            buffered_seconds: (buffered_sec * 10.0).round() / 10.0,
            target_seconds: (self.max_duration_100ns / TICKS_PER_SEC) as u64,
            ram_bytes: self.total_bytes,
            chunk_count: self.video.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_keyframe_alignment_and_syncs_audio() {
        let mut buf = ReplayRingBuffer::new(30);
        for i in 0..10i64 {
            let mut data = Vec::new();
            if i == 0 {
                data.extend_from_slice(&[0, 0, 0, 1, 0x67, 0x64, 0x00, 0x2A]); // SPS
                data.extend_from_slice(&[0, 0, 0, 1, 0x68, 0xEE, 0x3C]); // PPS
            }
            data.extend_from_slice(&[0, 0, 0, 1, 0x65, i as u8]);
            buf.push_video(EncodedVideoSample {
                pts_100ns: i * TICKS_PER_SEC,
                duration_100ns: TICKS_PER_SEC,
                is_keyframe: i % 2 == 0,
                data,
            });
            buf.push_audio(EncodedAudioSample {
                pts_100ns: i * TICKS_PER_SEC,
                duration_100ns: TICKS_PER_SEC,
                data: vec![0xAA; 10],
            });
        }
        let snap = buf.snapshot(Some(4));
        assert!(!snap.video.is_empty());
        assert!(snap.video[0].is_keyframe);
        assert_eq!(snap.video[0].pts_100ns, 4 * TICKS_PER_SEC);
        assert!(snap.cached_sps.is_some());
        assert!(snap.cached_pps.is_some());
        assert!(!snap.audio.is_empty());
        assert!(snap.audio[0].pts_100ns >= snap.video[0].pts_100ns);
    }
}
