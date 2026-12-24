use std::time::{Duration, Instant};

/// Cropped top-right killfeed image in tight BGRA format (4 bytes per pixel).
pub struct KillfeedRoiFrame {
    pub width: u32,
    pub height: u32,
    pub full_height: u32,
    pub bgra: Vec<u8>,
}

/// Detected self-kill row inside the killfeed ROI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectedKillRow {
    pub y_top: u32,
    pub y_bot: u32,
}

/// Emitted when an engagement finishes and meets `min_kills` threshold.
#[derive(Debug, Clone)]
pub struct PendingAutoClip {
    pub kill_count: u32,
    pub label: String,     // "1K", "2K", "3K", "4K", "ACE"
    pub clip_seconds: u64, // Exact lookback seconds to snapshot from RAM Ring Buffer
}

/// 100% Vanguard-safe, pure-Rust Valorant Killfeed Detector & Multikill Engagement Tracker.
///
/// Calibrated directly on real Valorant Deathmatch & Stretched-Res frames (even with Client FPS /
/// Network RTT graphs overlaid on top of the killfeed!).
///
/// Detection pipeline:
/// 1. Finds horizontal bands (~18–48px tall) that have Valorant Ally Teal on the LEFT/CENTER
///    and Valorant Enemy Red on the RIGHT (immediately rejecting enemy-on-enemy kills & deaths).
/// 2. Confirms the band is YOUR kill (not a teammate's) via the bright yellow/gold highlight border
///    along its top/bottom/left edge (robust even if FPS graphs cover part of the middle!).
/// 3. Tracks BOTH active kill count AND `bottom_most_y` (in Valorant kills enter at the bottom and
///    scroll UP — so a sudden jump DOWN in `bottom_most_y` detects rapid Deathmatch kills even when
///    an older kill scrolled off the top at the exact same moment!).
pub struct ValorantKillDetector {
    confirmed_count: u32,
    confirmed_bottom_y: Option<u32>,
    candidate_count: u32,
    candidate_bottom_y: Option<u32>,
    candidate_streak: u32,
    active_first_kill: Option<Instant>,
    active_last_kill: Option<Instant>,
    active_kill_count: u32,
    last_increment_at: Option<Instant>,
    pub session_kills_detected: u32,
    pub session_auto_clips_saved: u32,
}

impl ValorantKillDetector {
    pub fn new() -> Self {
        Self {
            confirmed_count: 0,
            confirmed_bottom_y: None,
            candidate_count: 0,
            candidate_bottom_y: None,
            candidate_streak: 0,
            active_first_kill: None,
            active_last_kill: None,
            active_kill_count: 0,
            last_increment_at: None,
            session_kills_detected: 0,
            session_auto_clips_saved: 0,
        }
    }

    pub fn reset(&mut self) {
        self.confirmed_count = 0;
        self.confirmed_bottom_y = None;
        self.candidate_count = 0;
        self.candidate_bottom_y = None;
        self.candidate_streak = 0;
        self.active_first_kill = None;
        self.active_last_kill = None;
        self.active_kill_count = 0;
        self.last_increment_at = None;
    }

    /// Analyze a cropped top-right killfeed BGRA frame (~6–7Hz) and return a `PendingAutoClip`
    /// once an engagement finishes (after `post_kill_seconds` of quiet).
    pub fn process_frame(
        &mut self,
        frame: &KillfeedRoiFrame,
        min_kills: u32,
        pre_kill_seconds: u64,
        post_kill_seconds: u64,
        max_lookback_seconds: u64,
    ) -> Option<PendingAutoClip> {
        let now = Instant::now();
        let rows = detect_self_kill_rows(frame);
        let curr_count = rows.len() as u32;
        let curr_bottom_y = rows.iter().map(|r| r.y_top).max();

        // Confirm over 2 consecutive samples (~150-300ms) so 1-frame map flashes are ignored,
        // while allowing slight vertical scroll (~16px) if the killfeed shifts between samples.
        let same_candidate = curr_count == self.candidate_count
            && match (curr_bottom_y, self.candidate_bottom_y) {
                (Some(a), Some(b)) => a.abs_diff(b) <= 48,
                (None, None) => true,
                _ => false,
            };

        if same_candidate {
            self.candidate_streak = self.candidate_streak.saturating_add(1);
            self.candidate_bottom_y = curr_bottom_y;
        } else {
            self.candidate_count = curr_count;
            self.candidate_bottom_y = curr_bottom_y;
            self.candidate_streak = 1;
        }

        if self.candidate_streak >= 2 {
            let new_count = self.candidate_count;
            let new_bottom = self.candidate_bottom_y;

            let mut new_kills: u32 = 0;
            if new_count > self.confirmed_count {
                new_kills = new_count - self.confirmed_count;
            } else if new_count > 0 && new_count == self.confirmed_count {
                // In fast Deathmatch, an old kill scrolls off the TOP right as a NEW kill enters
                // at the BOTTOM! Because existing kills only ever stay or move UP (y decreases),
                // a jump DOWN (y increases by >= 20px) guarantees a brand-new kill entered!
                if let (Some(nb), Some(pb)) = (new_bottom, self.confirmed_bottom_y) {
                    if nb >= pb + 20 {
                        new_kills = 1;
                    }
                }
            }

            if new_kills > 0 {
                let debounced = self
                    .last_increment_at
                    .map(|t| now.saturating_duration_since(t) < Duration::from_millis(550))
                    .unwrap_or(false);
                if !debounced {
                    self.record_kills(new_kills, now);
                }
            }

            self.confirmed_count = new_count;
            self.confirmed_bottom_y = new_bottom;
        }

        self.check_engagement_flush(
            now,
            min_kills,
            pre_kill_seconds,
            post_kill_seconds,
            max_lookback_seconds,
        )
    }

    pub fn check_engagement_flush(
        &mut self,
        now: Instant,
        min_kills: u32,
        pre_kill_seconds: u64,
        post_kill_seconds: u64,
        max_lookback_seconds: u64,
    ) -> Option<PendingAutoClip> {
        let (first_at, last_at) = match (self.active_first_kill, self.active_last_kill) {
            (Some(f), Some(l)) => (f, l),
            _ => return None,
        };

        let quiet_elapsed = now.saturating_duration_since(last_at);
        let total_elapsed = now.saturating_duration_since(first_at);

        if quiet_elapsed >= Duration::from_secs(post_kill_seconds.max(2))
            || total_elapsed >= Duration::from_secs(35)
        {
            let kills = self.active_kill_count;
            self.active_first_kill = None;
            self.active_last_kill = None;
            self.active_kill_count = 0;

            if kills >= min_kills.max(1) {
                let desired = (total_elapsed.as_secs() + pre_kill_seconds)
                    .clamp(5, max_lookback_seconds.max(10));
                let label = match kills {
                    1 => "1K".to_string(),
                    2 => "2K".to_string(),
                    3 => "3K".to_string(),
                    4 => "4K".to_string(),
                    _ => "ACE".to_string(),
                };
                self.session_auto_clips_saved += 1;
                return Some(PendingAutoClip {
                    kill_count: kills,
                    label,
                    clip_seconds: desired,
                });
            }
        }

        None
    }

    fn record_kills(&mut self, delta: u32, now: Instant) {
        self.last_increment_at = Some(now);
        self.session_kills_detected += delta;
        if self.active_first_kill.is_none() {
            self.active_first_kill = Some(now);
            self.active_kill_count = delta;
        } else {
            self.active_kill_count += delta;
        }
        self.active_last_kill = Some(now);
    }
}

/// Detect all **YOUR OWN KILL** rows currently displayed in Valorant's top-right killfeed.
///
/// Works even when Valorant's `Client FPS` / `Network RTT` graphs overlap the killfeed AND works
/// across 16:9 native & 4:3/5:4 stretched resolutions!
pub fn detect_self_kill_rows(frame: &KillfeedRoiFrame) -> Vec<DetectedKillRow> {
    let w = frame.width as usize;
    let h = frame.height as usize;
    if w < 100 || h < 40 || frame.bgra.len() < w * h * 4 {
        return Vec::new();
    }

    let full_h = (frame.full_height as usize).max(h * 3);
    let min_row_h = ((full_h as f32) * 0.017).round().max(15.0) as usize;
    let max_row_h = ((full_h as f32) * 0.046).round().max(42.0) as usize;

    // Step 1: On each scanline `y`, count Ally-Teal pixels on the LEFT/CENTER (0..72% of ROI)
    // and Enemy-Red pixels on the RIGHT (62..99% of ROI).
    // Enemy-on-enemy rows have ~0 teal; Deaths have red-left & teal-right -> rejected here!
    let left_x_end = (w * 72) / 100;
    let right_x_start = (w * 62) / 100;
    let min_teal_per_line = (w / 14).max(28); // ~45 pixels on 620px ROI (sampled every 1px)
    let min_red_per_line = (w / 32).max(14);  // ~19 pixels on 620px ROI

    let mut is_kill_line = vec![false; h];
    for y in 0..h {
        let row_off = y * w * 4;
        let mut left_teal = 0usize;
        let mut left_red = 0usize;
        let mut right_red = 0usize;
        let mut right_teal = 0usize;

        for x in (0..w).step_by(2) {
            let i = row_off + x * 4;
            let b = frame.bgra[i];
            let g = frame.bgra[i + 1];
            let r = frame.bgra[i + 2];

            let teal = is_valorant_ally_teal(r, g, b);
            let red = is_valorant_enemy_red(r, g, b);

            if x < left_x_end {
                if teal {
                    left_teal += 2;
                } else if red {
                    left_red += 2;
                }
            }
            if x >= right_x_start {
                if red {
                    right_red += 2;
                } else if teal {
                    right_teal += 2;
                }
            }
        }

        // Must have dominant Ally-Teal on left/center AND Enemy-Red on right!
        if left_teal >= min_teal_per_line
            && left_teal > left_red
            && right_red >= min_red_per_line
            && right_red >= right_teal / 2
        {
            is_kill_line[y] = true;
        }
    }

    // Step 2: Merge scanlines (bridging 3px horizontal white FPS-graph lines!) into vertical bands
    let mut rows = Vec::new();
    let mut y = 0usize;
    while y < h {
        if !is_kill_line[y] {
            y += 1;
            continue;
        }

        let y_top = y;
        let mut y_bot = y;
        let mut gap = 0usize;
        let mut yy = y + 1;
        while yy < h && (yy - y_top) <= max_row_h + 4 {
            if is_kill_line[yy] {
                y_bot = yy;
                gap = 0;
            } else {
                gap += 1;
                if gap > 4 {
                    break;
                }
            }
            yy += 1;
        }

        let band_h = y_bot - y_top + 1;
        if band_h >= min_row_h && band_h <= max_row_h {
            // Step 3: Verify YOUR OWN KILL yellow/gold highlight border along top, bottom, or left edge
            // (Teammate kills in Comp have teal-left + red-right, but ZERO yellow highlight border!)
            if has_yellow_self_highlight(&frame.bgra, w, h, y_top, y_bot) {
                rows.push(DetectedKillRow {
                    y_top: y_top as u32,
                    y_bot: y_bot as u32,
                });
            }
            y = y_bot + 3;
        } else {
            y = y_bot + 1;
        }
    }

    rows
}

#[inline]
fn is_valorant_highlight_yellow(r: u8, g: u8, b: u8) -> bool {
    let r = r as i32;
    let g = g as i32;
    let b = b as i32;
    r >= 180 && g >= 170 && b <= 165 && (r - b) >= 40 && (g - b) >= 35 && (r - g).abs() <= 55
}

#[inline]
fn is_valorant_ally_teal(r: u8, g: u8, b: u8) -> bool {
    let r = r as i32;
    let g = g as i32;
    let b = b as i32;
    g >= 115 && b >= 90 && (g - r) >= 22 && (b - r) >= 8 && r <= 170
}

#[inline]
fn is_valorant_enemy_red(r: u8, g: u8, b: u8) -> bool {
    let r = r as i32;
    let g = g as i32;
    let b = b as i32;
    r >= 145 && (r - g) >= 35 && (r - b) >= 25 && g <= 145 && b <= 145
}

/// Confirm the bright yellow/gold highlight border on the top, bottom, or left border of `[y_top..y_bot]`.
/// Robust even when Client FPS / Network RTT graphs partially overlap the top border!
fn has_yellow_self_highlight(
    bgra: &[u8],
    w: usize,
    h: usize,
    y_top: usize,
    y_bot: usize,
) -> bool {
    let top_min = y_top.saturating_sub(3);
    let top_max = (y_top + 2).min(h - 1);
    let bot_min = y_bot.saturating_sub(2);
    let bot_max = (y_bot + 3).min(h - 1);

    let mut top_yellow = 0usize;
    let mut bot_yellow = 0usize;

    // Check top border strip (max single scanline yellow count)
    for y in top_min..=top_max {
        let mut line_y = 0usize;
        let off = y * w * 4;
        for x in 0..w {
            let i = off + x * 4;
            if is_valorant_highlight_yellow(bgra[i + 2], bgra[i + 1], bgra[i]) {
                line_y += 1;
            }
        }
        if line_y > top_yellow {
            top_yellow = line_y;
        }
    }

    // Check bottom border strip (max single scanline yellow count)
    for y in bot_min..=bot_max {
        let mut line_y = 0usize;
        let off = y * w * 4;
        for x in 0..w {
            let i = off + x * 4;
            if is_valorant_highlight_yellow(bgra[i + 2], bgra[i + 1], bgra[i]) {
                line_y += 1;
            }
        }
        if line_y > bot_yellow {
            bot_yellow = line_y;
        }
    }

    // Also count yellow pixels along the left/portrait border inside the row
    let mut interior_yellow = 0usize;
    let left_half = (w * 55) / 100;
    for y in (y_top..=y_bot).step_by(2) {
        let off = y * w * 4;
        for x in (0..left_half).step_by(2) {
            let i = off + x * 4;
            if is_valorant_highlight_yellow(bgra[i + 2], bgra[i + 1], bgra[i]) {
                interior_yellow += 1;
            }
        }
    }

    let edge_threshold = (w / 14).max(35); // ~44px of yellow border across top or bottom edge
    (top_yellow >= edge_threshold)
        || (bot_yellow >= edge_threshold)
        || (top_yellow + bot_yellow >= edge_threshold + 15 && interior_yellow >= 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw_killfeed_row(
        bgra: &mut [u8],
        w: usize,
        x0: usize,
        x1: usize,
        y0: usize,
        y1: usize,
        yellow_border: bool,
        self_is_killer: bool,
    ) {
        let mid = x0 + ((x1 - x0) * 68) / 100;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = (y * w + x) * 4;
                let on_left_yellow =
                    yellow_border && x <= mid && (y == y0 || y == y1 || x == x0);
                if on_left_yellow {
                    bgra[i] = 114;
                    bgra[i + 1] = 216;
                    bgra[i + 2] = 236;
                    bgra[i + 3] = 255;
                } else {
                    let is_left = x < mid;
                    let draw_teal = if self_is_killer { is_left } else { !is_left };
                    if draw_teal {
                        bgra[i] = 154;
                        bgra[i + 1] = 184;
                        bgra[i + 2] = 50;
                        bgra[i + 3] = 255;
                    } else {
                        bgra[i] = 82;
                        bgra[i + 1] = 72;
                        bgra[i + 2] = 216;
                        bgra[i + 3] = 255;
                    }
                }
            }
        }
    }

    #[test]
    fn detects_own_kill_even_with_left_only_yellow_border() {
        let w = 620usize;
        let h = 360usize;
        let mut bgra = vec![20u8; w * h * 4];

        // Row 1: YOUR KILL (yellow only on left half, just like real Valorant!)
        draw_killfeed_row(&mut bgra, w, 10, 600, 20, 52, true, true);
        // Row 2: YOUR DEATH (red left, teal right) -> MUST IGNORE
        draw_killfeed_row(&mut bgra, w, 10, 600, 64, 96, true, false);
        // Row 3: TEAMMATE KILL (no yellow border) -> MUST IGNORE
        draw_killfeed_row(&mut bgra, w, 10, 600, 108, 140, false, true);
        // Row 4: SECOND OWN KILL (2K!)
        draw_killfeed_row(&mut bgra, w, 20, 600, 152, 184, true, true);

        let frame = KillfeedRoiFrame {
            width: w as u32,
            height: h as u32,
            full_height: 1080,
            bgra,
        };
        let rows = detect_self_kill_rows(&frame);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn detects_rapid_deathmatch_rollover_when_bottom_y_jumps_down() {
        let mut det = ValorantKillDetector::new();
        let w = 620usize;
        let h = 360usize;

        // Kill #1 scrolled up near the top (y=60)
        let mut bgra1 = vec![15u8; w * h * 4];
        draw_killfeed_row(&mut bgra1, w, 10, 600, 60, 92, true, true);
        let f1 = KillfeedRoiFrame {
            width: w as u32,
            height: h as u32,
            full_height: 1080,
            bgra: bgra1,
        };
        det.process_frame(&f1, 1, 6, 3, 120);
        det.process_frame(&f1, 1, 6, 3, 120);
        assert_eq!(det.session_kills_detected, 1);

        // Kill #1 scrolls off top AT THE SAME TIME Kill #2 appears at bottom (y=212) -> count stays 1,
        // but bottom_y jumped DOWN by 152px -> MUST count Kill #2!
        let mut bgra2 = vec![15u8; w * h * 4];
        draw_killfeed_row(&mut bgra2, w, 10, 600, 212, 244, true, true);
        let f2 = KillfeedRoiFrame {
            width: w as u32,
            height: h as u32,
            full_height: 1080,
            bgra: bgra2,
        };
        det.last_increment_at = Some(Instant::now() - Duration::from_secs(1));
        det.process_frame(&f2, 1, 6, 3, 120);
        det.process_frame(&f2, 1, 6, 3, 120);
        assert_eq!(det.session_kills_detected, 2);
    }
}
