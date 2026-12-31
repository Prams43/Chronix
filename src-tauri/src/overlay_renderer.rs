//! 100% Native GPU-Accelerated Direct2D + DirectWrite Input Overlay Renderer.
//!
//! Supports independent mix-and-match customization across 10 Keyboard Styles and 10 Mouse Styles:
//! 5 Chronix Studio originals + 5 Pro Esports Brand Editions (ATK F1, Scyrox, WLMouse, Razer, Superlight).
//! All keyboard legends use crisp upright ALL CAPS typography (`Bahnschrift` & `Segoe UI`).
//! Renders directly onto an `ID3D11Texture2D` on the GPU with zero window on the player's screen.

use crate::input_overlay::InputOverlayState;
use crate::settings::AppSettings;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory, ID2D1Factory1,
    ID2D1LinearGradientBrush, ID2D1PathGeometry, ID2D1RenderTarget, ID2D1SolidColorBrush,
    ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, D2D1_BRUSH_PROPERTIES,
    D2D1_CAP_STYLE_ROUND, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_MULTI_THREADED, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_LINE_JOIN_ROUND, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11Texture2D, D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_CONDENSED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGISurface};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Debug, Clone, PartialEq)]
pub struct OverlayRenderSpec {
    pub keyboard_style: String,
    pub mouse_style: String,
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
            keyboard_style: s.overlay_keyboard_style.clone(),
            mouse_style: s.overlay_mouse_style.clone(),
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

// Staggered FPS wireframe layout (ALL CAPS)
const SLANT_ROWS: &[&[KeySpec]] = &[
    &[
        KeySpec { label: "~", bit: 0, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "1", bit: 1, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "2", bit: 2, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "3", bit: 3, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "4", bit: 4, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "5", bit: 5, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "TAB", bit: 6, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "Q", bit: 7, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "W", bit: 8, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "E", bit: 9, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "R", bit: 10, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "T", bit: 11, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "A", bit: 13, width_u: 1.0, offset_u: 1.1 },
        KeySpec { label: "S", bit: 14, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "D", bit: 15, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "F", bit: 16, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "G", bit: 17, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "SHIFT", bit: 18, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "Z", bit: 19, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "X", bit: 20, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "C", bit: 21, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "V", bit: 22, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "B", bit: 23, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "CTRL", bit: 24, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "ALT", bit: 25, width_u: 1.0, offset_u: 1.1 },
        KeySpec { label: "SPACE", bit: 26, width_u: 3.1, offset_u: 0.0 },
    ],
];

// Full FPS staggered layout (ALL CAPS on every style)
const FULL_ROWS: &[&[KeySpec]] = &[
    &[
        KeySpec { label: "1", bit: 1, width_u: 1.0, offset_u: 0.9 },
        KeySpec { label: "2", bit: 2, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "3", bit: 3, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "4", bit: 4, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "5", bit: 5, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "TAB", bit: 6, width_u: 1.45, offset_u: 0.0 },
        KeySpec { label: "Q", bit: 7, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "W", bit: 8, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "E", bit: 9, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "R", bit: 10, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "T", bit: 11, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "CAPS", bit: 12, width_u: 1.72, offset_u: 0.0 },
        KeySpec { label: "A", bit: 13, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "S", bit: 14, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "D", bit: 15, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "F", bit: 16, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "G", bit: 17, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "SHIFT", bit: 18, width_u: 2.15, offset_u: 0.0 },
        KeySpec { label: "Z", bit: 19, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "X", bit: 20, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "C", bit: 21, width_u: 1.0, offset_u: 0.0 },
        KeySpec { label: "V", bit: 22, width_u: 1.0, offset_u: 0.0 },
    ],
    &[
        KeySpec { label: "CTRL", bit: 24, width_u: 1.45, offset_u: 0.0 },
        KeySpec { label: "ALT", bit: 25, width_u: 1.35, offset_u: 0.9 },
        KeySpec { label: "SPACE", bit: 26, width_u: 2.85, offset_u: 0.0 },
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

#[inline]
fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a.clamp(0.0, 1.0),
    }
}

#[inline]
fn pt(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn is_modifier_bit(bit: u8) -> bool {
    matches!(bit, 6 | 12 | 18 | 24 | 25 | 26)
}

fn is_wasd_bit(bit: u8) -> bool {
    matches!(bit, 8 | 13 | 14 | 15)
}

struct RadarStyle {
    ring: D2D1_COLOR_F,
    accent: D2D1_COLOR_F,
    dot_idle: D2D1_COLOR_F,
    active_stroke: D2D1_COLOR_F,
    bold_ring: bool,
    crosshair: bool,
}

/// GPU-resident Direct2D + DirectWrite overlay renderer bound directly to our D3D11 device.
pub struct D2dOverlayRenderer {
    d3d_device: ID3D11Device,
    d2d_factory: ID2D1Factory1,
    _d2d_device: ID2D1Device,
    ctx: ID2D1DeviceContext,
    dwrite: IDWriteFactory,
    stroke_round: ID2D1StrokeStyle,
    target_tex: Option<ID3D11Texture2D>,
    target_bmp: Option<ID2D1Bitmap1>,
    pub width: u32,
    pub height: u32,
    last_state: Option<InputOverlayState>,
    last_spec: Option<OverlayRenderSpec>,
}

impl D2dOverlayRenderer {
    pub fn new(d3d_device: &ID3D11Device) -> Result<Self, String> {
        unsafe {
            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)
                    .map_err(|e| format!("D2D1CreateFactory failed: {e}"))?;
            let dxgi_dev: IDXGIDevice = d3d_device
                .cast()
                .map_err(|e| format!("Cast IDXGIDevice failed: {e}"))?;
            let d2d_device = d2d_factory
                .CreateDevice(&dxgi_dev)
                .map_err(|e| format!("D2D1 CreateDevice failed: {e}"))?;
            let ctx = d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .map_err(|e| format!("D2D1 CreateDeviceContext failed: {e}"))?;
            ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);

            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|e| format!("DWriteCreateFactory failed: {e}"))?;

            let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 4.0,
                ..Default::default()
            };
            let stroke_round = ID2D1Factory::CreateStrokeStyle(&d2d_factory, &stroke_props, None)
                .map_err(|e| format!("CreateStrokeStyle failed: {e}"))?;

            Ok(Self {
                d3d_device: d3d_device.clone(),
                d2d_factory,
                _d2d_device: d2d_device,
                ctx,
                dwrite,
                stroke_round,
                target_tex: None,
                target_bmp: None,
                width: 0,
                height: 0,
                last_state: None,
                last_spec: None,
            })
        }
    }

    pub fn compute_dims(spec: &OverlayRenderSpec, video_h: u32) -> (u32, u32) {
        let res_factor = (video_h as f32 / 1080.0).clamp(0.55, 1.5);
        let s = spec.scale.clamp(0.5, 1.6) * res_factor;

        let kb_w = if spec.show_keyboard {
            if spec.compact_keys {
                206.0
            } else if spec.keyboard_style == "slant-wire" {
                312.0
            } else {
                346.0
            }
        } else {
            0.0
        };
        let mouse_w = if spec.show_mouse { 144.0 } else { 0.0 };
        let gap = if spec.show_keyboard && spec.show_mouse {
            22.0
        } else {
            0.0
        };
        let base_w = kb_w + gap + mouse_w + 26.0;
        let base_h = if spec.show_keyboard && !spec.compact_keys {
            242.0
        } else {
            218.0
        };

        let w = (((base_w * s).ceil() as u32 + 1) & !1).max(32);
        let h = (((base_h * s).ceil() as u32 + 1) & !1).max(32);
        (w, h)
    }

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
            _ => (margin, max_y),
        };
        (x & !1, y & !1)
    }

    fn ensure_target(&mut self, w: u32, h: u32) -> Result<bool, String> {
        if self.target_tex.is_some() && self.width == w && self.height == h {
            return Ok(false);
        }
        unsafe {
            self.ctx.SetTarget(None);
            self.target_bmp = None;
            self.target_tex = None;

            let desc = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut tex_opt: Option<ID3D11Texture2D> = None;
            self.d3d_device
                .CreateTexture2D(&desc, None, Some(&mut tex_opt))
                .map_err(|e| format!("D2D overlay CreateTexture2D failed: {e}"))?;
            let tex = tex_opt.ok_or("D2D overlay texture null")?;

            let surface: IDXGISurface = tex
                .cast()
                .map_err(|e| format!("Cast IDXGISurface failed: {e}"))?;

            let bmp_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: std::mem::ManuallyDrop::new(None),
            };

            let bmp = self
                .ctx
                .CreateBitmapFromDxgiSurface(&surface, Some(&bmp_props))
                .map_err(|e| format!("CreateBitmapFromDxgiSurface failed: {e}"))?;

            self.target_tex = Some(tex);
            self.target_bmp = Some(bmp);
            self.width = w;
            self.height = h;
            Ok(true)
        }
    }

    pub fn render_if_dirty(
        &mut self,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
        video_h: u32,
    ) -> Result<(ID3D11Texture2D, bool), String> {
        let (target_w, target_h) = Self::compute_dims(spec, video_h);
        let resized = self.ensure_target(target_w, target_h)?;
        let needs_redraw = resized
            || self.last_state.as_ref() != Some(state)
            || self.last_spec.as_ref() != Some(spec);

        if !needs_redraw {
            return Ok((self.target_tex.clone().unwrap(), false));
        }

        let res_factor = (video_h as f32 / 1080.0).clamp(0.55, 1.5);
        let s = spec.scale.clamp(0.5, 1.6) * res_factor;

        unsafe {
            let bmp = self.target_bmp.as_ref().unwrap();
            self.ctx.SetTarget(bmp);
            self.ctx.BeginDraw();
            self.ctx.SetTransform(&Matrix3x2::identity());
            self.ctx.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));

            let pad_x = 12.0 * s;
            let pad_y = 10.0 * s;
            let mut cursor_x = pad_x;

            if spec.show_keyboard {
                let kb_w = self.draw_keyboard(cursor_x, pad_y, s, state, spec);
                cursor_x += kb_w + 22.0 * s;
            }

            if spec.show_mouse {
                self.draw_mouse(cursor_x, pad_y + 4.0 * s, s, state, spec);
            }

            self.ctx.SetTransform(&Matrix3x2::identity());
            self.ctx
                .EndDraw(None, None)
                .map_err(|e| format!("D2D EndDraw failed: {e}"))?;
        }

        self.last_state = Some(*state);
        self.last_spec = Some(spec.clone());
        Ok((self.target_tex.clone().unwrap(), true))
    }

    unsafe fn solid(&self, col: D2D1_COLOR_F) -> Option<ID2D1SolidColorBrush> {
        self.ctx.CreateSolidColorBrush(&col, None).ok()
    }

    unsafe fn linear_grad(
        &self,
        start: Vector2,
        end: Vector2,
        stops: &[(f32, D2D1_COLOR_F)],
    ) -> Option<ID2D1LinearGradientBrush> {
        let d2d_stops: Vec<D2D1_GRADIENT_STOP> = stops
            .iter()
            .map(|&(pos, color)| D2D1_GRADIENT_STOP { position: pos, color })
            .collect();
        let coll = ID2D1RenderTarget::CreateGradientStopCollection(
            &self.ctx,
            &d2d_stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        )
        .ok()?;
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: start,
            endPoint: end,
        };
        let bprops = D2D1_BRUSH_PROPERTIES {
            opacity: 1.0,
            transform: Matrix3x2::identity(),
        };
        self.ctx
            .CreateLinearGradientBrush(&props, Some(&bprops), &coll)
            .ok()
    }

    unsafe fn make_font(
        &self,
        family: &str,
        size: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
        stretch: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_STRETCH,
    ) -> Option<IDWriteTextFormat> {
        let fam_w = wide(family);
        let loc_w = wide("en-us");
        let fmt = self
            .dwrite
            .CreateTextFormat(
                PCWSTR(fam_w.as_ptr()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                stretch,
                size,
                PCWSTR(loc_w.as_ptr()),
            )
            .ok()?;
        let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        Some(fmt)
    }

    unsafe fn draw_centered_text(
        &self,
        text: &str,
        rect: D2D_RECT_F,
        fmt: &IDWriteTextFormat,
        brush: &ID2D1SolidColorBrush,
    ) {
        if text.is_empty() {
            return;
        }
        let wtext: Vec<u16> = text.encode_utf16().collect();
        self.ctx.DrawText(
            &wtext,
            fmt,
            &rect,
            brush,
            windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }

    unsafe fn build_path<F>(&self, build_fn: F) -> Option<ID2D1PathGeometry>
    where
        F: FnOnce(&windows::Win32::Graphics::Direct2D::ID2D1GeometrySink),
    {
        let geo = self.d2d_factory.CreatePathGeometry().ok()?;
        let sink = geo.Open().ok()?;
        build_fn(&sink);
        sink.Close().ok()?;
        Some(geo.into())
    }

    // -----------------------------------------------------------------------
    // 10 KEYBOARD STYLES (5 CHRONIX ORIGINALS + 5 PRO BRAND EDITIONS, ALL CAPS)
    // -----------------------------------------------------------------------
    unsafe fn draw_keyboard(
        &self,
        ox: f32,
        oy: f32,
        s: f32,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
    ) -> f32 {
        let kb = spec.keyboard_style.as_str();
        let is_slant = kb == "slant-wire";
        let op = spec.opacity.clamp(0.35, 1.0);

        let rows = if spec.compact_keys {
            COMPACT_ROWS
        } else if is_slant {
            SLANT_ROWS
        } else {
            FULL_ROWS
        };

        let unit = (if is_slant { 44.0 } else { 42.0 }) * s;
        let gap = (if is_slant { 4.5 } else { 5.0 }) * s;
        let key_h = (if is_slant { 40.0 } else { 39.0 }) * s;

        let (fmt_single, fmt_word) = match kb {
            "slant-wire" => (
                self.make_font(
                    "Bahnschrift",
                    20.5 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_CONDENSED,
                ),
                self.make_font(
                    "Bahnschrift",
                    13.0 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_CONDENSED,
                ),
            ),
            "tactile-3d" | "atk-f1" | "scyrox" | "superlight" => (
                self.make_font(
                    "Segoe UI",
                    15.8 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
                self.make_font(
                    "Segoe UI",
                    11.2 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
            ),
            "minimal-ghost" => (
                self.make_font(
                    "Segoe UI",
                    15.0 * s,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
                self.make_font(
                    "Segoe UI",
                    10.8 * s,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
            ),
            _ => (
                self.make_font(
                    "Bahnschrift",
                    17.2 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
                self.make_font(
                    "Bahnschrift",
                    11.8 * s,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
            ),
        };

        let mut max_right = 0.0_f32;
        let slant_x_offset = if is_slant { 8.0 * s } else { 0.0 };

        for (row_idx, row) in rows.iter().enumerate() {
            let mut x = ox + slant_x_offset;
            let y = oy + (row_idx as f32) * (key_h + gap);

            for key in *row {
                x += key.offset_u * unit;
                let w = key.width_u * unit + (key.width_u - 1.0) * gap;
                let active = (state.keys_mask & (1u32 << key.bit)) != 0;
                let label = key.label;
                let fmt_opt = if label.len() > 2 {
                    fmt_word.as_ref()
                } else {
                    fmt_single.as_ref()
                };

                match kb {
                    // 1. Slant Wire (Original)
                    "slant-wire" => {
                        let cy = y + key_h * 0.5;
                        let skew = Matrix3x2 {
                            M11: 1.0,
                            M12: 0.0,
                            M21: -0.15,
                            M22: 1.0,
                            M31: 0.15 * cy,
                            M32: 0.0,
                        };
                        self.ctx.SetTransform(&skew);
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 4.5 * s,
                            radiusY: 4.5 * s,
                        };
                        if let Some(fill) = self.solid(if active {
                            rgba(220, 38, 38, 0.96 * op)
                        } else {
                            rgba(6, 7, 10, 0.80 * op)
                        }) {
                            self.ctx.FillRoundedRectangle(&rr, &fill);
                        }
                        if let Some(stroke) = self.solid(if active {
                            rgba(255, 228, 228, op)
                        } else {
                            rgba(248, 249, 252, 0.96 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &stroke, 2.1 * s, Some(&self.stroke_round));
                        }
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(rgba(255, 255, 255, op))) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                        self.ctx.SetTransform(&Matrix3x2::identity());
                    }

                    // 2. Tactile 3D (Original)
                    "tactile-3d" => {
                        let press_y = if active { 2.0 * s } else { 0.0 };
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 6.0 * s,
                            radiusY: 6.0 * s,
                        };
                        if let Some(housing) = self.solid(rgba(8, 9, 12, 0.96 * op)) {
                            self.ctx.FillRoundedRectangle(&outer_rr, &housing);
                        }
                        let inner_rect = D2D_RECT_F {
                            left: x + 3.2 * s,
                            top: y + 2.4 * s + press_y,
                            right: x + w - 3.2 * s,
                            bottom: y + key_h - (5.4 * s - press_y).max(2.2 * s),
                        };
                        let inner_rr = D2D1_ROUNDED_RECT {
                            rect: inner_rect,
                            radiusX: 4.5 * s,
                            radiusY: 4.5 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(242, 74, 74, op)),
                                    (0.55, rgba(220, 38, 38, op)),
                                    (1.0, rgba(168, 24, 24, op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(56, 60, 70, 0.96 * op)),
                                    (0.45, rgba(36, 39, 46, 0.96 * op)),
                                    (1.0, rgba(22, 24, 29, 0.98 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&inner_rr, &g);
                        }
                        if let Some(rim) = self.solid(if active {
                            rgba(255, 195, 195, 0.65 * op)
                        } else {
                            rgba(255, 255, 255, 0.14 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&inner_rr, &rim, 1.0 * s, None);
                        }
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(rgba(245, 246, 250, op))) {
                            self.draw_centered_text(label, inner_rect, fmt, &tb);
                        }
                    }

                    // 3. Chronix Crimson (Original)
                    "chronix-crimson" => {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 7.5 * s,
                            radiusY: 7.5 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(239, 68, 68, 0.96 * op)),
                                    (1.0, rgba(185, 28, 28, 0.96 * op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(28, 30, 38, 0.86 * op)),
                                    (1.0, rgba(16, 17, 22, 0.88 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&rr, &g);
                        }
                        if let Some(stroke) = self.solid(if active {
                            rgba(252, 165, 165, 0.92 * op)
                        } else {
                            rgba(255, 255, 255, 0.18 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &stroke, 1.3 * s, None);
                        }
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(rgba(248, 249, 252, op))) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    // 4. Minimal Ghost (Original)
                    "minimal-ghost" => {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 9.0 * s,
                            radiusY: 9.0 * s,
                        };
                        if let Some(fill) = self.solid(if active {
                            rgba(220, 38, 38, 0.92 * op)
                        } else {
                            rgba(14, 15, 20, 0.48 * op)
                        }) {
                            self.ctx.FillRoundedRectangle(&rr, &fill);
                        }
                        if let Some(stroke) = self.solid(if active {
                            rgba(248, 113, 113, op)
                        } else {
                            rgba(255, 255, 255, 0.30 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &stroke, 1.2 * s, None);
                        }
                        if let (Some(fmt), Some(tb)) = (
                            fmt_opt,
                            self.solid(if active {
                                rgba(255, 255, 255, op)
                            } else {
                                rgba(225, 230, 238, 0.92 * op)
                            }),
                        ) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    // 5. Arcade Contrast (Original)
                    "arcade-contrast" => {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 4.5 * s,
                            radiusY: 4.5 * s,
                        };
                        if let Some(fill) = self.solid(if active {
                            rgba(220, 38, 38, op)
                        } else {
                            rgba(22, 24, 31, 0.95 * op)
                        }) {
                            self.ctx.FillRoundedRectangle(&rr, &fill);
                        }
                        if let Some(stroke) = self.solid(if active {
                            rgba(255, 255, 255, op)
                        } else {
                            rgba(110, 118, 138, 0.95 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &stroke, 2.0 * s, None);
                        }
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(rgba(255, 255, 255, op))) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    // 6. ATK F1 / ATK68 HE Edition (Pearl White alphas + Matte Black modifiers + sharp crimson press)
                    "atk-f1" => {
                        let is_mod = is_modifier_bit(key.bit);
                        let press_y = if active { 2.0 * s } else { 0.0 };
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 5.5 * s,
                            radiusY: 5.5 * s,
                        };
                        let housing_col = if is_mod {
                            rgba(14, 15, 19, 0.98 * op)
                        } else {
                            rgba(182, 187, 198, 0.96 * op)
                        };
                        if let Some(h) = self.solid(housing_col) {
                            self.ctx.FillRoundedRectangle(&outer_rr, &h);
                        }
                        let inner_rect = D2D_RECT_F {
                            left: x + 2.6 * s,
                            top: y + 2.0 * s + press_y,
                            right: x + w - 2.6 * s,
                            bottom: y + key_h - (4.8 * s - press_y).max(2.0 * s),
                        };
                        let inner_rr = D2D1_ROUNDED_RECT {
                            rect: inner_rect,
                            radiusX: 4.0 * s,
                            radiusY: 4.0 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(244, 63, 94, op)),
                                    (1.0, rgba(200, 26, 48, op)),
                                ],
                            )
                        } else if is_mod {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(44, 47, 56, 0.98 * op)),
                                    (1.0, rgba(24, 26, 32, 0.98 * op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(252, 253, 255, 0.99 * op)),
                                    (1.0, rgba(232, 236, 242, 0.99 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&inner_rr, &g);
                        }
                        let txt_col = if active || is_mod {
                            rgba(250, 251, 254, op)
                        } else {
                            rgba(20, 22, 28, op)
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, inner_rect, fmt, &tb);
                        }
                    }

                    // 7. Scyrox Pro Edition (Clean Matte White + Scyrox Electric Yellow WASD & active press)
                    "scyrox" => {
                        let is_wasd = is_wasd_bit(key.bit);
                        let press_y = if active { 2.0 * s } else { 0.0 };
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 6.0 * s,
                            radiusY: 6.0 * s,
                        };
                        if let Some(h) = self.solid(rgba(22, 24, 30, 0.96 * op)) {
                            self.ctx.FillRoundedRectangle(&outer_rr, &h);
                        }
                        let inner_rect = D2D_RECT_F {
                            left: x + 2.6 * s,
                            top: y + 2.0 * s + press_y,
                            right: x + w - 2.6 * s,
                            bottom: y + key_h - (4.8 * s - press_y).max(2.0 * s),
                        };
                        let inner_rr = D2D1_ROUNDED_RECT {
                            rect: inner_rect,
                            radiusX: 4.5 * s,
                            radiusY: 4.5 * s,
                        };
                        let fill_col = if active {
                            rgba(250, 204, 21, 0.98 * op) // Scyrox Electric Yellow
                        } else if is_wasd {
                            rgba(254, 243, 199, 0.98 * op) // Soft warm yellow highlight on WASD
                        } else {
                            rgba(244, 245, 248, 0.98 * op)
                        };
                        if let Some(f) = self.solid(fill_col) {
                            self.ctx.FillRoundedRectangle(&inner_rr, &f);
                        }
                        if is_wasd && !active {
                            if let Some(st) = self.solid(rgba(234, 179, 8, 0.95 * op)) {
                                self.ctx.DrawRoundedRectangle(&inner_rr, &st, 1.5 * s, None);
                            }
                        }
                        let txt_col = rgba(16, 18, 24, op);
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, inner_rect, fmt, &tb);
                        }
                    }

                    // 8. WLMouse Beast Magnesium Edition (Chamfered Black Magnesium + Metallic Gold cutout trim)
                    "wlmouse" => {
                        let ch = 6.0 * s;
                        if let Some(geo) = self.build_path(|sink| {
                            sink.BeginFigure(pt(x + ch, y), D2D1_FIGURE_BEGIN_FILLED);
                            sink.AddLine(pt(x + w - ch, y));
                            sink.AddLine(pt(x + w, y + ch));
                            sink.AddLine(pt(x + w, y + key_h - ch));
                            sink.AddLine(pt(x + w - ch, y + key_h));
                            sink.AddLine(pt(x + ch, y + key_h));
                            sink.AddLine(pt(x, y + key_h - ch));
                            sink.AddLine(pt(x, y + ch));
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        }) {
                            let grad = if active {
                                self.linear_grad(
                                    pt(x, y),
                                    pt(x, y + key_h),
                                    &[
                                        (0.0, rgba(242, 198, 78, 0.98 * op)),
                                        (1.0, rgba(196, 144, 34, 0.98 * op)),
                                    ],
                                )
                            } else {
                                self.linear_grad(
                                    pt(x, y),
                                    pt(x, y + key_h),
                                    &[
                                        (0.0, rgba(32, 32, 36, 0.96 * op)),
                                        (1.0, rgba(14, 14, 16, 0.98 * op)),
                                    ],
                                )
                            };
                            if let Some(g) = grad {
                                self.ctx.FillGeometry(&geo, &g, None);
                            }
                            if let Some(st) = self.solid(if active {
                                rgba(255, 242, 198, op)
                            } else {
                                rgba(212, 168, 66, 0.78 * op)
                            }) {
                                self.ctx.DrawGeometry(&geo, &st, 1.5 * s, None);
                            }
                        }
                        // Signature tiny gold triangle notch at top-center (Beast X DNA)
                        if let Some(tri) = self.build_path(|sink| {
                            let cx = x + w * 0.5;
                            sink.BeginFigure(pt(cx - 4.0 * s, y + 2.4 * s), D2D1_FIGURE_BEGIN_FILLED);
                            sink.AddLine(pt(cx + 4.0 * s, y + 2.4 * s));
                            sink.AddLine(pt(cx, y + 6.4 * s));
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        }) {
                            if let Some(tb) = self.solid(if active {
                                rgba(20, 18, 14, 0.9 * op)
                            } else {
                                rgba(224, 178, 72, 0.92 * op)
                            }) {
                                self.ctx.FillGeometry(&tri, &tb, None);
                            }
                        }
                        let txt_col = if active {
                            rgba(16, 14, 10, op)
                        } else {
                            rgba(244, 224, 172, op)
                        };
                        let text_rect = D2D_RECT_F {
                            left: x,
                            top: y + 3.0 * s,
                            right: x + w,
                            bottom: y + key_h,
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, text_rect, fmt, &tb);
                        }
                    }

                    // 9. Razer Huntsman Edition (Matte Stealth Black + Toxic Green #44D62C Chroma backlit legends)
                    "razer" => {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 5.0 * s,
                            radiusY: 5.0 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(78, 232, 52, 0.98 * op)),
                                    (1.0, rgba(46, 176, 26, 0.98 * op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(28, 30, 32, 0.96 * op)),
                                    (1.0, rgba(12, 13, 15, 0.98 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&rr, &g);
                        }
                        if let Some(st) = self.solid(if active {
                            rgba(216, 255, 206, op)
                        } else {
                            rgba(68, 214, 44, 0.45 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &st, 1.4 * s, None);
                        }
                        // Bottom Chroma green underglow strip
                        let bar = D2D_RECT_F {
                            left: x + 6.0 * s,
                            top: y + key_h - 3.5 * s,
                            right: x + w - 6.0 * s,
                            bottom: y + key_h - 1.5 * s,
                        };
                        if let Some(glow) = self.solid(if active {
                            rgba(255, 255, 255, 0.9 * op)
                        } else {
                            rgba(68, 214, 44, 0.85 * op)
                        }) {
                            self.ctx.FillRectangle(&bar, &glow);
                        }
                        let txt_col = if active {
                            rgba(8, 16, 8, op)
                        } else {
                            rgba(82, 235, 58, op)
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    // 10. Superlight / G Pro X Edition (Matte Black sculpted keycaps + Logitech G Cyan #00B8FC legends)
                    _ => {
                        let press_y = if active { 1.8 * s } else { 0.0 };
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + key_h },
                            radiusX: 5.5 * s,
                            radiusY: 5.5 * s,
                        };
                        if let Some(h) = self.solid(rgba(10, 12, 16, 0.98 * op)) {
                            self.ctx.FillRoundedRectangle(&outer_rr, &h);
                        }
                        let inner_rect = D2D_RECT_F {
                            left: x + 2.4 * s,
                            top: y + 2.0 * s + press_y,
                            right: x + w - 2.4 * s,
                            bottom: y + key_h - (4.6 * s - press_y).max(2.0 * s),
                        };
                        let inner_rr = D2D1_ROUNDED_RECT {
                            rect: inner_rect,
                            radiusX: 4.5 * s,
                            radiusY: 4.5 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(38, 204, 255, 0.98 * op)),
                                    (1.0, rgba(0, 148, 224, 0.98 * op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(36, 39, 46, 0.98 * op)),
                                    (1.0, rgba(20, 22, 26, 0.98 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&inner_rr, &g);
                        }
                        if let Some(st) = self.solid(if active {
                            rgba(224, 248, 255, op)
                        } else {
                            rgba(0, 184, 252, 0.42 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&inner_rr, &st, 1.3 * s, None);
                        }
                        let txt_col = if active {
                            rgba(8, 16, 24, op)
                        } else {
                            rgba(56, 204, 255, op)
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, inner_rect, fmt, &tb);
                        }
                    }
                }

                x += w + gap;
                if x - ox > max_right {
                    max_right = x - ox;
                }
            }
        }

        max_right
    }

    // -----------------------------------------------------------------------
    // 10 MOUSE STYLES: 5 ORIGINALS + 5 PRO BRAND SILHOUETTES
    // -----------------------------------------------------------------------
    unsafe fn draw_mouse(
        &self,
        ox: f32,
        oy: f32,
        s: f32,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
    ) {
        match spec.mouse_style.as_str() {
            "tapered-wire" | "chronix-taper" | "arcade-lr" => {
                self.draw_tapered_mouse(ox, oy, s, state, spec);
            }
            "ergo-3d" | "ghost-ergo" => {
                self.draw_ergonomic_mouse(ox, oy, s, state, spec);
            }
            "atk-f1" => {
                self.draw_atk_f1_mouse(ox, oy, s, state, spec);
            }
            "scyrox" => {
                self.draw_scyrox_mouse(ox, oy, s, state, spec);
            }
            "wlmouse" => {
                self.draw_wlmouse_beast(ox, oy, s, state, spec);
            }
            "razer" => {
                self.draw_razer_deathadder(ox, oy, s, state, spec);
            }
            _ => {
                self.draw_superlight_mouse(ox, oy, s, state, spec);
            }
        }
    }

    /// Original Styles 1, 3, 5: Tapered Geometric Gaming Mouse
    unsafe fn draw_tapered_mouse(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let ms = spec.mouse_style.as_str();
        let is_wire = ms == "tapered-wire";
        let is_crimson = ms == "chronix-taper";
        let is_arcade = ms == "arcade-lr";
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);

        let fill_idle = if is_wire {
            rgba(6, 7, 10, 0.82 * op)
        } else if is_crimson {
            rgba(20, 22, 28, 0.88 * op)
        } else {
            rgba(22, 24, 31, 0.95 * op)
        };
        let stroke_idle = if is_wire {
            rgba(248, 249, 252, 0.96 * op)
        } else if is_crimson {
            rgba(235, 240, 248, 0.30 * op)
        } else {
            rgba(116, 124, 144, 0.96 * op)
        };
        let sw = (if is_wire || is_arcade { 2.3 } else { 1.6 }) * s;
        let active_fill = rgba(220, 38, 38, 0.96 * op);
        let active_stroke = rgba(255, 224, 224, op);

        // LMB
        if let Some(geo) = self.build_path(|sink| {
            sink.BeginFigure(p(24.0, 14.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(26.0, 9.0), point2: p(32.0, 6.0), point3: p(42.0, 6.0) });
            sink.AddLine(p(64.0, 6.0));
            sink.AddLine(p(64.0, 32.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(56.0, 32.0), point2: p(53.0, 37.0), point3: p(53.0, 44.0) });
            sink.AddLine(p(53.0, 66.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(53.0, 74.0), point2: p(50.0, 78.0), point3: p(44.0, 78.0) });
            sink.AddLine(p(16.0, 78.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(11.0, 78.0), point2: p(10.0, 74.0), point3: p(11.5, 67.0) });
            sink.AddLine(p(24.0, 14.0));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(b) = self.solid(if lmb { active_fill } else { fill_idle }) {
                self.ctx.FillGeometry(&geo, &b, None);
            }
            if let Some(st) = self.solid(if lmb { active_stroke } else { stroke_idle }) {
                self.ctx.DrawGeometry(&geo, &st, sw, Some(&self.stroke_round));
            }
        }
        // RMB
        if let Some(geo) = self.build_path(|sink| {
            sink.BeginFigure(p(112.0, 14.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(110.0, 9.0), point2: p(104.0, 6.0), point3: p(94.0, 6.0) });
            sink.AddLine(p(72.0, 6.0));
            sink.AddLine(p(72.0, 32.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(80.0, 32.0), point2: p(83.0, 37.0), point3: p(83.0, 44.0) });
            sink.AddLine(p(83.0, 66.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(83.0, 74.0), point2: p(86.0, 78.0), point3: p(92.0, 78.0) });
            sink.AddLine(p(120.0, 78.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(125.0, 78.0), point2: p(126.0, 74.0), point3: p(124.5, 67.0) });
            sink.AddLine(p(112.0, 14.0));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(b) = self.solid(if rmb { active_fill } else { fill_idle }) {
                self.ctx.FillGeometry(&geo, &b, None);
            }
            if let Some(st) = self.solid(if rmb { active_stroke } else { stroke_idle }) {
                self.ctx.DrawGeometry(&geo, &st, sw, Some(&self.stroke_round));
            }
        }
        // Wheel
        let wheel_active = mmb || state.scroll != 0;
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 60.0 * s, top: oy + 38.0 * s, right: ox + 76.0 * s, bottom: oy + 76.0 * s },
            radiusX: 7.5 * s,
            radiusY: 7.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active { active_fill } else { fill_idle }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }
        if let Some(st) = self.solid(if wheel_active { active_stroke } else { stroke_idle }) {
            self.ctx.DrawRoundedRectangle(&wheel_rr, &st, sw, Some(&self.stroke_round));
        }
        // Lower tapered palm
        if let Some(geo) = self.build_path(|sink| {
            sink.BeginFigure(p(16.0, 84.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(p(120.0, 84.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(125.0, 84.0), point2: p(125.5, 89.0), point3: p(124.0, 96.0) });
            sink.AddLine(p(110.0, 180.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(108.5, 187.5), point2: p(103.0, 191.0), point3: p(95.0, 191.0) });
            sink.AddLine(p(41.0, 191.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(33.0, 191.0), point2: p(28.0, 187.5), point3: p(26.5, 180.0) });
            sink.AddLine(p(22.5, 152.0));
            sink.AddLine(p(30.5, 152.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(33.5, 152.0), point2: p(34.5, 149.5), point3: p(34.0, 146.0) });
            sink.AddLine(p(27.0, 100.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(26.0, 95.0), point2: p(22.5, 93.0), point3: p(18.0, 93.0) });
            sink.AddLine(p(13.0, 93.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(11.0, 89.0), point2: p(12.5, 84.0), point3: p(16.0, 84.0) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(b) = self.solid(fill_idle) {
                self.ctx.FillGeometry(&geo, &b, None);
            }
            if let Some(st) = self.solid(stroke_idle) {
                self.ctx.DrawGeometry(&geo, &st, sw, Some(&self.stroke_round));
            }
        }
        // Flush side buttons
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 99.0 } else { 126.0 };
            let x_top = if idx == 0 { 11.5 } else { 14.5 };
            if let Some(geo) = self.build_path(|sink| {
                sink.BeginFigure(p(x_top, y0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(x_top + 9.5, y0));
                sink.AddLine(p(x_top + 12.1, y0 + 22.0));
                sink.AddLine(p(x_top + 2.6, y0 + 22.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(if pressed { active_fill } else { fill_idle }) {
                    self.ctx.FillGeometry(&geo, &b, None);
                }
                if let Some(st) = self.solid(if pressed { active_stroke } else { stroke_idle }) {
                    self.ctx.DrawGeometry(&geo, &st, (sw * 0.85).max(1.2), Some(&self.stroke_round));
                }
            }
        }
        if is_arcade {
            if let (Some(fmt), Some(tb)) = (
                self.make_font("Bahnschrift", 14.5 * s, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL),
                self.solid(rgba(255, 255, 255, op)),
            ) {
                self.draw_centered_text("L", D2D_RECT_F { left: ox + 16.0 * s, top: oy + 24.0 * s, right: ox + 52.0 * s, bottom: oy + 58.0 * s }, &fmt, &tb);
                self.draw_centered_text("R", D2D_RECT_F { left: ox + 84.0 * s, top: oy + 24.0 * s, right: ox + 120.0 * s, bottom: oy + 58.0 * s }, &fmt, &tb);
            }
        }
        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 70.0 * s,
                oy + 140.0 * s,
                25.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: if is_crimson { rgba(239, 68, 68, 0.78 * op) } else { rgba(246, 247, 250, 0.85 * op) },
                    accent: rgba(239, 68, 68, op),
                    dot_idle: rgba(248, 249, 252, op),
                    active_stroke: rgba(255, 224, 224, op),
                    bold_ring: false,
                    crosshair: is_wire || is_arcade,
                },
            );
        }
    }

    /// Original Styles 2 & 4: Ergo 3D & Ghost Ergo
    unsafe fn draw_ergonomic_mouse(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let is_ghost = spec.mouse_style == "ghost-ergo";
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);

        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(68.0, 6.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(94.0, 6.0), point2: p(116.0, 14.0), point3: p(122.0, 32.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(126.0, 54.0), point2: p(118.0, 86.0), point3: p(120.0, 126.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(122.0, 166.0), point2: p(104.0, 194.0), point3: p(68.0, 194.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(32.0, 194.0), point2: p(14.0, 166.0), point3: p(16.0, 126.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(18.0, 86.0), point2: p(10.0, 54.0), point3: p(14.0, 32.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.0, 14.0), point2: p(42.0, 6.0), point3: p(68.0, 6.0) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 66.0 } else { 95.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: ox + 10.5 * s, top: oy + y0 * s, right: ox + 17.5 * s, bottom: oy + (y0 + 25.0) * s },
                radiusX: 3.0 * s,
                radiusY: 3.0 * s,
            };
            if let Some(b) = self.solid(if pressed { rgba(220, 38, 38, op) } else { rgba(30, 33, 40, 0.92 * op) }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
        }
        if let Some(ref geo) = body_geo {
            if is_ghost {
                if let Some(b) = self.solid(rgba(14, 15, 20, 0.48 * op)) {
                    self.ctx.FillGeometry(geo, &b, None);
                }
            } else if let Some(g) = self.linear_grad(
                p(12.0, 90.0),
                p(124.0, 110.0),
                &[
                    (0.0, rgba(22, 24, 30, 0.98 * op)),
                    (0.30, rgba(58, 63, 74, 0.98 * op)),
                    (0.65, rgba(36, 40, 48, 0.98 * op)),
                    (1.0, rgba(16, 18, 23, 0.98 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }
        if lmb {
            if let Some(lgeo) = self.build_path(|sink| {
                sink.BeginFigure(p(64.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(64.0, 74.0));
                sink.AddLine(p(16.0, 74.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(13.0, 56.0), point2: p(13.0, 42.0), point3: p(15.5, 32.0) });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(21.0, 15.0), point2: p(42.0, 8.0), point3: p(64.0, 8.0) });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(220, 38, 38, 0.96 * op)) {
                    self.ctx.FillGeometry(&lgeo, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rgeo) = self.build_path(|sink| {
                sink.BeginFigure(p(72.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(94.0, 8.0), point2: p(115.0, 15.0), point3: p(120.5, 32.0) });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(123.0, 42.0), point2: p(123.0, 56.0), point3: p(120.0, 74.0) });
                sink.AddLine(p(72.0, 74.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(220, 38, 38, 0.96 * op)) {
                    self.ctx.FillGeometry(&rgeo, &b, None);
                }
            }
        }
        if let Some(seam) = self.solid(if is_ghost { rgba(255, 255, 255, 0.30 * op) } else { rgba(8, 10, 14, 0.90 * op) }) {
            self.ctx.DrawLine(p(68.0, 7.0), p(68.0, 74.0), &seam, 1.8 * s, None);
        }
        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(if is_ghost { rgba(255, 255, 255, 0.34 * op) } else { rgba(255, 255, 255, 0.16 * op) }) {
                self.ctx.DrawGeometry(geo, &rim, 1.4 * s, Some(&self.stroke_round));
            }
        }
        let wheel_active = mmb || state.scroll != 0;
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 61.5 * s, top: oy + 23.5 * s, right: ox + 74.5 * s, bottom: oy + 55.5 * s },
            radiusX: 5.5 * s,
            radiusY: 5.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active { rgba(239, 68, 68, op) } else { rgba(38, 42, 52, 0.98 * op) }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }
        if let Some(g) = self.solid(rgba(239, 68, 68, 0.65 * op)) {
            self.ctx.DrawRoundedRectangle(&wheel_rr, &g, 1.2 * s, None);
        }
        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 68.0 * s,
                oy + 142.0 * s,
                30.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: if is_ghost { rgba(255, 255, 255, 0.42 * op) } else { rgba(246, 247, 250, 0.95 * op) },
                    accent: rgba(239, 68, 68, op),
                    dot_idle: rgba(248, 249, 252, op),
                    active_stroke: rgba(255, 210, 210, op),
                    bold_ring: !is_ghost,
                    crosshair: false,
                },
            );
        }
    }

    /// Brand 6: ATK Blazing Sky F1 White (Photo 1: Narrowed front nose channel, clean U-cut button plates,
    /// subtle rear flare, matte black ribbed wheel in top groove, sleek black flush side buttons).
    unsafe fn draw_atk_f1_mouse(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let active_col = rgba(232, 46, 68, 0.96 * op);

        // ATK F1 White: slightly narrower rounded front, tight waist, subtly wider lower rear hump
        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(68.0, 6.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(90.0, 6.0), point2: p(111.0, 12.0), point3: p(115.5, 28.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(118.0, 56.0), point2: p(115.0, 92.0), point3: p(119.5, 134.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(122.5, 168.0), point2: p(102.0, 194.0), point3: p(68.0, 194.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(34.0, 194.0), point2: p(13.5, 168.0), point3: p(16.5, 134.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(21.0, 92.0), point2: p(18.0, 56.0), point3: p(20.5, 28.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(25.0, 12.0), point2: p(46.0, 6.0), point3: p(68.0, 6.0) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Curved sleek black side buttons following left contour (exact Photo 1!)
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 61.0 } else { 91.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: ox + 14.0 * s, top: oy + y0 * s, right: ox + 20.5 * s, bottom: oy + (y0 + 25.0) * s },
                radiusX: 2.5 * s,
                radiusY: 2.5 * s,
            };
            if let Some(b) = self.solid(if pressed { active_col } else { rgba(16, 18, 22, 0.99 * op) }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
        }

        // Clean matte pearl-white studio gradient
        if let Some(ref geo) = body_geo {
            if let Some(g) = self.linear_grad(
                p(16.0, 60.0),
                p(120.0, 150.0),
                &[
                    (0.0, rgba(242, 244, 248, 0.99 * op)),
                    (0.35, rgba(254, 254, 255, 0.99 * op)),
                    (0.75, rgba(232, 235, 241, 0.99 * op)),
                    (1.0, rgba(196, 200, 210, 0.99 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }

        // Subtle dark center trough above scroll wheel (exact Photo 1 nose channel!)
        let trough = D2D_RECT_F {
            left: ox + 61.5 * s,
            top: oy + 6.5 * s,
            right: ox + 74.5 * s,
            bottom: oy + 24.0 * s,
        };
        if let Some(tb) = self.solid(rgba(202, 206, 214, 0.95 * op)) {
            self.ctx.FillRectangle(&trough, &tb);
        }

        // Active LMB / RMB plates
        if lmb {
            if let Some(lg) = self.build_path(|sink| {
                sink.BeginFigure(p(61.5, 7.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(61.5, 56.0));
                sink.AddLine(p(66.5, 56.0));
                sink.AddLine(p(66.5, 85.0));
                sink.AddLine(p(23.0, 85.0));
                sink.AddLine(p(21.0, 29.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(26.0, 13.0), point2: p(44.0, 7.0), point3: p(61.5, 7.0) });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(active_col) {
                    self.ctx.FillGeometry(&lg, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rg) = self.build_path(|sink| {
                sink.BeginFigure(p(74.5, 7.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(92.0, 7.0), point2: p(110.0, 13.0), point3: p(115.0, 29.0) });
                sink.AddLine(p(113.0, 85.0));
                sink.AddLine(p(69.5, 85.0));
                sink.AddLine(p(69.5, 56.0));
                sink.AddLine(p(74.5, 56.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(active_col) {
                    self.ctx.FillGeometry(&rg, &b, None);
                }
            }
        }

        // Crisp ATK F1 dark button-deck U-frame + nose channel + center vertical split
        if let Some(seam) = self.solid(rgba(20, 22, 28, 0.94 * op)) {
            self.ctx.DrawLine(p(61.5, 6.5), p(61.5, 22.0), &seam, 1.2 * s, None);
            self.ctx.DrawLine(p(74.5, 6.5), p(74.5, 22.0), &seam, 1.2 * s, None);
            self.ctx.DrawLine(p(68.0, 54.0), p(68.0, 85.5), &seam, 1.6 * s, None);
            if let Some(deck) = self.build_path(|sink| {
                sink.BeginFigure(p(21.0, 24.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(20.5, 78.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.5, 83.5), point2: p(24.0, 85.5), point3: p(29.5, 85.5) });
                sink.AddLine(p(106.5, 85.5));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(112.0, 85.5), point2: p(115.5, 83.5), point3: p(115.5, 78.0) });
                sink.AddLine(p(115.0, 24.0));
                sink.EndFigure(windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN);
            }) {
                self.ctx.DrawGeometry(&deck, &seam, 1.4 * s, Some(&self.stroke_round));
            }
        }

        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(rgba(150, 156, 168, 0.9 * op)) {
                self.ctx.DrawGeometry(geo, &rim, 1.3 * s, Some(&self.stroke_round));
            }
        }

        // Solid matte black ribbed scroll wheel sitting in top slot
        let wheel_active = mmb || state.scroll != 0;
        let slot_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 60.0 * s, top: oy + 20.5 * s, right: ox + 76.0 * s, bottom: oy + 53.5 * s },
            radiusX: 5.5 * s,
            radiusY: 5.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active { active_col } else { rgba(12, 13, 17, 0.99 * op) }) {
            self.ctx.FillRoundedRectangle(&slot_rr, &b);
        }
        if let Some(rib) = self.solid(rgba(68, 72, 82, 0.72 * op)) {
            for r in 0..5 {
                let ry = oy + (25.5 + r as f32 * 5.4) * s;
                self.ctx.DrawLine(pt(ox + 62.5 * s, ry), pt(ox + 73.5 * s, ry), &rib, 1.1 * s, None);
            }
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 68.0 * s,
                oy + 140.0 * s,
                28.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: rgba(28, 32, 42, 0.85 * op),
                    accent: active_col,
                    dot_idle: rgba(24, 28, 36, op),
                    active_stroke: rgba(255, 224, 224, op),
                    bold_ring: true,
                    crosshair: false,
                },
            );
        }
    }

    /// Brand 7: Scyrox V8 White (Photo 2: Rounded claw-grip high rear hump white shell, ultra-clean
    /// button split deck, signature black swirl-tread scroll wheel, black left side buttons, yellow accent).
    unsafe fn draw_scyrox_mouse(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let active_col = rgba(250, 204, 21, 0.98 * op); // Scyrox Yellow

        // Scyrox V8 bulbous rounded rear hump + narrower front
        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(68.0, 6.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(96.0, 6.0), point2: p(112.0, 15.0), point3: p(116.0, 34.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(119.0, 66.0), point2: p(122.0, 102.0), point3: p(123.0, 138.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(124.0, 174.0), point2: p(100.0, 195.0), point3: p(68.0, 195.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(36.0, 195.0), point2: p(12.0, 174.0), point3: p(13.0, 138.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(14.0, 102.0), point2: p(17.0, 66.0), point3: p(20.0, 34.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(24.0, 15.0), point2: p(40.0, 6.0), point3: p(68.0, 6.0) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Clean black side buttons
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 66.0 } else { 98.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: ox + 11.5 * s, top: oy + y0 * s, right: ox + 18.0 * s, bottom: oy + (y0 + 25.0) * s },
                radiusX: 2.5 * s,
                radiusY: 2.5 * s,
            };
            if let Some(b) = self.solid(if pressed { active_col } else { rgba(16, 18, 22, 0.98 * op) }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
        }

        // Bright pure white to soft shadow studio hump gradient
        if let Some(ref geo) = body_geo {
            if let Some(g) = self.linear_grad(
                p(24.0, 50.0),
                p(116.0, 175.0),
                &[
                    (0.0, rgba(254, 254, 255, 0.99 * op)),
                    (0.55, rgba(242, 244, 248, 0.99 * op)),
                    (0.85, rgba(206, 210, 218, 0.99 * op)),
                    (1.0, rgba(168, 172, 182, 0.99 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }

        if lmb {
            if let Some(lg) = self.build_path(|sink| {
                sink.BeginFigure(p(65.5, 7.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(65.5, 92.0));
                sink.AddLine(p(20.0, 92.0));
                sink.AddLine(p(21.0, 34.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(25.0, 15.0), point2: p(42.0, 7.0), point3: p(65.5, 7.0) });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(active_col) {
                    self.ctx.FillGeometry(&lg, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rg) = self.build_path(|sink| {
                sink.BeginFigure(p(70.5, 7.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(94.0, 7.0), point2: p(111.0, 15.0), point3: p(115.0, 34.0) });
                sink.AddLine(p(116.0, 92.0));
                sink.AddLine(p(70.5, 92.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(active_col) {
                    self.ctx.FillGeometry(&rg, &b, None);
                }
            }
        }

        // Scyrox clean slightly-curved button deck seam (y=92)
        if let Some(seam) = self.solid(rgba(20, 22, 28, 0.90 * op)) {
            self.ctx.DrawLine(p(68.0, 6.5), p(68.0, 93.0), &seam, 1.5 * s, None);
            if let Some(deck) = self.build_path(|sink| {
                sink.BeginFigure(p(20.5, 26.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(19.0, 86.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(19.0, 91.5), point2: p(22.5, 93.0), point3: p(29.0, 93.0) });
                sink.AddLine(p(107.0, 93.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(113.5, 93.0), point2: p(117.0, 91.5), point3: p(117.0, 86.0) });
                sink.AddLine(p(115.5, 26.0));
                sink.EndFigure(windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN);
            }) {
                self.ctx.DrawGeometry(&deck, &seam, 1.3 * s, Some(&self.stroke_round));
            }
        }

        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(rgba(148, 154, 166, 0.9 * op)) {
                self.ctx.DrawGeometry(geo, &rim, 1.3 * s, Some(&self.stroke_round));
            }
        }

        // Signature Scyrox V8 matte-black scroll wheel with diagonal swirl tread lines (Photo 2!)
        let wheel_active = mmb || state.scroll != 0;
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 59.0 * s, top: oy + 24.0 * s, right: ox + 77.0 * s, bottom: oy + 60.0 * s },
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active { active_col } else { rgba(12, 13, 16, 0.99 * op) }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }
        if let Some(swirl) = self.solid(if wheel_active { rgba(24, 24, 28, 0.8 * op) } else { rgba(82, 86, 96, 0.85 * op) }) {
            for r in 0..4 {
                let y0 = 29.0 + r as f32 * 7.2;
                self.ctx.DrawLine(p(61.5, y0 + 2.5), p(74.5, y0 - 1.5), &swirl, 1.3 * s, Some(&self.stroke_round));
            }
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 68.0 * s,
                oy + 144.0 * s,
                28.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: rgba(24, 28, 36, 0.85 * op),
                    accent: rgba(234, 179, 8, op),
                    dot_idle: rgba(20, 22, 28, op),
                    active_stroke: rgba(20, 22, 28, op),
                    bold_ring: true,
                    crosshair: false,
                },
            );
        }
    }

    /// Brand 8: WLMouse Beast X V2 Black & Gold Magnesium (Photo 3: Faceted magnesium shell,
    /// geometric triangular/hexagonal weight-reduction cutouts, gold-rimmed wheel, gold side buttons & triangle emblem).
    unsafe fn draw_wlmouse_beast(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let gold = rgba(226, 182, 74, op);
        let gold_bright = rgba(250, 214, 108, op);
        let hole_col = rgba(8, 9, 11, 0.92 * op);

        // Faceted angular magnesium outer body (exact Photo 3 Beast X silhouette!)
        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(60.0, 6.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(p(76.0, 6.0));
            sink.AddLine(p(82.0, 10.0));
            sink.AddLine(p(116.0, 26.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(122.0, 48.0), point2: p(116.0, 88.0), point3: p(120.0, 128.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(124.0, 166.0), point2: p(102.0, 194.0), point3: p(68.0, 194.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(34.0, 194.0), point2: p(12.0, 166.0), point3: p(16.0, 128.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.0, 88.0), point2: p(14.0, 48.0), point3: p(20.0, 26.0) });
            sink.AddLine(p(54.0, 10.0));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Metallic GOLD side buttons M5 & M4 (Photo 3!)
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 66.0 } else { 94.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: ox + 12.0 * s, top: oy + y0 * s, right: ox + 18.5 * s, bottom: oy + (y0 + 23.0) * s },
                radiusX: 2.0 * s,
                radiusY: 2.0 * s,
            };
            if let Some(b) = self.solid(if pressed { gold_bright } else { gold }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
        }

        // Matte magnesium charcoal gradient shell
        if let Some(ref geo) = body_geo {
            if let Some(g) = self.linear_grad(
                p(14.0, 70.0),
                p(122.0, 130.0),
                &[
                    (0.0, rgba(32, 33, 38, 0.98 * op)),
                    (0.35, rgba(60, 62, 68, 0.98 * op)),
                    (0.70, rgba(38, 40, 46, 0.98 * op)),
                    (1.0, rgba(22, 23, 27, 0.98 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }

        // Active Gold LMB / RMB plates
        if lmb {
            if let Some(lg) = self.build_path(|sink| {
                sink.BeginFigure(p(62.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(62.0, 92.0));
                sink.AddLine(p(19.0, 84.0));
                sink.AddLine(p(20.0, 26.0));
                sink.AddLine(p(54.0, 10.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(226, 178, 62, 0.92 * op)) {
                    self.ctx.FillGeometry(&lg, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rg) = self.build_path(|sink| {
                sink.BeginFigure(p(74.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(82.0, 10.0));
                sink.AddLine(p(116.0, 26.0));
                sink.AddLine(p(117.0, 84.0));
                sink.AddLine(p(74.0, 92.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(226, 178, 62, 0.92 * op)) {
                    self.ctx.FillGeometry(&rg, &b, None);
                }
            }
        }

        // Signature WLMouse Beast X geometric skeletal magnesium cutouts (exact Photo 3 lattice!)
        let cutouts: &[&[(f32, f32)]] = &[
            // Upper deck left/right open triangular & trapezoid cutouts
            &[(23.0, 62.0), (50.0, 56.0), (36.0, 82.0)],
            &[(43.0, 85.0), (56.0, 59.0), (61.0, 88.0)],
            &[(113.0, 62.0), (86.0, 56.0), (100.0, 82.0)],
            &[(93.0, 85.0), (80.0, 59.0), (75.0, 88.0)],
            // Mid-body large magnesium exoskeleton ribs flanking center spine
            &[(22.0, 99.0), (45.0, 105.0), (39.0, 134.0), (21.0, 122.0)],
            &[(114.0, 99.0), (91.0, 105.0), (97.0, 134.0), (115.0, 122.0)],
            // Lower palm wing polygonal cutouts + bottom vent slot
            &[(22.0, 144.0), (39.0, 143.0), (44.0, 174.0), (27.0, 166.0)],
            &[(114.0, 144.0), (97.0, 143.0), (92.0, 174.0), (109.0, 166.0)],
            &[(48.0, 181.0), (88.0, 181.0), (82.0, 189.0), (54.0, 189.0)],
        ];
        if let Some(hb) = self.solid(hole_col) {
            for poly in cutouts {
                if let Some(cg) = self.build_path(|sink| {
                    sink.BeginFigure(p(poly[0].0, poly[0].1), D2D1_FIGURE_BEGIN_FILLED);
                    for &(px, py) in &poly[1..] {
                        sink.AddLine(p(px, py));
                    }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                }) {
                    self.ctx.FillGeometry(&cg, &hb, None);
                }
            }
        }

        // Center curved split & magnesium body outline
        if let Some(seam) = self.solid(rgba(10, 11, 14, 0.95 * op)) {
            self.ctx.DrawLine(p(68.0, 10.0), p(68.0, 98.0), &seam, 1.8 * s, None);
            if let Some(arc) = self.build_path(|sink| {
                sink.BeginFigure(p(19.0, 84.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(42.0, 98.0), point2: p(94.0, 98.0), point3: p(117.0, 84.0) });
                sink.EndFigure(windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN);
            }) {
                self.ctx.DrawGeometry(&arc, &seam, 1.6 * s, Some(&self.stroke_round));
            }
        }
        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(rgba(196, 156, 62, 0.65 * op)) {
                self.ctx.DrawGeometry(geo, &rim, 1.5 * s, Some(&self.stroke_round));
            }
        }

        // Signature Gold-Rimmed Scroll Wheel (Photo 3!)
        let wheel_active = mmb || state.scroll != 0;
        let well_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 59.0 * s, top: oy + 22.0 * s, right: ox + 77.0 * s, bottom: oy + 58.0 * s },
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        if let Some(wb) = self.solid(rgba(10, 11, 14, 0.98 * op)) {
            self.ctx.FillRoundedRectangle(&well_rr, &wb);
        }
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 61.5 * s, top: oy + 24.5 * s, right: ox + 74.5 * s, bottom: oy + 55.5 * s },
            radiusX: 5.0 * s,
            radiusY: 5.0 * s,
        };
        if let Some(b) = self.solid(if wheel_active { gold_bright } else { rgba(26, 28, 34, 0.98 * op) }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }
        if let Some(gr) = self.solid(gold) {
            self.ctx.DrawRoundedRectangle(&wheel_rr, &gr, 1.8 * s, None);
        }

        // Iconic Gold Inverted Triangle Beast Emblem at center spine (y=103..115)
        if let Some(tri) = self.build_path(|sink| {
            sink.BeginFigure(p(61.0, 102.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(p(75.0, 102.0));
            sink.AddLine(p(68.0, 114.0));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(gb) = self.solid(gold) {
                self.ctx.FillGeometry(&tri, &gb, None);
            }
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 68.0 * s,
                oy + 148.0 * s,
                26.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: gold,
                    accent: gold_bright,
                    dot_idle: rgba(255, 240, 198, op),
                    active_stroke: rgba(255, 248, 224, op),
                    bold_ring: false,
                    crosshair: true,
                },
            );
        }
    }

    /// Brand 9: Razer DeathAdder Black & Neon Green (Photo 4: Iconic flared front ergonomic wings,
    /// stealth matte black shell, glowing Razer Toxic Green #44D62C scroll rails & palm glow).
    unsafe fn draw_razer_deathadder(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let razer_green = rgba(68, 214, 44, op);
        let razer_hi = rgba(154, 252, 136, op);

        // Tiny front cable stub (exact Photo 4 detail!)
        if let Some(cb) = self.solid(rgba(22, 24, 28, 0.95 * op)) {
            self.ctx.DrawLine(p(68.0, 2.0), p(68.0, 12.0), &cb, 4.0 * s, None);
        }

        // Iconic asymmetric right-handed Razer DeathAdder flared wings + ergonomic right slope (Photo 4!)
        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(60.0, 9.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(p(76.0, 9.0));
            // Right wing slopes slightly lower and flares outward
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(96.0, 10.0), point2: p(118.0, 16.0), point3: p(126.0, 29.0) });
            // Deep right ergonomic waist curve
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(123.0, 56.0), point2: p(114.0, 86.0), point3: p(118.0, 128.0) });
            // Full rounded lower right palm
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(121.0, 168.0), point2: p(100.0, 194.0), point3: p(66.0, 194.0) });
            // Rounded lower left palm
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(32.0, 194.0), point2: p(16.0, 166.0), point3: p(19.0, 124.0) });
            // Iconic left thumb scoop curving up into higher flared left LMB corner
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(22.0, 82.0), point2: p(13.0, 52.0), point3: p(10.0, 23.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.0, 12.0), point2: p(40.0, 9.0), point3: p(60.0, 9.0) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Side buttons hugging left waist
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 66.0 } else { 96.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: ox + 12.0 * s, top: oy + y0 * s, right: ox + 19.0 * s, bottom: oy + (y0 + 25.0) * s },
                radiusX: 2.5 * s,
                radiusY: 2.5 * s,
            };
            if let Some(b) = self.solid(if pressed { razer_green } else { rgba(24, 26, 30, 0.98 * op) }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
        }

        // Matte stealth-black sculpted shading
        if let Some(ref geo) = body_geo {
            if let Some(g) = self.linear_grad(
                p(12.0, 80.0),
                p(126.0, 110.0),
                &[
                    (0.0, rgba(20, 22, 26, 0.99 * op)),
                    (0.32, rgba(50, 53, 60, 0.99 * op)),
                    (0.68, rgba(32, 34, 40, 0.99 * op)),
                    (1.0, rgba(14, 15, 18, 0.99 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }

        // Active Razer Green LMB / RMB flares
        if lmb {
            if let Some(lg) = self.build_path(|sink| {
                sink.BeginFigure(p(64.0, 10.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(64.0, 78.0));
                sink.AddLine(p(17.0, 78.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(14.0, 56.0), point2: p(11.0, 40.0), point3: p(10.5, 26.0) });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.0, 14.0), point2: p(40.0, 10.0), point3: p(64.0, 10.0) });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(68, 214, 44, 0.92 * op)) {
                    self.ctx.FillGeometry(&lg, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rg) = self.build_path(|sink| {
                sink.BeginFigure(p(72.0, 10.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(96.0, 10.0), point2: p(116.0, 14.0), point3: p(125.5, 26.0) });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(125.0, 40.0), point2: p(122.0, 56.0), point3: p(119.0, 78.0) });
                sink.AddLine(p(72.0, 78.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(68, 214, 44, 0.92 * op)) {
                    self.ctx.FillGeometry(&rg, &b, None);
                }
            }
        }

        // DeathAdder continuous seamless top center groove (no horizontal cut — pure unibody!)
        if let Some(seam) = self.solid(rgba(8, 9, 12, 0.95 * op)) {
            self.ctx.DrawLine(p(68.0, 10.0), p(68.0, 96.0), &seam, 1.8 * s, None);
        }
        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(rgba(68, 214, 44, 0.36 * op)) {
                self.ctx.DrawGeometry(geo, &rim, 1.4 * s, Some(&self.stroke_round));
            }
        }

        // Signature Razer Glowing Neon-Green Scroll Wheel Side Rails (Photo 4!)
        let wheel_active = mmb || state.scroll != 0;
        let well_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 59.0 * s, top: oy + 22.0 * s, right: ox + 77.0 * s, bottom: oy + 58.0 * s },
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        if let Some(wb) = self.solid(rgba(8, 9, 11, 0.98 * op)) {
            self.ctx.FillRoundedRectangle(&well_rr, &wb);
        }
        // Twin glowing neon green rails flanking the wheel
        if let Some(gb) = self.solid(razer_green) {
            self.ctx.FillRectangle(&D2D_RECT_F { left: ox + 60.5 * s, top: oy + 24.5 * s, right: ox + 63.0 * s, bottom: oy + 55.5 * s }, &gb);
            self.ctx.FillRectangle(&D2D_RECT_F { left: ox + 73.0 * s, top: oy + 24.5 * s, right: ox + 75.5 * s, bottom: oy + 55.5 * s }, &gb);
        }
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 63.0 * s, top: oy + 24.5 * s, right: ox + 73.0 * s, bottom: oy + 55.5 * s },
            radiusX: 3.5 * s,
            radiusY: 3.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active { razer_green } else { rgba(24, 26, 30, 0.98 * op) }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 68.0 * s,
                oy + 144.0 * s,
                29.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: razer_green,
                    accent: razer_hi,
                    dot_idle: razer_green,
                    active_stroke: rgba(235, 255, 232, op),
                    bold_ring: true,
                    crosshair: false,
                },
            );
        }
    }

    /// Brand 10: Logitech G Pro X Superlight 2 Black (Photo 5: Smooth matte-black symmetrical
    /// oval potato silhouette, separate crisp LMB/RMB plates, metallic-silver rim scroll wheel,
    /// iconic glowing cyan DPI LED dot below split, and G-Pro cyan radar).
    unsafe fn draw_superlight_mouse(
        &self,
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
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let g_cyan = rgba(0, 184, 252, op);
        let g_hi = rgba(168, 236, 255, op);

        // Smooth symmetrical G Pro X Superlight silhouette (Photo 5!)
        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(68.0, 6.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(98.0, 6.0), point2: p(116.0, 22.0), point3: p(118.0, 48.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(120.0, 80.0), point2: p(116.0, 102.0), point3: p(119.0, 134.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(122.0, 168.0), point2: p(100.0, 194.0), point3: p(68.0, 194.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(36.0, 194.0), point2: p(14.0, 168.0), point3: p(17.0, 134.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.0, 102.0), point2: p(16.0, 80.0), point3: p(18.0, 48.0) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(20.0, 22.0), point2: p(38.0, 6.0), point3: p(68.0, 6.0) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Sleek flush matte-black left side buttons
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 66.0 } else { 95.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: ox + 12.5 * s, top: oy + y0 * s, right: ox + 19.0 * s, bottom: oy + (y0 + 24.0) * s },
                radiusX: 2.5 * s,
                radiusY: 2.5 * s,
            };
            if let Some(b) = self.solid(if pressed { g_cyan } else { rgba(22, 24, 28, 0.98 * op) }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
        }

        // Deep matte obsidian Superlight studio shading
        if let Some(ref geo) = body_geo {
            if let Some(g) = self.linear_grad(
                p(16.0, 70.0),
                p(120.0, 130.0),
                &[
                    (0.0, rgba(16, 17, 20, 0.99 * op)),
                    (0.32, rgba(40, 43, 50, 0.99 * op)),
                    (0.68, rgba(24, 26, 31, 0.99 * op)),
                    (1.0, rgba(12, 13, 16, 0.99 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }

        if lmb {
            if let Some(lg) = self.build_path(|sink| {
                sink.BeginFigure(p(65.5, 7.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(65.5, 86.0));
                sink.AddLine(p(22.0, 86.0));
                sink.AddLine(p(20.0, 44.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(22.0, 22.0), point2: p(39.0, 7.0), point3: p(65.5, 7.0) });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(0, 184, 252, 0.92 * op)) {
                    self.ctx.FillGeometry(&lg, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rg) = self.build_path(|sink| {
                sink.BeginFigure(p(70.5, 7.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(97.0, 7.0), point2: p(114.0, 22.0), point3: p(116.0, 44.0) });
                sink.AddLine(p(114.0, 86.0));
                sink.AddLine(p(70.5, 86.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(rgba(0, 184, 252, 0.92 * op)) {
                    self.ctx.FillGeometry(&rg, &b, None);
                }
            }
        }

        // Crisp Superlight separate button deck seams
        if let Some(seam) = self.solid(rgba(6, 7, 10, 0.98 * op)) {
            self.ctx.DrawLine(p(68.0, 6.5), p(68.0, 87.0), &seam, 1.6 * s, None);
            if let Some(deck) = self.build_path(|sink| {
                sink.BeginFigure(p(20.5, 32.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(22.0, 82.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(22.5, 86.0), point2: p(26.0, 87.5), point3: p(31.0, 87.5) });
                sink.AddLine(p(105.0, 87.5));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(110.0, 87.5), point2: p(113.5, 86.0), point3: p(114.0, 82.0) });
                sink.AddLine(p(115.5, 32.0));
                sink.EndFigure(windows::Win32::Graphics::Direct2D::Common::D2D1_FIGURE_END_OPEN);
            }) {
                self.ctx.DrawGeometry(&deck, &seam, 1.4 * s, Some(&self.stroke_round));
            }
        }
        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(rgba(255, 255, 255, 0.22 * op)) {
                self.ctx.DrawGeometry(geo, &rim, 1.4 * s, Some(&self.stroke_round));
            }
        }

        // Signature Two-Tone Silver-Rimmed Superlight Scroll Wheel (Photo 5!)
        let wheel_active = mmb || state.scroll != 0;
        let well_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 59.5 * s, top: oy + 24.0 * s, right: ox + 76.5 * s, bottom: oy + 58.0 * s },
            radiusX: 6.5 * s,
            radiusY: 6.5 * s,
        };
        if let Some(wb) = self.solid(rgba(8, 9, 12, 0.99 * op)) {
            self.ctx.FillRoundedRectangle(&well_rr, &wb);
        }
        if let Some(silver) = self.solid(rgba(210, 215, 224, 0.92 * op)) {
            self.ctx.FillRectangle(&D2D_RECT_F { left: ox + 61.5 * s, top: oy + 26.5 * s, right: ox + 63.8 * s, bottom: oy + 55.5 * s }, &silver);
            self.ctx.FillRectangle(&D2D_RECT_F { left: ox + 72.2 * s, top: oy + 26.5 * s, right: ox + 74.5 * s, bottom: oy + 55.5 * s }, &silver);
        }
        let tread_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: ox + 63.5 * s, top: oy + 26.5 * s, right: ox + 72.5 * s, bottom: oy + 55.5 * s },
            radiusX: 3.0 * s,
            radiusY: 3.0 * s,
        };
        if let Some(b) = self.solid(if wheel_active { g_cyan } else { rgba(24, 26, 31, 0.98 * op) }) {
            self.ctx.FillRoundedRectangle(&tread_rr, &b);
        }

        // Iconic Glowing Cyan-Blue DPI LED Dot centered below button deck (Photo 5!)
        if let Some(halo) = self.solid(rgba(0, 184, 252, 0.35 * op)) {
            self.ctx.FillEllipse(&D2D1_ELLIPSE { point: p(68.0, 99.0), radiusX: 5.2 * s, radiusY: 5.2 * s }, &halo);
        }
        if let Some(led) = self.solid(g_hi) {
            self.ctx.FillEllipse(&D2D1_ELLIPSE { point: p(68.0, 99.0), radiusX: 2.6 * s, radiusY: 2.6 * s }, &led);
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(
                ox + 68.0 * s,
                oy + 146.0 * s,
                28.0 * s,
                s,
                state,
                &RadarStyle {
                    ring: rgba(180, 192, 210, 0.78 * op),
                    accent: g_cyan,
                    dot_idle: g_hi,
                    active_stroke: rgba(232, 248, 255, op),
                    bold_ring: true,
                    crosshair: false,
                },
            );
        } else if let (Some(fmt), Some(tb)) = (
            self.make_font("Bahnschrift", 28.0 * s, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STRETCH_NORMAL),
            self.solid(rgba(148, 156, 170, 0.72 * op)),
        ) {
            self.draw_centered_text(
                "G",
                D2D_RECT_F { left: ox + 46.0 * s, top: oy + 128.0 * s, right: ox + 90.0 * s, bottom: oy + 166.0 * s },
                &fmt,
                &tb,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_mouse_radar(
        &self,
        rcx: f32,
        rcy: f32,
        rr: f32,
        s: f32,
        state: &InputOverlayState,
        rs: &RadarStyle,
    ) {
        let mouse_moving =
            (state.mouse_x * state.mouse_x + state.mouse_y * state.mouse_y).sqrt() > 0.08;

        let ring_w = (if rs.bold_ring { 3.2 } else { 1.9 }) * s;
        if let Some(st) = self.solid(rs.ring) {
            self.ctx.DrawEllipse(
                &D2D1_ELLIPSE { point: pt(rcx, rcy), radiusX: rr, radiusY: rr },
                &st,
                ring_w,
                None,
            );
        }

        if rs.crosshair {
            let mut ax_col = rs.ring;
            ax_col.a *= 0.35;
            if let Some(ax) = self.solid(ax_col) {
                self.ctx.DrawLine(pt(rcx - rr + 4.0 * s, rcy), pt(rcx + rr - 4.0 * s, rcy), &ax, 1.0 * s, None);
                self.ctx.DrawLine(pt(rcx, rcy - rr + 4.0 * s), pt(rcx, rcy + rr - 4.0 * s), &ax, 1.0 * s, None);
            }
        }

        let travel = rr - (if rs.bold_ring { 8.0 } else { 6.0 }) * s;
        let dot_x = rcx + state.mouse_x * travel;
        let dot_y = rcy + state.mouse_y * travel;

        if mouse_moving {
            if let Some(line) = self.solid(rs.accent) {
                self.ctx.DrawLine(pt(rcx, rcy), pt(dot_x, dot_y), &line, 2.4 * s, Some(&self.stroke_round));
            }
        }

        let dot_r = (if rs.bold_ring { 6.0 } else if mouse_moving { 5.4 } else { 4.5 }) * s;
        let dot_col = if mouse_moving { rs.accent } else { rs.dot_idle };
        if let Some(db) = self.solid(dot_col) {
            self.ctx.FillEllipse(&D2D1_ELLIPSE { point: pt(dot_x, dot_y), radiusX: dot_r, radiusY: dot_r }, &db);
        }
        if mouse_moving {
            if let Some(db_rim) = self.solid(rs.active_stroke) {
                self.ctx.DrawEllipse(
                    &D2D1_ELLIPSE { point: pt(dot_x, dot_y), radiusX: dot_r, radiusY: dot_r },
                    &db_rim,
                    1.2 * s,
                    None,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_even_aligned_dimensions_for_all_10_by_10_styles() {
        let kb_styles = [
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
        let mouse_styles = [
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
        for kb in kb_styles {
            for ms in mouse_styles {
                let mut s = AppSettings::default();
                s.overlay_keyboard_style = kb.to_string();
                s.overlay_mouse_style = ms.to_string();
                let spec = OverlayRenderSpec::from_settings(&s);
                let (w, h) = D2dOverlayRenderer::compute_dims(&spec, 1080);
                assert!(w >= 400 && w % 2 == 0);
                assert!(h >= 200 && h % 2 == 0);
            }
        }
    }
}
