//! 100% Native GPU-Accelerated Direct2D + DirectWrite Input Overlay Renderer.
//!
//! Supports independent mix-and-match customization across 10 Keyboard Styles and 10 Mouse Styles.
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

struct MousePalette {
    fill_idle: D2D1_COLOR_F,
    stroke_idle: D2D1_COLOR_F,
    active_fill: D2D1_COLOR_F,
    active_stroke: D2D1_COLOR_F,
    accent: D2D1_COLOR_F,
    radar_ring: D2D1_COLOR_F,
    dot_idle: D2D1_COLOR_F,
    wheel_idle: D2D1_COLOR_F,
    wheel_well: D2D1_COLOR_F,
    stroke_w: f32,
    bold_ring: bool,
    crosshair: bool,
    lr_labels: bool,
    transparent_body: bool,
    light_shell: bool,
    text_color: D2D1_COLOR_F,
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
        let mouse_w = if spec.show_mouse { 142.0 } else { 0.0 };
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
                DWRITE_FONT_STYLE_NORMAL, // Always upright so skewed styles never double-slant!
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
    // 10 DISTINCT KEYBOARD STYLES (ALL CAPS, ZERO DOUBLE-SLANT)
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
                // Upright condensed Bahnschrift inside clean ~8.5 deg skew (no double-slant!)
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
            "tactile-3d" | "arctic-white" => (
                self.make_font(
                    "Segoe UI",
                    16.0 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
                self.make_font(
                    "Segoe UI",
                    11.5 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
            ),
            "minimal-ghost" | "stealth-outline" => (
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
                    17.5 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
                self.make_font(
                    "Bahnschrift",
                    12.0 * s,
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
                let label = key.label; // Already ALL CAPS
                let fmt_opt = if label.len() > 2 {
                    fmt_word.as_ref()
                } else {
                    fmt_single.as_ref()
                };

                match kb {
                    "slant-wire" => {
                        // Clean subtle ~8.5 deg skew with UPRIGHT condensed ALL CAPS font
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
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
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
                            self.ctx.DrawRoundedRectangle(
                                &rr,
                                &stroke,
                                2.1 * s,
                                Some(&self.stroke_round),
                            );
                        }
                        if let (Some(fmt), Some(tb)) =
                            (fmt_opt, self.solid(rgba(255, 255, 255, op)))
                        {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                        self.ctx.SetTransform(&Matrix3x2::identity());
                    }

                    "tactile-3d" => {
                        // Sculpted 3D dark mechanical keycaps, ALL CAPS
                        let press_y = if active { 2.0 * s } else { 0.0 };
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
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
                        if let (Some(fmt), Some(tb)) =
                            (fmt_opt, self.solid(rgba(245, 246, 250, op)))
                        {
                            self.draw_centered_text(label, inner_rect, fmt, &tb);
                        }
                    }

                    "arctic-white" => {
                        // Crisp matte white/silver 3D keycaps with dark legends & crimson active
                        let press_y = if active { 2.0 * s } else { 0.0 };
                        let outer_rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
                            radiusX: 6.0 * s,
                            radiusY: 6.0 * s,
                        };
                        if let Some(housing) = self.solid(rgba(168, 174, 188, 0.96 * op)) {
                            self.ctx.FillRoundedRectangle(&outer_rr, &housing);
                        }
                        let inner_rect = D2D_RECT_F {
                            left: x + 2.8 * s,
                            top: y + 2.0 * s + press_y,
                            right: x + w - 2.8 * s,
                            bottom: y + key_h - (5.0 * s - press_y).max(2.0 * s),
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
                                    (0.0, rgba(239, 68, 68, op)),
                                    (1.0, rgba(185, 28, 28, op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, inner_rect.top),
                                pt(x, inner_rect.bottom),
                                &[
                                    (0.0, rgba(252, 253, 255, 0.98 * op)),
                                    (1.0, rgba(226, 230, 238, 0.98 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&inner_rr, &g);
                        }
                        if let Some(rim) = self.solid(if active {
                            rgba(255, 210, 210, 0.8 * op)
                        } else {
                            rgba(255, 255, 255, 0.9 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&inner_rr, &rim, 1.0 * s, None);
                        }
                        let txt_col = if active {
                            rgba(255, 255, 255, op)
                        } else {
                            rgba(20, 23, 30, op)
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, inner_rect, fmt, &tb);
                        }
                    }

                    "carbon-mech" => {
                        // Chamfered angular tactical carbon keycaps with top crimson LED accent bar
                        let ch = 5.5 * s;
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
                            if let Some(fill) = self.solid(if active {
                                rgba(210, 34, 34, 0.95 * op)
                            } else {
                                rgba(18, 20, 26, 0.92 * op)
                            }) {
                                self.ctx.FillGeometry(&geo, &fill, None);
                            }
                            if let Some(st) = self.solid(if active {
                                rgba(255, 190, 190, op)
                            } else {
                                rgba(72, 78, 94, 0.95 * op)
                            }) {
                                self.ctx.DrawGeometry(&geo, &st, 1.5 * s, None);
                            }
                        }
                        // Top tactical LED bar inside each key
                        let bar_rect = D2D_RECT_F {
                            left: x + 8.0 * s,
                            top: y + 3.2 * s,
                            right: x + w - 8.0 * s,
                            bottom: y + 5.6 * s,
                        };
                        if let Some(led) = self.solid(if active {
                            rgba(255, 255, 255, 0.95 * op)
                        } else {
                            rgba(220, 38, 38, 0.78 * op)
                        }) {
                            self.ctx.FillRectangle(&bar_rect, &led);
                        }
                        let text_rect = D2D_RECT_F {
                            left: x,
                            top: y + 3.0 * s,
                            right: x + w,
                            bottom: y + key_h,
                        };
                        if let (Some(fmt), Some(tb)) =
                            (fmt_opt, self.solid(rgba(244, 246, 250, op)))
                        {
                            self.draw_centered_text(label, text_rect, fmt, &tb);
                        }
                    }

                    "stealth-outline" => {
                        // Zero-fill transparent interior with crisp white outline only
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
                            radiusX: 5.5 * s,
                            radiusY: 5.5 * s,
                        };
                        if active {
                            if let Some(fill) = self.solid(rgba(220, 38, 38, 0.88 * op)) {
                                self.ctx.FillRoundedRectangle(&rr, &fill);
                            }
                        }
                        if let Some(st) = self.solid(if active {
                            rgba(255, 210, 210, op)
                        } else {
                            rgba(245, 247, 252, 0.86 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &st, 1.6 * s, None);
                        }
                        if let (Some(fmt), Some(tb)) =
                            (fmt_opt, self.solid(rgba(255, 255, 255, op)))
                        {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    "obsidian-gold" => {
                        // Deep matte black keycaps with championship gold border & active highlight
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
                            radiusX: 6.0 * s,
                            radiusY: 6.0 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(245, 190, 56, 0.98 * op)),
                                    (1.0, rgba(196, 134, 22, 0.98 * op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(24, 22, 19, 0.94 * op)),
                                    (1.0, rgba(12, 11, 10, 0.96 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&rr, &g);
                        }
                        if let Some(st) = self.solid(if active {
                            rgba(255, 240, 192, op)
                        } else {
                            rgba(218, 168, 62, 0.72 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &st, 1.6 * s, None);
                        }
                        let txt_col = if active {
                            rgba(16, 14, 10, op)
                        } else {
                            rgba(246, 232, 198, op)
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    "cyber-ice" => {
                        // Cool deep slate keycaps with crisp ice-cyan outline & active highlight
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
                            radiusX: 6.0 * s,
                            radiusY: 6.0 * s,
                        };
                        let grad = if active {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(56, 189, 248, 0.96 * op)),
                                    (1.0, rgba(2, 132, 199, 0.96 * op)),
                                ],
                            )
                        } else {
                            self.linear_grad(
                                pt(x, y),
                                pt(x, y + key_h),
                                &[
                                    (0.0, rgba(18, 28, 42, 0.90 * op)),
                                    (1.0, rgba(10, 17, 28, 0.94 * op)),
                                ],
                            )
                        };
                        if let Some(g) = grad {
                            self.ctx.FillRoundedRectangle(&rr, &g);
                        }
                        if let Some(st) = self.solid(if active {
                            rgba(224, 246, 255, op)
                        } else {
                            rgba(56, 189, 248, 0.65 * op)
                        }) {
                            self.ctx.DrawRoundedRectangle(&rr, &st, 1.5 * s, None);
                        }
                        let txt_col = if active {
                            rgba(8, 18, 28, op)
                        } else {
                            rgba(224, 244, 255, op)
                        };
                        if let (Some(fmt), Some(tb)) = (fmt_opt, self.solid(txt_col)) {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    "chronix-crimson" => {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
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
                        if let (Some(fmt), Some(tb)) =
                            (fmt_opt, self.solid(rgba(248, 249, 252, op)))
                        {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
                        }
                    }

                    "minimal-ghost" => {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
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

                    _ => {
                        // arcade-contrast
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: x,
                                top: y,
                                right: x + w,
                                bottom: y + key_h,
                            },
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
                        if let (Some(fmt), Some(tb)) =
                            (fmt_opt, self.solid(rgba(255, 255, 255, op)))
                        {
                            self.draw_centered_text(label, rr.rect, fmt, &tb);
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
    // 10 DISTINCT MOUSE STYLES ACROSS 3 VECTOR SILHOUETTES (TAPERED / ERGO / SYMMETRICAL)
    // -----------------------------------------------------------------------
    unsafe fn draw_mouse(
        &self,
        ox: f32,
        oy: f32,
        s: f32,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
    ) {
        let op = spec.opacity.clamp(0.35, 1.0);
        let ms = spec.mouse_style.as_str();

        let pal = match ms {
            "tapered-wire" => MousePalette {
                fill_idle: rgba(6, 7, 10, 0.82 * op),
                stroke_idle: rgba(248, 249, 252, 0.96 * op),
                active_fill: rgba(220, 38, 38, 0.96 * op),
                active_stroke: rgba(255, 224, 224, op),
                accent: rgba(239, 68, 68, op),
                radar_ring: rgba(246, 247, 250, 0.85 * op),
                dot_idle: rgba(248, 249, 252, op),
                wheel_idle: rgba(6, 7, 10, 0.82 * op),
                wheel_well: rgba(6, 7, 10, 0.9 * op),
                stroke_w: 2.3,
                bold_ring: false,
                crosshair: true,
                lr_labels: false,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(255, 255, 255, op),
            },
            "chronix-taper" => MousePalette {
                fill_idle: rgba(20, 22, 28, 0.88 * op),
                stroke_idle: rgba(235, 240, 248, 0.30 * op),
                active_fill: rgba(220, 38, 38, 0.96 * op),
                active_stroke: rgba(252, 165, 165, op),
                accent: rgba(239, 68, 68, op),
                radar_ring: rgba(239, 68, 68, 0.78 * op),
                dot_idle: rgba(248, 249, 252, op),
                wheel_idle: rgba(26, 28, 35, 0.92 * op),
                wheel_well: rgba(12, 13, 17, 0.95 * op),
                stroke_w: 1.6,
                bold_ring: false,
                crosshair: false,
                lr_labels: false,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(255, 255, 255, op),
            },
            "arcade-lr" => MousePalette {
                fill_idle: rgba(22, 24, 31, 0.95 * op),
                stroke_idle: rgba(116, 124, 144, 0.96 * op),
                active_fill: rgba(220, 38, 38, op),
                active_stroke: rgba(255, 255, 255, op),
                accent: rgba(239, 68, 68, op),
                radar_ring: rgba(220, 226, 236, 0.75 * op),
                dot_idle: rgba(255, 255, 255, op),
                wheel_idle: rgba(30, 33, 42, 0.95 * op),
                wheel_well: rgba(12, 13, 17, 0.95 * op),
                stroke_w: 2.2,
                bold_ring: false,
                crosshair: true,
                lr_labels: true,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(255, 255, 255, op),
            },
            "gold-taper" => MousePalette {
                fill_idle: rgba(16, 15, 13, 0.94 * op),
                stroke_idle: rgba(218, 168, 62, 0.85 * op),
                active_fill: rgba(232, 174, 42, 0.96 * op),
                active_stroke: rgba(255, 242, 198, op),
                accent: rgba(245, 192, 66, op),
                radar_ring: rgba(218, 168, 62, 0.85 * op),
                dot_idle: rgba(255, 238, 190, op),
                wheel_idle: rgba(30, 26, 18, 0.96 * op),
                wheel_well: rgba(10, 9, 8, 0.96 * op),
                stroke_w: 1.9,
                bold_ring: false,
                crosshair: false,
                lr_labels: false,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(255, 240, 200, op),
            },
            "ghost-ergo" => MousePalette {
                fill_idle: rgba(14, 15, 20, 0.48 * op),
                stroke_idle: rgba(255, 255, 255, 0.34 * op),
                active_fill: rgba(220, 38, 38, 0.92 * op),
                active_stroke: rgba(255, 200, 200, op),
                accent: rgba(239, 68, 68, op),
                radar_ring: rgba(255, 255, 255, 0.42 * op),
                dot_idle: rgba(240, 244, 250, op),
                wheel_idle: rgba(28, 30, 38, 0.72 * op),
                wheel_well: rgba(10, 11, 15, 0.65 * op),
                stroke_w: 1.4,
                bold_ring: false,
                crosshair: false,
                lr_labels: false,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(255, 255, 255, op),
            },
            "stealth-wire" => MousePalette {
                fill_idle: rgba(0, 0, 0, 0.0),
                stroke_idle: rgba(246, 248, 252, 0.88 * op),
                active_fill: rgba(220, 38, 38, 0.88 * op),
                active_stroke: rgba(255, 215, 215, op),
                accent: rgba(239, 68, 68, op),
                radar_ring: rgba(246, 248, 252, 0.72 * op),
                dot_idle: rgba(255, 255, 255, op),
                wheel_idle: rgba(0, 0, 0, 0.0),
                wheel_well: rgba(0, 0, 0, 0.0),
                stroke_w: 1.8,
                bold_ring: false,
                crosshair: false,
                lr_labels: false,
                transparent_body: true,
                light_shell: false,
                text_color: rgba(255, 255, 255, op),
            },
            "arctic-pro" => MousePalette {
                fill_idle: rgba(242, 244, 248, 0.98 * op),
                stroke_idle: rgba(168, 174, 188, 0.90 * op),
                active_fill: rgba(220, 38, 38, 0.96 * op),
                active_stroke: rgba(255, 210, 210, op),
                accent: rgba(220, 38, 38, op),
                radar_ring: rgba(26, 30, 40, 0.85 * op),
                dot_idle: rgba(24, 28, 38, op),
                wheel_idle: rgba(44, 48, 58, 0.98 * op),
                wheel_well: rgba(22, 24, 30, 0.95 * op),
                stroke_w: 1.5,
                bold_ring: true,
                crosshair: false,
                lr_labels: false,
                transparent_body: false,
                light_shell: true,
                text_color: rgba(24, 28, 38, op),
            },
            "ice-ergo" => MousePalette {
                fill_idle: rgba(16, 26, 40, 0.95 * op),
                stroke_idle: rgba(56, 189, 248, 0.72 * op),
                active_fill: rgba(14, 165, 233, 0.96 * op),
                active_stroke: rgba(224, 246, 255, op),
                accent: rgba(56, 189, 248, op),
                radar_ring: rgba(56, 189, 248, 0.90 * op),
                dot_idle: rgba(224, 246, 255, op),
                wheel_idle: rgba(24, 42, 64, 0.98 * op),
                wheel_well: rgba(8, 14, 24, 0.96 * op),
                stroke_w: 1.6,
                bold_ring: true,
                crosshair: false,
                lr_labels: false,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(224, 246, 255, op),
            },
            "sym-pro" => MousePalette {
                fill_idle: rgba(26, 28, 35, 0.96 * op),
                stroke_idle: rgba(245, 247, 252, 0.28 * op),
                active_fill: rgba(220, 38, 38, 0.96 * op),
                active_stroke: rgba(255, 215, 215, op),
                accent: rgba(239, 68, 68, op),
                radar_ring: rgba(242, 245, 250, 0.86 * op),
                dot_idle: rgba(255, 255, 255, op),
                wheel_idle: rgba(42, 46, 56, 0.98 * op),
                wheel_well: rgba(10, 12, 16, 0.95 * op),
                stroke_w: 1.5,
                bold_ring: false,
                crosshair: true,
                lr_labels: false,
                transparent_body: false,
                light_shell: false,
                text_color: rgba(255, 255, 255, op),
            },
            _ => {
                // ergo-3d
                MousePalette {
                    fill_idle: rgba(38, 42, 50, 0.98 * op),
                    stroke_idle: rgba(255, 255, 255, 0.16 * op),
                    active_fill: rgba(220, 38, 38, 0.96 * op),
                    active_stroke: rgba(255, 210, 210, op),
                    accent: rgba(239, 68, 68, op),
                    radar_ring: rgba(246, 247, 250, 0.95 * op),
                    dot_idle: rgba(248, 249, 252, op),
                    wheel_idle: rgba(38, 42, 52, 0.98 * op),
                    wheel_well: rgba(10, 11, 15, 0.95 * op),
                    stroke_w: 1.4,
                    bold_ring: true,
                    crosshair: false,
                    lr_labels: false,
                    transparent_body: false,
                    light_shell: false,
                    text_color: rgba(255, 255, 255, op),
                }
            }
        };

        match ms {
            "tapered-wire" | "chronix-taper" | "arcade-lr" | "gold-taper" => {
                self.draw_tapered_mouse(ox, oy, s, state, spec, &pal);
            }
            "sym-pro" => {
                self.draw_symmetrical_mouse(ox, oy, s, state, spec, &pal);
            }
            _ => {
                self.draw_ergonomic_mouse(ox, oy, s, state, spec, &pal);
            }
        }
    }

    /// Silhouette 1: Tapered Geometric Gaming Mouse (NohBoard / Chronix / Arcade / Gold)
    unsafe fn draw_tapered_mouse(
        &self,
        ox: f32,
        oy: f32,
        s: f32,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
        pal: &MousePalette,
    ) {
        let lmb = (state.mouse_mask & 1) != 0;
        let rmb = (state.mouse_mask & 2) != 0;
        let mmb = (state.mouse_mask & 4) != 0;
        let m4 = (state.mouse_mask & 8) != 0;
        let m5 = (state.mouse_mask & 16) != 0;
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let sw = pal.stroke_w * s;

        // 1. LMB
        if let Some(geo) = self.build_path(|sink| {
            sink.BeginFigure(p(24.0, 14.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(26.0, 9.0),
                point2: p(32.0, 6.0),
                point3: p(42.0, 6.0),
            });
            sink.AddLine(p(64.0, 6.0));
            sink.AddLine(p(64.0, 32.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(56.0, 32.0),
                point2: p(53.0, 37.0),
                point3: p(53.0, 44.0),
            });
            sink.AddLine(p(53.0, 66.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(53.0, 74.0),
                point2: p(50.0, 78.0),
                point3: p(44.0, 78.0),
            });
            sink.AddLine(p(16.0, 78.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(11.0, 78.0),
                point2: p(10.0, 74.0),
                point3: p(11.5, 67.0),
            });
            sink.AddLine(p(24.0, 14.0));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(b) = self.solid(if lmb { pal.active_fill } else { pal.fill_idle }) {
                self.ctx.FillGeometry(&geo, &b, None);
            }
            if let Some(st) = self.solid(if lmb { pal.active_stroke } else { pal.stroke_idle }) {
                self.ctx
                    .DrawGeometry(&geo, &st, sw, Some(&self.stroke_round));
            }
        }

        // 2. RMB
        if let Some(geo) = self.build_path(|sink| {
            sink.BeginFigure(p(112.0, 14.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(110.0, 9.0),
                point2: p(104.0, 6.0),
                point3: p(94.0, 6.0),
            });
            sink.AddLine(p(72.0, 6.0));
            sink.AddLine(p(72.0, 32.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(80.0, 32.0),
                point2: p(83.0, 37.0),
                point3: p(83.0, 44.0),
            });
            sink.AddLine(p(83.0, 66.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(83.0, 74.0),
                point2: p(86.0, 78.0),
                point3: p(92.0, 78.0),
            });
            sink.AddLine(p(120.0, 78.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(125.0, 78.0),
                point2: p(126.0, 74.0),
                point3: p(124.5, 67.0),
            });
            sink.AddLine(p(112.0, 14.0));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(b) = self.solid(if rmb { pal.active_fill } else { pal.fill_idle }) {
                self.ctx.FillGeometry(&geo, &b, None);
            }
            if let Some(st) = self.solid(if rmb { pal.active_stroke } else { pal.stroke_idle }) {
                self.ctx
                    .DrawGeometry(&geo, &st, sw, Some(&self.stroke_round));
            }
        }

        // 3. Scroll Wheel
        let wheel_active = mmb || state.scroll != 0;
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: ox + 60.0 * s,
                top: oy + 38.0 * s,
                right: ox + 76.0 * s,
                bottom: oy + 76.0 * s,
            },
            radiusX: 7.5 * s,
            radiusY: 7.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active {
            pal.active_fill
        } else {
            pal.wheel_idle
        }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }
        if let Some(st) = self.solid(if wheel_active {
            pal.active_stroke
        } else {
            pal.stroke_idle
        }) {
            self.ctx
                .DrawRoundedRectangle(&wheel_rr, &st, sw, Some(&self.stroke_round));
        }

        // 4. Lower Tapered Palm Body with flush thumb pocket
        let mouse_moving =
            (state.mouse_x * state.mouse_x + state.mouse_y * state.mouse_y).sqrt() > 0.08;
        if let Some(geo) = self.build_path(|sink| {
            sink.BeginFigure(p(16.0, 84.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(p(120.0, 84.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(125.0, 84.0),
                point2: p(125.5, 89.0),
                point3: p(124.0, 96.0),
            });
            sink.AddLine(p(110.0, 180.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(108.5, 187.5),
                point2: p(103.0, 191.0),
                point3: p(95.0, 191.0),
            });
            sink.AddLine(p(41.0, 191.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(33.0, 191.0),
                point2: p(28.0, 187.5),
                point3: p(26.5, 180.0),
            });
            sink.AddLine(p(22.5, 152.0));
            sink.AddLine(p(30.5, 152.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(33.5, 152.0),
                point2: p(34.5, 149.5),
                point3: p(34.0, 146.0),
            });
            sink.AddLine(p(27.0, 100.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(26.0, 95.0),
                point2: p(22.5, 93.0),
                point3: p(18.0, 93.0),
            });
            sink.AddLine(p(13.0, 93.0));
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(11.0, 89.0),
                point2: p(12.5, 84.0),
                point3: p(16.0, 84.0),
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }) {
            if let Some(b) = self.solid(pal.fill_idle) {
                self.ctx.FillGeometry(&geo, &b, None);
            }
            let palm_stroke = if mouse_moving && spec.mouse_style == "chronix-taper" {
                pal.accent
            } else {
                pal.stroke_idle
            };
            if let Some(st) = self.solid(palm_stroke) {
                self.ctx
                    .DrawGeometry(&geo, &st, sw, Some(&self.stroke_round));
            }
        }

        // 5. Flush Angled Side Thumb Buttons M5 & M4
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 99.0 } else { 126.0 };
            let y1 = y0 + 22.0;
            let x_top = if idx == 0 { 11.5 } else { 14.5 };
            let x_bot = x_top + 2.6;
            if let Some(geo) = self.build_path(|sink| {
                sink.BeginFigure(p(x_top, y0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(x_top + 9.5, y0));
                sink.AddLine(p(x_bot + 9.5, y1));
                sink.AddLine(p(x_bot, y1));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(if pressed { pal.active_fill } else { pal.fill_idle }) {
                    self.ctx.FillGeometry(&geo, &b, None);
                }
                if let Some(st) =
                    self.solid(if pressed { pal.active_stroke } else { pal.stroke_idle })
                {
                    self.ctx.DrawGeometry(
                        &geo,
                        &st,
                        (sw * 0.85).max(1.2),
                        Some(&self.stroke_round),
                    );
                }
            }
        }

        if pal.lr_labels {
            if let (Some(fmt), Some(tb)) = (
                self.make_font(
                    "Bahnschrift",
                    14.5 * s,
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_FONT_STRETCH_NORMAL,
                ),
                self.solid(pal.text_color),
            ) {
                self.draw_centered_text(
                    "L",
                    D2D_RECT_F {
                        left: ox + 16.0 * s,
                        top: oy + 24.0 * s,
                        right: ox + 52.0 * s,
                        bottom: oy + 58.0 * s,
                    },
                    &fmt,
                    &tb,
                );
                self.draw_centered_text(
                    "R",
                    D2D_RECT_F {
                        left: ox + 84.0 * s,
                        top: oy + 24.0 * s,
                        right: ox + 120.0 * s,
                        bottom: oy + 58.0 * s,
                    },
                    &fmt,
                    &tb,
                );
            }
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(ox + 70.0 * s, oy + 140.0 * s, 25.0 * s, s, state, pal);
        }
    }

    /// Silhouette 2: Sculpted Ergonomic 3D Gaming Mouse (Ergo 3D / Ghost Ergo / Arctic Pro / Stealth Wire / Ice Ergo)
    unsafe fn draw_ergonomic_mouse(
        &self,
        ox: f32,
        oy: f32,
        s: f32,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
        pal: &MousePalette,
    ) {
        let lmb = (state.mouse_mask & 1) != 0;
        let rmb = (state.mouse_mask & 2) != 0;
        let mmb = (state.mouse_mask & 4) != 0;
        let m4 = (state.mouse_mask & 8) != 0;
        let m5 = (state.mouse_mask & 16) != 0;
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);
        let ms = spec.mouse_style.as_str();

        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(68.0, 6.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(94.0, 6.0),
                point2: p(116.0, 14.0),
                point3: p(122.0, 32.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(126.0, 54.0),
                point2: p(118.0, 86.0),
                point3: p(120.0, 126.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(122.0, 166.0),
                point2: p(104.0, 194.0),
                point3: p(68.0, 194.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(32.0, 194.0),
                point2: p(14.0, 166.0),
                point3: p(16.0, 126.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(18.0, 86.0),
                point2: p(10.0, 54.0),
                point3: p(14.0, 32.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(20.0, 14.0),
                point2: p(42.0, 6.0),
                point3: p(68.0, 6.0),
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Side thumb buttons
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 66.0 } else { 95.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: ox + 10.5 * s,
                    top: oy + y0 * s,
                    right: ox + 17.5 * s,
                    bottom: oy + (y0 + 25.0) * s,
                },
                radiusX: 3.0 * s,
                radiusY: 3.0 * s,
            };
            if pressed || !pal.transparent_body {
                if let Some(b) = self.solid(if pressed {
                    pal.active_fill
                } else if pal.light_shell {
                    rgba(196, 202, 214, 0.96 * op)
                } else {
                    pal.wheel_idle
                }) {
                    self.ctx.FillRoundedRectangle(&rr, &b);
                }
            }
            if let Some(st) =
                self.solid(if pressed { pal.active_stroke } else { pal.stroke_idle })
            {
                self.ctx.DrawRoundedRectangle(&rr, &st, 1.2 * s, None);
            }
        }

        // Body fill
        if !pal.transparent_body {
            if let Some(ref geo) = body_geo {
                if ms == "ghost-ergo" {
                    if let Some(b) = self.solid(pal.fill_idle) {
                        self.ctx.FillGeometry(geo, &b, None);
                    }
                } else if pal.light_shell {
                    if let Some(g) = self.linear_grad(
                        p(12.0, 90.0),
                        p(124.0, 110.0),
                        &[
                            (0.0, rgba(212, 217, 226, 0.98 * op)),
                            (0.30, rgba(252, 253, 255, 0.98 * op)),
                            (0.65, rgba(236, 240, 246, 0.98 * op)),
                            (1.0, rgba(196, 202, 214, 0.98 * op)),
                        ],
                    ) {
                        self.ctx.FillGeometry(geo, &g, None);
                    }
                } else if ms == "ice-ergo" {
                    if let Some(g) = self.linear_grad(
                        p(12.0, 90.0),
                        p(124.0, 110.0),
                        &[
                            (0.0, rgba(10, 18, 30, 0.98 * op)),
                            (0.32, rgba(28, 48, 72, 0.98 * op)),
                            (0.68, rgba(18, 32, 50, 0.98 * op)),
                            (1.0, rgba(8, 14, 24, 0.98 * op)),
                        ],
                    ) {
                        self.ctx.FillGeometry(geo, &g, None);
                    }
                } else if let Some(g) = self.linear_grad(
                    p(12.0, 90.0),
                    p(124.0, 110.0),
                    &[
                        (0.0, rgba(22, 24, 30, 0.98 * op)),
                        (0.28, rgba(58, 63, 74, 0.98 * op)),
                        (0.55, rgba(44, 48, 57, 0.98 * op)),
                        (0.82, rgba(28, 31, 38, 0.98 * op)),
                        (1.0, rgba(16, 18, 23, 0.98 * op)),
                    ],
                ) {
                    self.ctx.FillGeometry(geo, &g, None);
                }
            }
        }

        // LMB / RMB active overlays
        if lmb {
            if let Some(lgeo) = self.build_path(|sink| {
                sink.BeginFigure(p(64.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(64.0, 74.0));
                sink.AddLine(p(16.0, 74.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(13.0, 56.0),
                    point2: p(13.0, 42.0),
                    point3: p(15.5, 32.0),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(21.0, 15.0),
                    point2: p(42.0, 8.0),
                    point3: p(64.0, 8.0),
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(pal.active_fill) {
                    self.ctx.FillGeometry(&lgeo, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rgeo) = self.build_path(|sink| {
                sink.BeginFigure(p(72.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(94.0, 8.0),
                    point2: p(115.0, 15.0),
                    point3: p(120.5, 32.0),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(123.0, 42.0),
                    point2: p(123.0, 56.0),
                    point3: p(120.0, 74.0),
                });
                sink.AddLine(p(72.0, 74.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(pal.active_fill) {
                    self.ctx.FillGeometry(&rgeo, &b, None);
                }
            }
        }

        // Center split seam & optional waist divider
        let seam_col = if pal.transparent_body || ms == "ghost-ergo" {
            pal.stroke_idle
        } else if pal.light_shell {
            rgba(155, 162, 178, 0.9 * op)
        } else {
            rgba(8, 10, 14, 0.90 * op)
        };
        if let Some(seam) = self.solid(seam_col) {
            self.ctx.DrawLine(p(68.0, 7.0), p(68.0, 74.0), &seam, 1.8 * s, None);
            if pal.transparent_body || ms == "ghost-ergo" || pal.light_shell {
                self.ctx.DrawLine(p(16.0, 74.0), p(120.0, 74.0), &seam, 1.2 * s, None);
            }
        }

        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(pal.stroke_idle) {
                self.ctx.DrawGeometry(
                    geo,
                    &rim,
                    pal.stroke_w * s,
                    Some(&self.stroke_round),
                );
            }
        }

        // Scroll Wheel
        let wheel_active = mmb || state.scroll != 0;
        let well_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: ox + 59.0 * s,
                top: oy + 21.0 * s,
                right: ox + 77.0 * s,
                bottom: oy + 58.0 * s,
            },
            radiusX: 7.5 * s,
            radiusY: 7.5 * s,
        };
        if !pal.transparent_body {
            if let Some(b) = self.solid(pal.wheel_well) {
                self.ctx.FillRoundedRectangle(&well_rr, &b);
            }
        }
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: ox + 61.5 * s,
                top: oy + 23.5 * s,
                right: ox + 74.5 * s,
                bottom: oy + 55.5 * s,
            },
            radiusX: 5.5 * s,
            radiusY: 5.5 * s,
        };
        if wheel_active || !pal.transparent_body {
            if let Some(b) = self.solid(if wheel_active {
                pal.active_fill
            } else {
                pal.wheel_idle
            }) {
                self.ctx.FillRoundedRectangle(&wheel_rr, &b);
            }
        }
        if let Some(glow) = self.solid(if wheel_active {
            pal.active_stroke
        } else if pal.transparent_body {
            pal.stroke_idle
        } else {
            pal.accent
        }) {
            self.ctx.DrawRoundedRectangle(&wheel_rr, &glow, 1.2 * s, None);
        }
        if !pal.transparent_body {
            if let Some(rib) = self.solid(rgba(12, 13, 18, 0.65 * op)) {
                for r in 0..5 {
                    let ry = oy + (28.5 + r as f32 * 5.2) * s;
                    self.ctx.DrawLine(
                        pt(ox + 63.0 * s, ry),
                        pt(ox + 73.0 * s, ry),
                        &rib,
                        1.1 * s,
                        None,
                    );
                }
            }
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(ox + 68.0 * s, oy + 142.0 * s, 30.0 * s, s, state, pal);
        }
    }

    /// Silhouette 3: Symmetrical Ambidextrous G Pro / Superlight Oval Silhouette (`sym-pro`)
    unsafe fn draw_symmetrical_mouse(
        &self,
        ox: f32,
        oy: f32,
        s: f32,
        state: &InputOverlayState,
        spec: &OverlayRenderSpec,
        pal: &MousePalette,
    ) {
        let lmb = (state.mouse_mask & 1) != 0;
        let rmb = (state.mouse_mask & 2) != 0;
        let mmb = (state.mouse_mask & 4) != 0;
        let m4 = (state.mouse_mask & 8) != 0;
        let m5 = (state.mouse_mask & 16) != 0;
        let op = spec.opacity.clamp(0.35, 1.0);
        let p = |x: f32, y: f32| pt(ox + x * s, oy + y * s);

        let body_geo = self.build_path(|sink| {
            sink.BeginFigure(p(68.0, 8.0), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(100.0, 8.0),
                point2: p(118.0, 32.0),
                point3: p(118.0, 96.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(118.0, 158.0),
                point2: p(100.0, 192.0),
                point3: p(68.0, 192.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(36.0, 192.0),
                point2: p(18.0, 158.0),
                point3: p(18.0, 96.0),
            });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: p(18.0, 32.0),
                point2: p(36.0, 8.0),
                point3: p(68.0, 8.0),
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        });

        // Side buttons on left flank
        for (idx, pressed) in [(0usize, m5), (1usize, m4)] {
            let y0 = if idx == 0 { 68.0 } else { 96.0 };
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: ox + 13.0 * s,
                    top: oy + y0 * s,
                    right: ox + 20.0 * s,
                    bottom: oy + (y0 + 23.0) * s,
                },
                radiusX: 3.0 * s,
                radiusY: 3.0 * s,
            };
            if let Some(b) = self.solid(if pressed { pal.active_fill } else { pal.wheel_idle }) {
                self.ctx.FillRoundedRectangle(&rr, &b);
            }
            if let Some(st) =
                self.solid(if pressed { pal.active_stroke } else { pal.stroke_idle })
            {
                self.ctx.DrawRoundedRectangle(&rr, &st, 1.2 * s, None);
            }
        }

        if let Some(ref geo) = body_geo {
            if let Some(g) = self.linear_grad(
                p(68.0, 8.0),
                p(68.0, 192.0),
                &[
                    (0.0, rgba(46, 50, 60, 0.98 * op)),
                    (0.45, rgba(28, 31, 38, 0.98 * op)),
                    (1.0, rgba(16, 18, 24, 0.98 * op)),
                ],
            ) {
                self.ctx.FillGeometry(geo, &g, None);
            }
        }

        // LMB / RMB active pills
        if lmb {
            if let Some(lgeo) = self.build_path(|sink| {
                sink.BeginFigure(p(65.0, 10.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(p(65.0, 74.0));
                sink.AddLine(p(20.0, 74.0));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(21.0, 32.0),
                    point2: p(37.0, 10.0),
                    point3: p(65.0, 10.0),
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(pal.active_fill) {
                    self.ctx.FillGeometry(&lgeo, &b, None);
                }
            }
        }
        if rmb {
            if let Some(rgeo) = self.build_path(|sink| {
                sink.BeginFigure(p(71.0, 10.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(99.0, 10.0),
                    point2: p(115.0, 32.0),
                    point3: p(116.0, 74.0),
                });
                sink.AddLine(p(71.0, 74.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }) {
                if let Some(b) = self.solid(pal.active_fill) {
                    self.ctx.FillGeometry(&rgeo, &b, None);
                }
            }
        }

        // Sleek T-line seam + subtle center DPI dot
        if let Some(seam) = self.solid(rgba(255, 255, 255, 0.24 * op)) {
            self.ctx.DrawLine(p(68.0, 9.0), p(68.0, 74.0), &seam, 1.5 * s, None);
            self.ctx.DrawLine(p(20.0, 74.0), p(116.0, 74.0), &seam, 1.3 * s, None);
        }
        if let Some(dpi) = self.solid(pal.accent) {
            self.ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: p(68.0, 84.0),
                    radiusX: 2.5 * s,
                    radiusY: 2.5 * s,
                },
                &dpi,
            );
        }

        if let Some(ref geo) = body_geo {
            if let Some(rim) = self.solid(pal.stroke_idle) {
                self.ctx
                    .DrawGeometry(geo, &rim, 1.6 * s, Some(&self.stroke_round));
            }
        }

        // Minimalist pill scroll wheel
        let wheel_active = mmb || state.scroll != 0;
        let wheel_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: ox + 62.5 * s,
                top: oy + 24.0 * s,
                right: ox + 73.5 * s,
                bottom: oy + 56.0 * s,
            },
            radiusX: 5.5 * s,
            radiusY: 5.5 * s,
        };
        if let Some(b) = self.solid(if wheel_active {
            pal.active_fill
        } else {
            pal.wheel_idle
        }) {
            self.ctx.FillRoundedRectangle(&wheel_rr, &b);
        }
        if let Some(st) = self.solid(if wheel_active {
            pal.active_stroke
        } else {
            rgba(255, 255, 255, 0.35 * op)
        }) {
            self.ctx.DrawRoundedRectangle(&wheel_rr, &st, 1.2 * s, None);
        }

        if spec.show_mouse_radar {
            self.draw_mouse_radar(ox + 68.0 * s, oy + 140.0 * s, 27.0 * s, s, state, pal);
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
        pal: &MousePalette,
    ) {
        let mouse_moving =
            (state.mouse_x * state.mouse_x + state.mouse_y * state.mouse_y).sqrt() > 0.08;

        let ring_w = (if pal.bold_ring { 3.4 } else { 1.9 }) * s;
        if let Some(st) = self.solid(pal.radar_ring) {
            self.ctx.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: pt(rcx, rcy),
                    radiusX: rr,
                    radiusY: rr,
                },
                &st,
                ring_w,
                None,
            );
        }

        if pal.crosshair {
            let mut ax_col = pal.radar_ring;
            ax_col.a *= 0.35;
            if let Some(ax) = self.solid(ax_col) {
                self.ctx.DrawLine(
                    pt(rcx - rr + 4.0 * s, rcy),
                    pt(rcx + rr - 4.0 * s, rcy),
                    &ax,
                    1.0 * s,
                    None,
                );
                self.ctx.DrawLine(
                    pt(rcx, rcy - rr + 4.0 * s),
                    pt(rcx, rcy + rr - 4.0 * s),
                    &ax,
                    1.0 * s,
                    None,
                );
            }
        }

        let travel = rr - (if pal.bold_ring { 8.0 } else { 6.0 }) * s;
        let dot_x = rcx + state.mouse_x * travel;
        let dot_y = rcy + state.mouse_y * travel;

        if mouse_moving {
            if let Some(line) = self.solid(pal.accent) {
                self.ctx.DrawLine(
                    pt(rcx, rcy),
                    pt(dot_x, dot_y),
                    &line,
                    2.4 * s,
                    Some(&self.stroke_round),
                );
            }
        }

        let dot_r = (if pal.bold_ring {
            6.2
        } else if mouse_moving {
            5.4
        } else {
            4.5
        }) * s;
        let dot_col = if mouse_moving { pal.accent } else { pal.dot_idle };
        if let Some(db) = self.solid(dot_col) {
            self.ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(dot_x, dot_y),
                    radiusX: dot_r,
                    radiusY: dot_r,
                },
                &db,
            );
        }
        if mouse_moving {
            if let Some(db_rim) = self.solid(pal.active_stroke) {
                self.ctx.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(dot_x, dot_y),
                        radiusX: dot_r,
                        radiusY: dot_r,
                    },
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
            "arctic-white",
            "carbon-mech",
            "stealth-outline",
            "obsidian-gold",
            "cyber-ice",
        ];
        let mouse_styles = [
            "tapered-wire",
            "ergo-3d",
            "chronix-taper",
            "ghost-ergo",
            "arcade-lr",
            "arctic-pro",
            "sym-pro",
            "stealth-wire",
            "gold-taper",
            "ice-ergo",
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
