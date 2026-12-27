//! 100% Pure-Rust Anti-Aliased 2D BGRA Rasterizer for Chronix Recorded Input Overlay.
//!
//! Renders all 5 overlay styles (`slant-wire`, `tactile-3d`, `chronix-crimson`, `minimal-ghost`,
//! `arcade-contrast`) directly into a reusable BGRA pixel buffer so the overlay is composited
//! straight into the recorded video frames on the GPU while keeping the player's screen 100% clean.

use crate::input_overlay::InputOverlayState;
use crate::settings::AppSettings;

#[derive(Debug, Clone, PartialEq)]
pub struct OverlayRenderSpec {
    pub style: String,
    pub scale: f32,
    pub opacity: f32,
    pub show_keyboard: bool,
    pub show_mouse: bool,
    pub show_mouse_radar: bool,
    pub compact_keys: bool,
    pub position: String,
}

impl OverlayRenderSpec {
    pub fn from_settings(s: &AppSettings) -> Self {
        Self {
            style: s.overlay_style.clone(),
            scale: s.overlay_scale.clamp(0.5, 1.6),
            opacity: s.overlay_opacity.clamp(0.35, 1.0),
            show_keyboard: s.overlay_show_keyboard,
            show_mouse: s.overlay_show_mouse,
            show_mouse_radar: s.overlay_show_mouse_radar,
            compact_keys: s.overlay_compact_keys,
            position: s.overlay_position.clone(),
        }
    }
}

struct KeySpec {
    label: &'static str,
    bit: u8,
    width_u: f32,
    offset_u: f32,
}

const FULL_ROWS: &[&[KeySpec]] = &[
    &[
        KeySpec { label: "~", bit: 0, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "1", bit: 1, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "2", bit: 2, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "3", bit: 3, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "4", bit: 4, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "5", bit: 5, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "TAB", bit: 6, width_u: 1.32, offset_u: 0.0 },
        KeySpec { label: "Q", bit: 7, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "W", bit: 8, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "E", bit: 9, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "R", bit: 10, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "T", bit: 11, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "CAPS", bit: 12, width_u: 1.52, offset_u: 0.0 },
        KeySpec { label: "A", bit: 13, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "S", bit: 14, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "D", bit: 15, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "F", bit: 16, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "G", bit: 17, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "SHIFT", bit: 18, width_u: 1.85, offset_u: 0.0 },
        KeySpec { label: "Z", bit: 19, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "X", bit: 20, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "C", bit: 21, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "V", bit: 22, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "B", bit: 23, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "CTRL", bit: 24, width_u: 1.45, offset_u: 0.0 },
        KeySpec { label: "ALT", bit: 25, width_u: 1.25, offset_u: 0.35 },
        KeySpec { label: "SPACE", bit: 26, width_u: 3.35, offset_u: 0.0 },
    ],
];

const COMPACT_ROWS: &[&[KeySpec]] = &[
    &[
        KeySpec { label: "Q", bit: 7, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "W", bit: 8, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "E", bit: 9, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "R", bit: 10, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "A", bit: 13, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "S", bit: 14, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "D", bit: 15, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "F", bit: 16, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "SHIFT", bit: 18, width_u: 1.55, offset_u: 0.0 },
        KeySpec { label: "C", bit: 21, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "V", bit: 22, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "CTRL", bit: 24, width_u: 1.35, offset_u: 0.0 },
        KeySpec { label: "SPACE", bit: 26, width_u: 2.75, offset_u: 0.0 },
    ],
];

#[derive(Clone, Copy)]
struct Rgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

impl Rgba {
    const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

const CRIMSON: Rgba = Rgba::new(220, 38, 38, 255);
const CRIMSON_HI: Rgba = Rgba::new(239, 68, 68, 255);
const ACCENT_HI: Rgba = Rgba::new(252, 165, 165, 255);
const INK: Rgba = Rgba::new(243, 244, 246, 255);
const INK_2: Rgba = Rgba::new(196, 202, 212, 255);

/// Reusable BGRA canvas for zero-allocation 60 FPS overlay updates.
pub struct OverlayRenderer {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
    last_state: Option<InputOverlayState>,
    last_spec: Option<OverlayRenderSpec>,
}

impl OverlayRenderer {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            bgra: Vec::new(),
            last_state: None,
            last_spec: None,
        }
    }

    /// Compute pixel dimensions (even-aligned for clean NV12 subsampling) for the given spec.
    pub fn compute_dims(spec: &OverlayRenderSpec, video_h: u32) -> (u32, u32) {
        // Normalize visual size relative to 1080p so 720p and 1080p recordings match proportions
        let res_factor = (video_h as f32 / 1080.0).clamp(0.55, 1.5);
        let s = spec.scale.clamp(0.5, 1.6) * res_factor;

        let kb_w = if spec.show_keyboard {
            if spec.compact_keys {
                200.0
            } else {
                326.0
            }
        } else {
            0.0
        };
        let mouse_w = if spec.show_mouse { 130.0 } else { 0.0 };
        let gap = if spec.show_keyboard && spec.show_mouse {
            18.0
        } else {
            0.0
        };
        let base_w = kb_w + gap + mouse_w + 24.0;
        let base_h = if spec.show_keyboard && !spec.compact_keys {
            224.0
        } else {
            210.0
        };

        let w = (((base_w * s).ceil() as u32 + 1) & !1).max(32);
        let h = (((base_h * s).ceil() as u32 + 1) & !1).max(32);
        (w, h)
    }

    /// Compute destination `(x, y)` inside `(video_w, video_h)` for the configured screen anchor.
    pub fn compute_dest_pos(
        spec: &OverlayRenderSpec,
        video_w: u32,
        video_h: u32,
        ov_w: u32,
        ov_h: u32,
    ) -> (u32, u32) {
        let margin = ((video_h as f32) * 0.032).round() as u32;
        let max_x = video_w.saturating_sub(ov_w + margin);
        let max_y = video_h.saturating_sub(ov_h + margin);

        let (x, y) = match spec.position.as_str() {
            "top-left" => (margin, margin),
            "top-right" => (max_x, margin),
            "bottom-right" => (max_x, max_y),
            "bottom-center" => (video_w.saturating_sub(ov_w) / 2, max_y),
            _ => (margin, max_y), // bottom-left default
        };
        // Even-align coordinates for crisp NV12 chroma alignment
        (x & !1, y & !1)
    }

    /// Render the overlay into `self.bgra` ONLY if `state` or `spec` changed.
    /// Returns `true` if pixels were updated.
    pub fn render_if_dirty(
        &mut self,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
        video_h: u32,
    ) -> bool {
        let (target_w, target_h) = Self::compute_dims(spec, video_h);
        let needs_redraw = self.width != target_w
            || self.height != target_h
            || self.last_state.as_ref() != Some(state)
            || self.last_spec.as_ref() != Some(spec);

        if !needs_redraw {
            return false;
        }

        self.width = target_w;
        self.height = target_h;
        let needed_bytes = (target_w as usize) * (target_h as usize) * 4;
        self.bgra.clear();
        self.bgra.resize(needed_bytes, 0);

        let res_factor = (video_h as f32 / 1080.0).clamp(0.55, 1.5);
        let s = spec.scale.clamp(0.5, 1.6) * res_factor;

        let mut canvas = Canvas {
            w: target_w as i32,
            h: target_h as i32,
            buf: &mut self.bgra,
            global_alpha: spec.opacity.clamp(0.35, 1.0),
        };

        let pad_x = 12.0 * s;
        let pad_y = 8.0 * s;
        let mut cursor_x = pad_x;

        if spec.show_keyboard {
            let kb_w = draw_keyboard(&mut canvas, cursor_x, pad_y, s, state, spec);
            cursor_x += kb_w + 18.0 * s;
        }

        if spec.show_mouse {
            draw_mouse(&mut canvas, cursor_x, pad_y + 4.0 * s, s, state, spec);
        }

        self.last_state = Some(*state);
        self.last_spec = Some(spec.clone());
        true
    }
}

fn draw_keyboard(
    c: &mut Canvas<'_>,
    ox: f32,
    oy: f32,
    s: f32,
    state: &InputOverlayState,
    spec: &OverlayRenderSpec,
) -> f32 {
    let rows = if spec.compact_keys {
        COMPACT_ROWS
    } else {
        FULL_ROWS
    };

    let unit = 42.0 * s;
    let gap = 5.0 * s;
    let key_h = 38.0 * s;
    let is_slant = spec.style == "slant-wire";
    let is_tactile = spec.style == "tactile-3d";
    let is_crimson = spec.style == "chronix-crimson";
    let is_ghost = spec.style == "minimal-ghost";
    let skew = if is_slant { -0.21_f32 } else { 0.0 };
    let slant_pad = if is_slant { 8.0 * s } else { 0.0 };

    let mut max_right: f32 = 0.0;

    for (row_idx, row) in rows.iter().enumerate() {
        let mut x = ox + slant_pad;
        let y = oy + (row_idx as f32) * (key_h + gap);

        for key in *row {
            x += key.offset_u * unit;
            let w = key.width_u * unit + (key.width_u - 1.0) * gap;
            let active = (state.keys_mask & (1u32 << key.bit)) != 0;

            let (fill_top, fill_bot, border_col, border_w, radius, y_shift, text_col) = if is_slant
            {
                (
                    if active { CRIMSON } else { Rgba::new(8, 9, 12, 200) },
                    if active { CRIMSON } else { Rgba::new(8, 9, 12, 200) },
                    if active { ACCENT_HI } else { INK },
                    2.0 * s,
                    4.0 * s,
                    0.0,
                    INK,
                )
            } else if is_tactile {
                // Draw 3D bottom skirt first
                let skirt_y = y + 3.0 * s;
                c.draw_round_rect(
                    x,
                    skirt_y,
                    w,
                    key_h,
                    7.0 * s,
                    0.0,
                    Rgba::new(10, 12, 16, 235),
                    Rgba::new(10, 12, 16, 235),
                    Rgba::new(0, 0, 0, 0),
                    0.0,
                );
                (
                    if active { CRIMSON_HI } else { Rgba::new(42, 46, 56, 245) },
                    if active { CRIMSON } else { Rgba::new(20, 22, 28, 245) },
                    if active { ACCENT_HI } else { Rgba::new(68, 74, 88, 255) },
                    1.2 * s,
                    7.0 * s,
                    if active { 2.0 * s } else { 0.0 },
                    INK,
                )
            } else if is_crimson {
                (
                    if active { CRIMSON } else { Rgba::new(18, 19, 24, 210) },
                    if active { CRIMSON } else { Rgba::new(14, 15, 20, 210) },
                    if active { ACCENT_HI } else { Rgba::new(220, 225, 235, 65) },
                    1.3 * s,
                    8.0 * s,
                    0.0,
                    INK,
                )
            } else if is_ghost {
                (
                    if active { CRIMSON } else { Rgba::new(15, 16, 20, 130) },
                    if active { CRIMSON } else { Rgba::new(15, 16, 20, 130) },
                    if active { CRIMSON_HI } else { Rgba::new(230, 235, 245, 95) },
                    1.2 * s,
                    key_h * 0.48,
                    0.0,
                    if active { INK } else { INK_2 },
                )
            } else {
                // arcade-contrast
                (
                    if active { CRIMSON } else { Rgba::new(24, 26, 33, 245) },
                    if active { CRIMSON } else { Rgba::new(24, 26, 33, 245) },
                    if active { INK } else { Rgba::new(82, 88, 106, 255) },
                    2.0 * s,
                    4.0 * s,
                    0.0,
                    INK,
                )
            };

            c.draw_round_rect(
                x,
                y + y_shift,
                w,
                key_h,
                radius,
                skew,
                fill_top,
                fill_bot,
                border_col,
                border_w,
            );

            // Label centered inside keycap
            let font_scale = if key.label.len() > 2 {
                (1.42 * s).max(1.0)
            } else {
                (2.05 * s).max(1.2)
            };
            c.draw_text_centered(
                key.label,
                x + w * 0.5,
                y + y_shift + key_h * 0.5,
                font_scale,
                skew,
                text_col,
            );

            x += w + gap;
            if x - ox > max_right {
                max_right = x - ox;
            }
        }
    }

    max_right
}

fn draw_mouse(
    c: &mut Canvas<'_>,
    ox: f32,
    oy: f32,
    s: f32,
    state: &InputOverlayState,
    spec: &OverlayRenderSpec,
) {
    let lmb = (state.mouse_mask & 1) != 0;
    let rmb = (state.mouse_mask & 2) != 0;
    let mmb = (state.mouse_mask & 4) != 0;
    let m4 = (state.mouse_mask & 8) != 0;
    let m5 = (state.mouse_mask & 16) != 0;

    let is_slant = spec.style == "slant-wire";
    let is_tactile = spec.style == "tactile-3d";
    let is_crimson = spec.style == "chronix-crimson";
    let is_ghost = spec.style == "minimal-ghost";
    let is_arcade = spec.style == "arcade-contrast";

    let (body_top, body_bot, stroke_col, stroke_w) = if is_slant {
        (
            Rgba::new(8, 9, 12, 200),
            Rgba::new(8, 9, 12, 200),
            INK,
            2.2 * s,
        )
    } else if is_tactile {
        (
            Rgba::new(50, 55, 66, 245),
            Rgba::new(22, 24, 30, 245),
            Rgba::new(72, 78, 94, 255),
            1.4 * s,
        )
    } else if is_crimson {
        (
            Rgba::new(18, 19, 24, 210),
            Rgba::new(14, 15, 20, 210),
            Rgba::new(220, 225, 235, 72),
            1.4 * s,
        )
    } else if is_ghost {
        (
            Rgba::new(15, 16, 20, 130),
            Rgba::new(15, 16, 20, 130),
            Rgba::new(230, 235, 245, 95),
            1.3 * s,
        )
    } else {
        (
            Rgba::new(24, 26, 33, 245),
            Rgba::new(24, 26, 33, 245),
            Rgba::new(82, 88, 106, 255),
            2.1 * s,
        )
    };

    // Mouse geometry inside 128 x 196 reference box
    let body_x = ox + 20.0 * s;
    let btn_w = 40.0 * s;
    let btn_h = 66.0 * s;
    let btn_gap = 6.0 * s;
    let body_w = btn_w * 2.0 + btn_gap;

    // Side thumb buttons: Mouse5 (upper) & Mouse4 (lower)
    c.draw_round_rect(
        ox + 8.0 * s,
        oy + 84.0 * s,
        9.0 * s,
        24.0 * s,
        3.0 * s,
        0.0,
        if m5 { CRIMSON } else { body_top },
        if m5 { CRIMSON } else { body_bot },
        if m5 { ACCENT_HI } else { stroke_col },
        (1.5 * s).max(1.0),
    );
    c.draw_round_rect(
        ox + 8.0 * s,
        oy + 114.0 * s,
        9.0 * s,
        24.0 * s,
        3.0 * s,
        0.0,
        if m4 { CRIMSON } else { body_top },
        if m4 { CRIMSON } else { body_bot },
        if m4 { ACCENT_HI } else { stroke_col },
        (1.5 * s).max(1.0),
    );

    // Left Mouse Button (LMB)
    c.draw_round_rect(
        body_x,
        oy + 6.0 * s,
        btn_w,
        btn_h,
        14.0 * s,
        0.0,
        if lmb { CRIMSON_HI } else { body_top },
        if lmb { CRIMSON } else { body_bot },
        if lmb { ACCENT_HI } else { stroke_col },
        stroke_w,
    );

    // Right Mouse Button (RMB)
    c.draw_round_rect(
        body_x + btn_w + btn_gap,
        oy + 6.0 * s,
        btn_w,
        btn_h,
        14.0 * s,
        0.0,
        if rmb { CRIMSON_HI } else { body_top },
        if rmb { CRIMSON } else { body_bot },
        if rmb { ACCENT_HI } else { stroke_col },
        stroke_w,
    );

    // Arcade L / R markings
    if is_arcade {
        c.draw_text_centered("L", body_x + btn_w * 0.46, oy + 38.0 * s, (1.6 * s).max(1.0), 0.0, INK);
        c.draw_text_centered(
            "R",
            body_x + btn_w + btn_gap + btn_w * 0.54,
            oy + 38.0 * s,
            (1.6 * s).max(1.0),
            0.0,
            INK,
        );
    }

    // Center Scroll Wheel
    let wheel_active = mmb || state.scroll != 0;
    let wheel_w = 14.0 * s;
    let wheel_h = 34.0 * s;
    let wheel_x = body_x + body_w * 0.5 - wheel_w * 0.5;
    let wheel_y = oy + 20.0 * s;
    c.draw_round_rect(
        wheel_x,
        wheel_y,
        wheel_w,
        wheel_h,
        wheel_w * 0.48,
        0.0,
        if wheel_active { CRIMSON_HI } else { body_bot },
        if wheel_active { CRIMSON } else { body_bot },
        if wheel_active { ACCENT_HI } else { stroke_col },
        (1.5 * s).max(1.0),
    );

    // Scroll direction pulse indicator dot above/below wheel
    if state.scroll > 0 {
        c.draw_circle_filled(body_x + body_w * 0.5, oy + 12.0 * s, 3.8 * s, ACCENT_HI);
    } else if state.scroll < 0 {
        c.draw_circle_filled(body_x + body_w * 0.5, oy + 62.0 * s, 3.8 * s, ACCENT_HI);
    }

    // Lower Mouse Palm Body
    let palm_y = oy + 78.0 * s;
    let palm_h = 108.0 * s;
    let mouse_moving = (state.mouse_x * state.mouse_x + state.mouse_y * state.mouse_y).sqrt() > 0.08;
    c.draw_round_rect(
        body_x,
        palm_y,
        body_w,
        palm_h,
        36.0 * s,
        0.0,
        body_top,
        body_bot,
        if is_crimson && mouse_moving { CRIMSON_HI } else { stroke_col },
        stroke_w,
    );

    // Live Directional Mouse Movement Radar
    if spec.show_mouse_radar {
        let rcx = body_x + body_w * 0.5;
        let rcy = palm_y + palm_h * 0.52;
        let rr = (if is_tactile { 26.0 } else { 22.0 }) * s;
        let ring_col = if is_tactile {
            INK
        } else if is_crimson {
            Rgba::new(239, 68, 68, 180)
        } else {
            stroke_col
        };
        let ring_w = (if is_tactile { 2.8 } else if is_slant || is_arcade { 2.0 } else { 1.4 }) * s;

        c.draw_circle_ring(rcx, rcy, rr, ring_w, ring_col);

        if is_slant || is_arcade {
            let axis_col = Rgba::new(stroke_col.r, stroke_col.g, stroke_col.b, 95);
            c.draw_line(rcx - rr + 5.0 * s, rcy, rcx + rr - 5.0 * s, rcy, 1.0 * s, axis_col);
            c.draw_line(rcx, rcy - rr + 5.0 * s, rcx, rcy + rr - 5.0 * s, 1.0 * s, axis_col);
        }

        let dot_x = rcx + state.mouse_x * (rr - 5.0 * s);
        let dot_y = rcy + state.mouse_y * (rr - 5.0 * s);

        if mouse_moving {
            c.draw_line(rcx, rcy, dot_x, dot_y, (2.4 * s).max(1.2), CRIMSON_HI);
        }

        let dot_r = (if mouse_moving { 5.5 } else { 4.3 }) * s;
        c.draw_circle_filled(dot_x, dot_y, dot_r, if mouse_moving { CRIMSON_HI } else { INK });
        if mouse_moving {
            c.draw_circle_ring(dot_x, dot_y, dot_r, (1.1 * s).max(0.8), INK);
        }
    }
}

struct Canvas<'a> {
    w: i32,
    h: i32,
    buf: &'a mut [u8],
    global_alpha: f32,
}

impl<'a> Canvas<'a> {
    #[inline]
    fn blend_pixel(&mut self, x: i32, y: i32, col: Rgba, coverage: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || coverage <= 0.002 {
            return;
        }
        let sa = (col.a as f32 / 255.0) * coverage.min(1.0) * self.global_alpha;
        if sa <= 0.002 {
            return;
        }
        let idx = ((y * self.w + x) * 4) as usize;
        let db = self.buf[idx] as f32 / 255.0;
        let dg = self.buf[idx + 1] as f32 / 255.0;
        let dr = self.buf[idx + 2] as f32 / 255.0;
        let da = self.buf[idx + 3] as f32 / 255.0;

        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.001 {
            return;
        }
        let sb = col.b as f32 / 255.0;
        let sg = col.g as f32 / 255.0;
        let sr = col.r as f32 / 255.0;

        let out_b = (sb * sa + db * da * (1.0 - sa)) / out_a;
        let out_g = (sg * sa + dg * da * (1.0 - sa)) / out_a;
        let out_r = (sr * sa + dr * da * (1.0 - sa)) / out_a;

        self.buf[idx] = (out_b.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.buf[idx + 1] = (out_g.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.buf[idx + 2] = (out_r.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.buf[idx + 3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_round_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        skew: f32,
        fill_top: Rgba,
        fill_bot: Rgba,
        border_col: Rgba,
        border_w: f32,
    ) {
        let r = radius.min(w * 0.5).min(h * 0.5);
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let hw = w * 0.5 - r;
        let hh = h * 0.5 - r;
        let skew_margin = (h * skew.abs()).ceil() + 3.0;

        let min_x = (x - skew_margin).floor().max(0.0) as i32;
        let max_x = (x + w + skew_margin).ceil().min((self.w - 1) as f32) as i32;
        let min_y = (y - 2.0).floor().max(0.0) as i32;
        let max_y = (y + h + 2.0).ceil().min((self.h - 1) as f32) as i32;

        for py in min_y..=max_y {
            let fy = py as f32 + 0.5;
            let dy = fy - cy;
            let t = ((fy - y) / h.max(1.0)).clamp(0.0, 1.0);
            let fill = lerp_rgba(fill_top, fill_bot, t);

            for px in min_x..=max_x {
                let fx = px as f32 + 0.5;
                // Un-skew X around center to evaluate exact signed distance to rounded box
                let dx = (fx - cx) - dy * skew;
                let qx = dx.abs() - hw;
                let qy = dy.abs() - hh;
                let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;

                let outer_cov = (0.5 - dist).clamp(0.0, 1.0);
                if outer_cov <= 0.0 {
                    continue;
                }

                if border_w > 0.1 && border_col.a > 0 {
                    let inner_cov = (0.5 - (dist + border_w)).clamp(0.0, 1.0);
                    let border_cov = (outer_cov - inner_cov).clamp(0.0, 1.0);
                    if inner_cov > 0.0 {
                        self.blend_pixel(px, py, fill, inner_cov);
                    }
                    if border_cov > 0.0 {
                        self.blend_pixel(px, py, border_col, border_cov);
                    }
                } else {
                    self.blend_pixel(px, py, fill, outer_cov);
                }
            }
        }
    }

    fn draw_circle_filled(&mut self, cx: f32, cy: f32, r: f32, col: Rgba) {
        let min_x = (cx - r - 2.0).floor().max(0.0) as i32;
        let max_x = (cx + r + 2.0).ceil().min((self.w - 1) as f32) as i32;
        let min_y = (cy - r - 2.0).floor().max(0.0) as i32;
        let max_y = (cy + r + 2.0).ceil().min((self.h - 1) as f32) as i32;

        for py in min_y..=max_y {
            let dy = (py as f32 + 0.5) - cy;
            for px in min_x..=max_x {
                let dx = (px as f32 + 0.5) - cx;
                let dist = dx.hypot(dy) - r;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, col, cov);
                }
            }
        }
    }

    fn draw_circle_ring(&mut self, cx: f32, cy: f32, r: f32, thickness: f32, col: Rgba) {
        let half_t = thickness * 0.5;
        let pad = r + half_t + 2.0;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min((self.w - 1) as f32) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min((self.h - 1) as f32) as i32;

        for py in min_y..=max_y {
            let dy = (py as f32 + 0.5) - cy;
            for px in min_x..=max_x {
                let dx = (px as f32 + 0.5) - cx;
                let dist = (dx.hypot(dy) - r).abs() - half_t;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, col, cov);
                }
            }
        }
    }

    fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thickness: f32, col: Rgba) {
        let half_t = thickness * 0.5;
        let min_x = (x0.min(x1) - half_t - 2.0).floor().max(0.0) as i32;
        let max_x = (x0.max(x1) + half_t + 2.0).ceil().min((self.w - 1) as f32) as i32;
        let min_y = (y0.min(y1) - half_t - 2.0).floor().max(0.0) as i32;
        let max_y = (y0.max(y1) + half_t + 2.0).ceil().min((self.h - 1) as f32) as i32;

        let vx = x1 - x0;
        let vy = y1 - y0;
        let len_sq = (vx * vx + vy * vy).max(0.0001);

        for py in min_y..=max_y {
            let fy = py as f32 + 0.5;
            for px in min_x..=max_x {
                let fx = px as f32 + 0.5;
                let t = (((fx - x0) * vx + (fy - y0) * vy) / len_sq).clamp(0.0, 1.0);
                let proj_x = x0 + vx * t;
                let proj_y = y0 + vy * t;
                let dist = (fx - proj_x).hypot(fy - proj_y) - half_t;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, col, cov);
                }
            }
        }
    }

    fn draw_text_centered(
        &mut self,
        text: &str,
        cx: f32,
        cy: f32,
        scale: f32,
        skew: f32,
        col: Rgba,
    ) {
        let char_w = 5.0 * scale;
        let char_gap = 1.4 * scale;
        let char_h = 7.0 * scale;
        let count = text.chars().count();
        if count == 0 {
            return;
        }
        let total_w = (count as f32) * char_w + ((count - 1) as f32) * char_gap;
        let start_x = cx - total_w * 0.5;
        let start_y = cy - char_h * 0.5;

        for (i, ch) in text.chars().enumerate() {
            let glyph = glyph_5x7(ch);
            let gx0 = start_x + (i as f32) * (char_w + char_gap);
            for (row, &bits) in glyph.iter().enumerate() {
                for col_i in 0..5 {
                    if (bits & (1 << (4 - col_i))) == 0 {
                        continue;
                    }
                    let cell_y = start_y + (row as f32) * scale;
                    let dy = (cell_y + scale * 0.5) - cy;
                    let cell_x = gx0 + (col_i as f32) * scale + dy * skew;

                    let x0 = cell_x.floor() as i32;
                    let x1 = (cell_x + scale).ceil() as i32;
                    let y0 = cell_y.floor() as i32;
                    let y1 = (cell_y + scale).ceil() as i32;

                    for py in y0..y1 {
                        let oy = ((py as f32 + 1.0).min(cell_y + scale) - (py as f32).max(cell_y))
                            .clamp(0.0, 1.0);
                        for px in x0..x1 {
                            let ox = ((px as f32 + 1.0).min(cell_x + scale)
                                - (px as f32).max(cell_x))
                            .clamp(0.0, 1.0);
                            let cov = ox * oy;
                            if cov > 0.05 {
                                self.blend_pixel(px, py, col, cov);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[inline]
fn lerp_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba {
        r: (a.r as f32 + (b.r as f32 - a.r as f32) * t).round() as u8,
        g: (a.g as f32 + (b.g as f32 - a.g as f32) * t).round() as u8,
        b: (a.b as f32 + (b.b as f32 - a.b as f32) * t).round() as u8,
        a: (a.a as f32 + (b.a as f32 - a.a as f32) * t).round() as u8,
    }
}

/// Crisp 5x7 uppercase geometric bitmap glyphs for every tracked FPS key label.
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        '~' => [0b00000, 0b00000, 0b01101, 0b10010, 0b00000, 0b00000, 0b00000],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_five_overlay_styles_with_visible_alpha() {
        let mut renderer = OverlayRenderer::new();
        let input = InputOverlayState {
            keys_mask: (1 << 8) | (1 << 15), // W + D
            mouse_mask: 1,                    // LMB
            mouse_x: 0.6,
            mouse_y: -0.3,
            scroll: 1,
        };

        for style in [
            "slant-wire",
            "tactile-3d",
            "chronix-crimson",
            "minimal-ghost",
            "arcade-contrast",
        ] {
            let mut s = AppSettings::default();
            s.overlay_style = style.to_string();
            let spec = OverlayRenderSpec::from_settings(&s);
            let changed = renderer.render_if_dirty(&input, &spec, 1080);
            assert!(changed, "style {style} should render");
            assert!(renderer.width >= 300 && renderer.height >= 180);
            let non_transparent = renderer.bgra.chunks_exact(4).filter(|p| p[3] > 20).count();
            assert!(
                non_transparent > 8000,
                "style {style} rendered too few pixels: {non_transparent}"
            );
            // Second render with identical state must short-circuit with 0 work
            assert!(!renderer.render_if_dirty(&input, &spec, 1080));
        }
    }
}
