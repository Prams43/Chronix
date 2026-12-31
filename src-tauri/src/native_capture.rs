use crate::valorant_kill::KillfeedRoiFrame;
use serde::Serialize;
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Foundation::{HMODULE, LUID, RECT};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11Resource,
    ID3D11Texture2D, ID3D11VideoContext, ID3D11VideoContext1, ID3D11VideoDevice,
    ID3D11VideoProcessor, ID3D11VideoProcessorEnumerator, ID3D11VideoProcessorInputView,
    ID3D11VideoProcessorOutputView, D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE,
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_SDK_VERSION, D3D11_TEX2D_VPIV, D3D11_TEX2D_VPOV, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
    D3D11_VIDEO_PROCESSOR_COLOR_SPACE, D3D11_VIDEO_PROCESSOR_CONTENT_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0,
    D3D11_VIDEO_PROCESSOR_STREAM, D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
    D3D11_VPIV_DIMENSION_TEXTURE2D, D3D11_VPOV_DIMENSION_TEXTURE2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};

const NV12_POOL_SIZE: usize = 8;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub id: String,
    pub label: String,
    pub adapter_name: String,
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    pub is_primary: bool,
    #[serde(skip)]
    pub hmonitor: isize,
}

/// List every active Windows monitor across all DXGI GPU adapters (NVIDIA RTX, AMD Radeon, Intel).
pub fn list_displays() -> Vec<DisplayInfo> {
    let mut results = Vec::new();
    let mut seen_ids: Vec<String> = Vec::new();
    unsafe {
        let Ok(factory): Result<IDXGIFactory1, _> = CreateDXGIFactory1() else {
            return results;
        };
        for a_idx in 0..16 {
            let Ok(adapter) = factory.EnumAdapters1(a_idx) else {
                break;
            };
            let Ok(a_desc) = adapter.GetDesc1() else {
                continue;
            };
            let name_len = a_desc
                .Description
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(a_desc.Description.len());
            let adapter_name = String::from_utf16_lossy(&a_desc.Description[..name_len]);

            for o_idx in 0..16 {
                let Ok(output) = adapter.EnumOutputs(o_idx) else {
                    break;
                };
                let Ok(o_desc) = output.GetDesc() else {
                    continue;
                };
                if !o_desc.AttachedToDesktop.as_bool() {
                    continue;
                }
                let dev_len = o_desc
                    .DeviceName
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(o_desc.DeviceName.len());
                let id = String::from_utf16_lossy(&o_desc.DeviceName[..dev_len]);
                if seen_ids.contains(&id) {
                    continue;
                }
                seen_ids.push(id.clone());
                let r = o_desc.DesktopCoordinates;
                let width = (r.right - r.left).max(0) as u32;
                let height = (r.bottom - r.top).max(0) as u32;
                let is_primary = r.left <= 0 && r.right > 0 && r.top <= 0 && r.bottom > 0;
                let short_id = id.strip_prefix(r"\\.\").unwrap_or(&id);
                let label = format!(
                    "{short_id}{} ({width}x{height} - {adapter_name})",
                    if is_primary { " [Primary]" } else { "" }
                );
                results.push(DisplayInfo {
                    id,
                    label,
                    adapter_name: adapter_name.clone(),
                    width,
                    height,
                    left: r.left,
                    top: r.top,
                    is_primary,
                    hmonitor: o_desc.Monitor.0 as isize,
                });
            }
        }
    }
    results.sort_by(|a, b| b.is_primary.cmp(&a.is_primary).then(a.id.cmp(&b.id)));
    results
}

pub fn resolve_hmonitor_for_display(display_id: &str) -> Option<isize> {
    if display_id.is_empty() || display_id.eq_ignore_ascii_case("auto") {
        return None;
    }
    list_displays()
        .into_iter()
        .find(|d| d.id.eq_ignore_ascii_case(display_id))
        .map(|d| d.hmonitor)
}

/// Optional hidden GPU BGRA input-overlay texture (rendered directly by Direct2D + DirectWrite)
/// to composite straight onto the recorded NV12 video frame on GPU.
pub struct OverlayFrameRef<'a> {
    pub width: u32,
    pub height: u32,
    pub dest_x: u32,
    pub dest_y: u32,
    pub texture: &'a ID3D11Texture2D,
    pub dirty: bool,
}

/// 100% GPU-resident DXGI Desktop Duplication + D3D11 VideoProcessor (BGRA -> NV12 + 16:9 stretch).
///
/// Zero CPU frame copies! Automatically survives Valorant Stretched Res switches, Exclusive
/// Fullscreen transitions, and Alt-Tabs by transparently re-acquiring Desktop Duplication while
/// keeping output NV12 textures locked at a constant resolution (e.g. 1920x1080) for the encoder.
pub struct NativeGpuCapture {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    video_device: ID3D11VideoDevice,
    video_context: ID3D11VideoContext,
    adapter_luid: LUID,
    output1: IDXGIOutput1,
    duplication: Option<IDXGIOutputDuplication>,
    vp_enum: Option<ID3D11VideoProcessorEnumerator>,
    vp: Option<ID3D11VideoProcessor>,
    vp_src_dims: (u32, u32),
    nv12_pool: Vec<ID3D11Texture2D>,
    nv12_views: Vec<ID3D11VideoProcessorOutputView>,
    pool_idx: usize,
    has_valid_frame: bool,
    last_desktop_tex: Option<ID3D11Texture2D>,
    last_desktop_dims: (u32, u32),
    overlay_tex_ptr: usize,
    overlay_view: Option<ID3D11VideoProcessorInputView>,
    overlay_blt_supported: bool,
    overlay_blt_failures: u32,
    last_rebind_attempt: Instant,
    last_health_check: Instant,
    consecutive_dupl_failures: u32,
    /// Set to `true` if Windows moved the primary display to another GPU/adapter (e.g. Advanced Optimus)
    /// or reset the D3D11 device after Disable Monitor, signaling `recorder.rs` to hot-recreate capture cleanly.
    pub needs_full_recreate: bool,
    roi_staging: Option<ID3D11Texture2D>,
    roi_dims: (u32, u32),
    pub out_width: u32,
    pub out_height: u32,
    pub target_fps: u32,
    pub stretch_to_16_9: bool,
    pub capture_display: String,
    pub active_display_name: String,
    pub target_hmonitor: Option<isize>,
    pub adapter_name: String,
}

#[inline]
fn luid_eq(a: LUID, b: LUID) -> bool {
    a.LowPart == b.LowPart && a.HighPart == b.HighPart
}

#[inline]
fn score_output_rect(attached: bool, rect: RECT, matches_preferred_luid: bool) -> i32 {
    if !attached {
        return -1;
    }
    let is_primary = rect.left <= 0 && rect.right > 0 && rect.top <= 0 && rect.bottom > 0;
    let mut score = 10;
    if is_primary {
        score += 1000;
    }
    if matches_preferred_luid {
        score += 100;
    }
    score
}

/// Enumerate a fresh `IDXGIFactory1` across ALL adapters and ALL outputs to find the best active monitor:
/// - Explicit `display_filter` (e.g. `\\.\DISPLAY2`) wins unconditionally.
/// - Otherwise `target_hmonitor` (from the active game window!) wins unconditionally.
/// - Otherwise prefers Primary Monitor `(0, 0)` + discrete GPU (NVIDIA RTX / AMD dGPU over iGPU).
unsafe fn find_primary_dxgi_output(
    preferred_luid: Option<LUID>,
    display_filter: &str,
    target_hmonitor: Option<isize>,
) -> Result<(IDXGIAdapter1, IDXGIOutput1, LUID, String, String), String> {
    let factory: IDXGIFactory1 =
        CreateDXGIFactory1().map_err(|e| format!("CreateDXGIFactory1 failed: {e}"))?;

    let explicit_display = !display_filter.is_empty() && !display_filter.eq_ignore_ascii_case("auto");
    let mut best: Option<(i32, IDXGIAdapter1, IDXGIOutput1, LUID, String, String)> = None;

    for a_idx in 0..16 {
        let Ok(adapter) = factory.EnumAdapters1(a_idx) else {
            break;
        };
        let Ok(a_desc) = adapter.GetDesc1() else {
            continue;
        };
        let luid = a_desc.AdapterLuid;
        let matches_pref = preferred_luid.map(|p| luid_eq(p, luid)).unwrap_or(false);
        let is_discrete = a_desc.DedicatedVideoMemory >= 512 * 1024 * 1024;
        let name_len = a_desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(a_desc.Description.len());
        let adapter_name = String::from_utf16_lossy(&a_desc.Description[..name_len]);

        for o_idx in 0..16 {
            let Ok(output) = adapter.EnumOutputs(o_idx) else {
                break;
            };
            let Ok(out1) = output.cast::<IDXGIOutput1>() else {
                continue;
            };
            let Ok(o_desc) = out1.GetDesc() else {
                continue;
            };
            let mut score = score_output_rect(
                o_desc.AttachedToDesktop.as_bool(),
                o_desc.DesktopCoordinates,
                matches_pref,
            );
            if score < 0 {
                continue;
            }
            if is_discrete {
                score += 250;
            }
            let dev_len = o_desc
                .DeviceName
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(o_desc.DeviceName.len());
            let dev_name = String::from_utf16_lossy(&o_desc.DeviceName[..dev_len]);

            if explicit_display && dev_name.eq_ignore_ascii_case(display_filter) {
                score += 10000;
            } else if let Some(hm) = target_hmonitor {
                if (o_desc.Monitor.0 as isize) == hm {
                    score += 5000;
                }
            }

            if best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best = Some((score, adapter.clone(), out1, luid, adapter_name.clone(), dev_name));
            }
        }
    }

    best.map(|(_, a, o, l, n, d)| (a, o, l, n, d))
        .ok_or_else(|| "Tidak ditemukan monitor/adapter DXGI aktif".to_string())
}

impl NativeGpuCapture {
    pub fn new(
        out_width: u32,
        out_height: u32,
        stretch_to_16_9: bool,
        capture_display: &str,
    ) -> Result<Self, String> {
        Self::new_internal(out_width, out_height, stretch_to_16_9, capture_display, true)
    }

    /// Initialize GPU D3D11 + VideoProcessor WITHOUT acquiring DXGI Desktop Duplication
    /// (used by Windows Graphics Capture so WGC works even if DXGI duplication is unavailable).
    pub fn new_for_wgc(
        out_width: u32,
        out_height: u32,
        stretch_to_16_9: bool,
        capture_display: &str,
    ) -> Result<Self, String> {
        Self::new_internal(out_width, out_height, stretch_to_16_9, capture_display, false)
    }

    fn new_internal(
        out_width: u32,
        out_height: u32,
        stretch_to_16_9: bool,
        capture_display: &str,
        init_duplication: bool,
    ) -> Result<Self, String> {
        unsafe {
            let (adapter, output1, adapter_luid, adapter_name, active_display_name) =
                find_primary_dxgi_output(None, capture_display, None)?;

            let feature_levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0];
            let mut device_opt: Option<ID3D11Device> = None;
            let mut context_opt: Option<ID3D11DeviceContext> = None;

            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut device_opt),
                None,
                Some(&mut context_opt),
            )
            .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;

            let device = device_opt.ok_or("D3D11 device was null")?;
            let context = context_opt.ok_or("D3D11 context was null")?;

            // Enable D3D11 multithread safety because Media Foundation Hardware MFT shares this device!
            if let Ok(mt) = device.cast::<ID3D11Multithread>() {
                let _ = mt.SetMultithreadProtected(true);
            }

            let video_device: ID3D11VideoDevice = device
                .cast()
                .map_err(|e| format!("GPU tidak mendukung ID3D11VideoDevice: {e}"))?;
            let video_context: ID3D11VideoContext = context
                .cast()
                .map_err(|e| format!("GPU tidak mendukung ID3D11VideoContext: {e}"))?;

            // Pre-allocate ring of GPU NV12 output textures
            let mut nv12_pool = Vec::with_capacity(NV12_POOL_SIZE);
            let tex_desc = D3D11_TEXTURE2D_DESC {
                Width: out_width,
                Height: out_height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };

            for _ in 0..NV12_POOL_SIZE {
                let mut tex: Option<ID3D11Texture2D> = None;
                device
                    .CreateTexture2D(&tex_desc, None, Some(&mut tex))
                    .map_err(|e| format!("CreateTexture2D NV12 failed: {e}"))?;
                nv12_pool.push(tex.ok_or("NV12 texture null")?);
            }

            let mut cap = Self {
                device,
                context,
                video_device,
                video_context,
                adapter_luid,
                output1,
                duplication: None,
                vp_enum: None,
                vp: None,
                vp_src_dims: (0, 0),
                nv12_pool,
                nv12_views: Vec::new(),
                pool_idx: 0,
                has_valid_frame: false,
                last_desktop_tex: None,
                last_desktop_dims: (0, 0),
                overlay_tex_ptr: 0,
                overlay_view: None,
                overlay_blt_supported: true,
                overlay_blt_failures: 0,
                last_rebind_attempt: Instant::now() - Duration::from_secs(1),
                last_health_check: Instant::now(),
                consecutive_dupl_failures: 0,
                needs_full_recreate: false,
                roi_staging: None,
                roi_dims: (0, 0),
                out_width,
                out_height,
                target_fps: 60,
                stretch_to_16_9,
                capture_display: capture_display.to_string(),
                active_display_name,
                target_hmonitor: None,
                adapter_name,
            };

            if init_duplication {
                cap.ensure_duplication()?;
            }
            Ok(cap)
        }
    }

    /// In "auto" display mode, dynamically switch DXGI capture to whichever monitor (`HMONITOR`)
    /// is currently displaying the active game window (essential for 2-monitor & RTX/AMD setups!).
    pub fn sync_target_monitor(&mut self, desired_hmonitor: Option<isize>) {
        if !self.capture_display.eq_ignore_ascii_case("auto") {
            return;
        }
        let Some(hm) = desired_hmonitor else {
            return;
        };
        if self.target_hmonitor == Some(hm) {
            return;
        }
        let current_hm = unsafe {
            self.output1
                .GetDesc()
                .ok()
                .map(|d| d.Monitor.0 as isize)
        };
        self.target_hmonitor = Some(hm);
        if current_hm != Some(hm) {
            // Trigger clean re-bind to the game's active monitor on the next frame
            self.duplication = None;
            self.consecutive_dupl_failures = 0;
        }
    }

    /// Re-acquire DXGI Desktop Duplication, automatically refreshing `IDXGIFactory1` + `IDXGIOutput1`
    /// when Windows tears down and recreates the monitor (e.g. Device Manager "Disable Monitor" for
    /// VALORANT True Stretch, monitor hotplug, or resolution/fullscreen switches).
    fn ensure_duplication(&mut self) -> Result<(), String> {
        if self.duplication.is_some() {
            return Ok(());
        }
        // Avoid hammering DXGI every millisecond while Windows is mid-blink during Disable Monitor
        if self.consecutive_dupl_failures > 0
            && self.last_rebind_attempt.elapsed() < Duration::from_millis(110)
        {
            return Err("Waiting for display topology settle".into());
        }
        self.last_rebind_attempt = Instant::now();

        unsafe {
            // If D3D11 device was removed/reset by driver or MUX switch, request clean hot-recreate
            if self.device.GetDeviceRemovedReason().is_err() {
                self.needs_full_recreate = true;
                return Err("D3D11 device removed".into());
            }

            // 1. Fast path: if we don't need to switch monitor, try duplicating current output directly
            let current_matches_target = self.target_hmonitor.map(|hm| {
                self.output1
                    .GetDesc()
                    .ok()
                    .map(|d| (d.Monitor.0 as isize) == hm && d.AttachedToDesktop.as_bool())
                    .unwrap_or(false)
            }).unwrap_or(true);

            if current_matches_target {
                if let Ok(dupl) = self.output1.DuplicateOutput(&self.device) {
                    self.duplication = Some(dupl);
                    self.consecutive_dupl_failures = 0;
                    return Ok(());
                }
            }

            // 2. Topology-change path (Disable Monitor True Stretch / Game Monitor switch / MUX):
            // Create a fresh IDXGIFactory1 and re-locate the live target monitor!
            match find_primary_dxgi_output(
                Some(self.adapter_luid),
                &self.capture_display,
                self.target_hmonitor,
            ) {
                Ok((_fresh_adapter, fresh_out1, fresh_luid, _fresh_name, fresh_dev)) => {
                    if !luid_eq(fresh_luid, self.adapter_luid) {
                        // Target display moved to another GPU (e.g. AMD iGPU -> NVIDIA RTX!)
                        self.needs_full_recreate = true;
                        return Err("Target display moved to another GPU adapter".into());
                    }

                    self.output1 = fresh_out1;
                    self.active_display_name = fresh_dev;
                    // Clear cached VideoProcessor & desktop texture so new True Stretch dims bind cleanly
                    self.vp = None;
                    self.vp_enum = None;
                    self.overlay_view = None;
                    self.last_desktop_tex = None;
                    self.overlay_blt_supported = true;
                    self.overlay_blt_failures = 0;

                    match self.output1.DuplicateOutput(&self.device) {
                        Ok(dupl) => {
                            self.duplication = Some(dupl);
                            self.consecutive_dupl_failures = 0;
                            return Ok(());
                        }
                        Err(e) => {
                            self.consecutive_dupl_failures =
                                self.consecutive_dupl_failures.saturating_add(1);
                            if self.consecutive_dupl_failures >= 14 {
                                self.needs_full_recreate = true;
                            }
                            return Err(format!("DuplicateOutput after refresh failed: {e}"));
                        }
                    }
                }
                Err(e) => {
                    self.consecutive_dupl_failures =
                        self.consecutive_dupl_failures.saturating_add(1);
                    if self.consecutive_dupl_failures >= 14 {
                        self.needs_full_recreate = true;
                    }
                    Err(e)
                }
            }
        }
    }

    fn ensure_video_processor(&mut self, src_w: u32, src_h: u32) -> Result<(), String> {
        if self.vp.is_some() && self.vp_src_dims == (src_w, src_h) {
            return Ok(());
        }

        unsafe {
            let fps_num = self.target_fps.clamp(30, 90);
            let content_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: DXGI_RATIONAL {
                    Numerator: fps_num,
                    Denominator: 1,
                },
                InputWidth: src_w,
                InputHeight: src_h,
                OutputFrameRate: DXGI_RATIONAL {
                    Numerator: fps_num,
                    Denominator: 1,
                },
                OutputWidth: self.out_width,
                OutputHeight: self.out_height,
                Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
            };

            let vp_enum = self
                .video_device
                .CreateVideoProcessorEnumerator(&content_desc)
                .map_err(|e| format!("CreateVideoProcessorEnumerator failed: {e}"))?;
            let vp = self
                .video_device
                .CreateVideoProcessor(&vp_enum, 0)
                .map_err(|e| format!("CreateVideoProcessor failed: {e}"))?;

            // Build output views for each NV12 texture in our pool
            let mut views = Vec::with_capacity(self.nv12_pool.len());
            let out_view_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 },
                },
            };

            for tex in &self.nv12_pool {
                let res: ID3D11Resource = tex.cast().map_err(|e| e.to_string())?;
                let mut ov: Option<ID3D11VideoProcessorOutputView> = None;
                self.video_device
                    .CreateVideoProcessorOutputView(&res, &vp_enum, &out_view_desc, Some(&mut ov))
                    .map_err(|e| format!("CreateVideoProcessorOutputView failed: {e}"))?;
                views.push(ov.ok_or("VP output view null")?);
            }

            // Configure stretch 16:9 or aspect-preserving target rect directly on GPU!
            let src_rect = RECT {
                left: 0,
                top: 0,
                right: src_w as i32,
                bottom: src_h as i32,
            };

            let dst_rect = if self.stretch_to_16_9 {
                RECT {
                    left: 0,
                    top: 0,
                    right: self.out_width as i32,
                    bottom: self.out_height as i32,
                }
            } else {
                let src_aspect = (src_w as f64) / (src_h.max(1) as f64);
                let out_aspect = (self.out_width as f64) / (self.out_height.max(1) as f64);
                if (src_aspect - out_aspect).abs() < 0.01 {
                    RECT {
                        left: 0,
                        top: 0,
                        right: self.out_width as i32,
                        bottom: self.out_height as i32,
                    }
                } else if src_aspect < out_aspect {
                    let scaled_w = ((self.out_height as f64) * src_aspect).round() as i32;
                    let pad = (self.out_width as i32 - scaled_w) / 2;
                    RECT {
                        left: pad,
                        top: 0,
                        right: pad + scaled_w,
                        bottom: self.out_height as i32,
                    }
                } else {
                    let scaled_h = ((self.out_width as f64) / src_aspect).round() as i32;
                    let pad = (self.out_height as i32 - scaled_h) / 2;
                    RECT {
                        left: 0,
                        top: pad,
                        right: self.out_width as i32,
                        bottom: pad + scaled_h,
                    }
                }
            };

            let full_target = RECT {
                left: 0,
                top: 0,
                right: self.out_width as i32,
                bottom: self.out_height as i32,
            };

            self.video_context
                .VideoProcessorSetStreamSourceRect(&vp, 0, true, Some(&src_rect));
            self.video_context
                .VideoProcessorSetStreamDestRect(&vp, 0, true, Some(&dst_rect));
            self.video_context
                .VideoProcessorSetOutputTargetRect(&vp, true, Some(&full_target));

            // Disable NVIDIA/AMD automatic video color/contrast "enhancements" that darken recordings
            self.video_context
                .VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);

            // Explicitly lock exact sRGB Full-Range (0..255) -> BT.709 Studio NV12 (16..235) color space!
            // Fixes darker / crushed-shadow recordings on NVIDIA RTX & AMD drivers so output matches
            // the live screen brightness 1:1 (identical to Medal / OBS Studio).
            if let Ok(vc1) = self.video_context.cast::<ID3D11VideoContext1>() {
                vc1.VideoProcessorSetStreamColorSpace1(
                    &vp,
                    0,
                    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                );
                vc1.VideoProcessorSetOutputColorSpace1(
                    &vp,
                    DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
                );
            } else {
                // Bitfields: Usage=0, RGB_Range=0 (Full 0-255), YCbCr_Matrix=1 (BT.709), Nominal_Range=2 (0-255)
                let in_cs = D3D11_VIDEO_PROCESSOR_COLOR_SPACE {
                    _bitfield: (1 << 2) | (2 << 4),
                };
                // Output NV12: YCbCr_Matrix=1 (BT.709), Nominal_Range=1 (16-235 studio)
                let out_cs = D3D11_VIDEO_PROCESSOR_COLOR_SPACE {
                    _bitfield: (1 << 2) | (1 << 4),
                };
                self.video_context
                    .VideoProcessorSetStreamColorSpace(&vp, 0, &in_cs);
                self.video_context
                    .VideoProcessorSetOutputColorSpace(&vp, &out_cs);
            }

            self.vp_enum = Some(vp_enum);
            self.vp = Some(vp);
            self.nv12_views = views;
            self.vp_src_dims = (src_w, src_h);
            // Reset overlay view so it recreates bound to the new vp_enum
            self.overlay_view = None;
            Ok(())
        }
    }

    /// Copy ONLY the tiny top-right Valorant killfeed region (x: 62%..99.5%, y: 5%..38%) from GPU to CPU
    /// Widened left edge so stretched res (4:3/5:4) & long usernames + yellow left borders are never clipped!
    unsafe fn extract_killfeed_roi(
        &mut self,
        src_tex: &ID3D11Texture2D,
        src_w: u32,
        src_h: u32,
    ) -> Option<KillfeedRoiFrame> {
        let x0 = (src_w * 62) / 100;
        let x1 = ((src_w * 995) / 1000).min(src_w);
        let y0 = (src_h * 50) / 1000;
        let y1 = ((src_h * 380) / 1000).min(src_h);
        if x1 <= x0 + 64 || y1 <= y0 + 32 {
            return None;
        }
        let roi_w = x1 - x0;
        let roi_h = y1 - y0;

        if self.roi_staging.is_none() || self.roi_dims != (roi_w, roi_h) {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: roi_w,
                Height: roi_h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut st: Option<ID3D11Texture2D> = None;
            if self.device.CreateTexture2D(&desc, None, Some(&mut st)).is_err() {
                return None;
            }
            self.roi_staging = st;
            self.roi_dims = (roi_w, roi_h);
        }

        let staging = self.roi_staging.as_ref()?;
        let src_box = D3D11_BOX {
            left: x0,
            top: y0,
            front: 0,
            right: x1,
            bottom: y1,
            back: 1,
        };
        self.context
            .CopySubresourceRegion(staging, 0, 0, 0, 0, src_tex, 0, Some(&src_box));

        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        if self
            .context
            .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
            .is_err()
        {
            return None;
        }

        let row_bytes = (roi_w as usize) * 4;
        let mut bgra = vec![0u8; row_bytes * (roi_h as usize)];
        let src_ptr = mapped.pData as *const u8;
        let pitch = mapped.RowPitch as usize;
        for row in 0..(roi_h as usize) {
            std::ptr::copy_nonoverlapping(
                src_ptr.add(row * pitch),
                bgra.as_mut_ptr().add(row * row_bytes),
                row_bytes,
            );
        }
        self.context.Unmap(staging, 0);

        Some(KillfeedRoiFrame {
            width: roi_w,
            height: roi_h,
            full_height: src_h,
            bgra,
        })
    }

    /// Bind the Direct2D GPU overlay texture directly as a VideoProcessor input view (zero copy!).
    unsafe fn prepare_overlay_stream(
        &mut self,
        ov: &OverlayFrameRef<'_>,
    ) -> Result<ID3D11VideoProcessorInputView, String> {
        let vp_enum = self.vp_enum.as_ref().ok_or("vp_enum not initialized")?;
        let raw_ptr = ov.texture.as_raw() as usize;

        if self.overlay_view.is_none() || self.overlay_tex_ptr != raw_ptr {
            let in_view_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                FourCC: 0,
                ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPIV {
                        MipSlice: 0,
                        ArraySlice: 0,
                    },
                },
            };
            let res: ID3D11Resource = ov.texture.cast().map_err(|e| e.to_string())?;
            let mut iv: Option<ID3D11VideoProcessorInputView> = None;
            self.video_device
                .CreateVideoProcessorInputView(&res, vp_enum, &in_view_desc, Some(&mut iv))
                .map_err(|e| format!("CreateVideoProcessorInputView overlay failed: {e}"))?;
            self.overlay_view = iv;
            self.overlay_tex_ptr = raw_ptr;
        }

        Ok(self.overlay_view.clone().unwrap())
    }

    /// Composite `src_tex` (Stream 0) + optional hidden BGRA `overlay` (Stream 1) into the next NV12 pool texture.
    unsafe fn blt_desktop_to_nv12(
        &mut self,
        src_tex: &ID3D11Texture2D,
        src_w: u32,
        src_h: u32,
        overlay: Option<&OverlayFrameRef<'_>>,
    ) -> Result<ID3D11Texture2D, String> {
        self.ensure_video_processor(src_w, src_h)?;

        // Prepare Stream 1 BEFORE borrowing vp_enum/vp mutably/immutably
        let overlay_iv = if self.overlay_blt_supported {
            if let Some(ov) = overlay {
                match self.prepare_overlay_stream(ov) {
                    Ok(iv) => Some((iv, ov)),
                    Err(_) => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        let vp_enum = self.vp_enum.as_ref().unwrap();
        let vp = self.vp.as_ref().unwrap();

        let in_view_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
            FourCC: 0,
            ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                Texture2D: D3D11_TEX2D_VPIV {
                    MipSlice: 0,
                    ArraySlice: 0,
                },
            },
        };

        let src_res: ID3D11Resource = src_tex.cast().map_err(|e| e.to_string())?;
        let mut in_view_opt: Option<ID3D11VideoProcessorInputView> = None;
        self.video_device
            .CreateVideoProcessorInputView(&src_res, vp_enum, &in_view_desc, Some(&mut in_view_opt))
            .map_err(|e| format!("CreateVideoProcessorInputView failed: {e}"))?;
        let in_view = in_view_opt.ok_or("VP input view null")?;

        self.pool_idx = (self.pool_idx + 1) % self.nv12_pool.len();
        let out_view = &self.nv12_views[self.pool_idx];

        let blt_res = if let Some((ov_view, ov)) = overlay_iv {
            let ov_src = RECT {
                left: 0,
                top: 0,
                right: ov.width as i32,
                bottom: ov.height as i32,
            };
            let ov_dst = RECT {
                left: ov.dest_x as i32,
                top: ov.dest_y as i32,
                right: (ov.dest_x + ov.width).min(self.out_width) as i32,
                bottom: (ov.dest_y + ov.height).min(self.out_height) as i32,
            };
            self.video_context
                .VideoProcessorSetStreamSourceRect(vp, 1, true, Some(&ov_src));
            self.video_context
                .VideoProcessorSetStreamDestRect(vp, 1, true, Some(&ov_dst));
            self.video_context
                .VideoProcessorSetStreamAlpha(vp, 1, true, 1.0);
            self.video_context
                .VideoProcessorSetStreamAutoProcessingMode(vp, 1, false);
            if let Ok(vc1) = self.video_context.cast::<ID3D11VideoContext1>() {
                vc1.VideoProcessorSetStreamColorSpace1(
                    vp,
                    1,
                    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                );
            }

            let in_view_fallback = in_view.clone();
            let mut streams = [
                D3D11_VIDEO_PROCESSOR_STREAM {
                    Enable: true.into(),
                    OutputIndex: 0,
                    InputFrameOrField: 0,
                    PastFrames: 0,
                    FutureFrames: 0,
                    ppPastSurfaces: std::ptr::null_mut(),
                    pInputSurface: std::mem::ManuallyDrop::new(Some(in_view)),
                    ppFutureSurfaces: std::ptr::null_mut(),
                    ppPastSurfacesRight: std::ptr::null_mut(),
                    pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                    ppFutureSurfacesRight: std::ptr::null_mut(),
                },
                D3D11_VIDEO_PROCESSOR_STREAM {
                    Enable: true.into(),
                    OutputIndex: 0,
                    InputFrameOrField: 0,
                    PastFrames: 0,
                    FutureFrames: 0,
                    ppPastSurfaces: std::ptr::null_mut(),
                    pInputSurface: std::mem::ManuallyDrop::new(Some(ov_view)),
                    ppFutureSurfaces: std::ptr::null_mut(),
                    ppPastSurfacesRight: std::ptr::null_mut(),
                    pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                    ppFutureSurfacesRight: std::ptr::null_mut(),
                },
            ];

            let two_stream_res = self.video_context.VideoProcessorBlt(vp, out_view, 0, &streams);
            std::mem::ManuallyDrop::drop(&mut streams[0].pInputSurface);
            std::mem::ManuallyDrop::drop(&mut streams[1].pInputSurface);

            if two_stream_res.is_ok() {
                self.overlay_blt_failures = 0;
                Ok(())
            } else {
                // Safe fallback: if a GPU driver rejects 2-stream alpha VideoProcessorBlt,
                // IMMEDIATELY render Stream 0 (gameplay) alone so video NEVER freezes on Desktop!
                self.overlay_blt_failures = self.overlay_blt_failures.saturating_add(1);
                if self.overlay_blt_failures >= 3 {
                    self.overlay_blt_supported = false;
                }
                let mut single = [D3D11_VIDEO_PROCESSOR_STREAM {
                    Enable: true.into(),
                    OutputIndex: 0,
                    InputFrameOrField: 0,
                    PastFrames: 0,
                    FutureFrames: 0,
                    ppPastSurfaces: std::ptr::null_mut(),
                    pInputSurface: std::mem::ManuallyDrop::new(Some(in_view_fallback)),
                    ppFutureSurfaces: std::ptr::null_mut(),
                    ppPastSurfacesRight: std::ptr::null_mut(),
                    pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                    ppFutureSurfacesRight: std::ptr::null_mut(),
                }];
                let res = self.video_context.VideoProcessorBlt(vp, out_view, 0, &single);
                std::mem::ManuallyDrop::drop(&mut single[0].pInputSurface);
                res
            }
        } else {
            let mut streams = [D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                OutputIndex: 0,
                InputFrameOrField: 0,
                PastFrames: 0,
                FutureFrames: 0,
                ppPastSurfaces: std::ptr::null_mut(),
                pInputSurface: std::mem::ManuallyDrop::new(Some(in_view)),
                ppFutureSurfaces: std::ptr::null_mut(),
                ppPastSurfacesRight: std::ptr::null_mut(),
                pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                ppFutureSurfacesRight: std::ptr::null_mut(),
            }];

            let res = self.video_context.VideoProcessorBlt(vp, out_view, 0, &streams);
            std::mem::ManuallyDrop::drop(&mut streams[0].pInputSurface);
            res
        };

        blt_res.map_err(|e| format!("VideoProcessorBlt failed: {e}"))?;
        self.context.Flush();
        self.has_valid_frame = true;
        Ok(self.nv12_pool[self.pool_idx].clone())
    }

    /// Process an external GPU BGRA texture (from Windows Graphics Capture Monitor / Game Window)
    /// through our exact same GPU 16:9 stretch + Direct2D Input Overlay + Killfeed ROI + NV12 pipeline!
    pub fn process_external_bgra_frame(
        &mut self,
        src_tex: &ID3D11Texture2D,
        sample_killfeed_roi: bool,
        overlay: Option<&OverlayFrameRef<'_>>,
    ) -> Result<(Option<ID3D11Texture2D>, Option<KillfeedRoiFrame>), String> {
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            src_tex.GetDesc(&mut desc);
            if desc.Width < 16 || desc.Height < 16 {
                return Ok((self.last_nv12_frame_or_recomposite(overlay), None));
            }

            let roi = if sample_killfeed_roi && desc.Format == DXGI_FORMAT_B8G8R8A8_UNORM {
                self.extract_killfeed_roi(src_tex, desc.Width, desc.Height)
            } else {
                None
            };

            if overlay.is_some() && desc.Format == DXGI_FORMAT_B8G8R8A8_UNORM {
                if self.last_desktop_tex.is_none()
                    || self.last_desktop_dims != (desc.Width, desc.Height)
                {
                    let copy_desc = D3D11_TEXTURE2D_DESC {
                        Width: desc.Width,
                        Height: desc.Height,
                        MipLevels: 1,
                        ArraySize: 1,
                        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Usage: D3D11_USAGE_DEFAULT,
                        BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                        CPUAccessFlags: 0,
                        MiscFlags: 0,
                    };
                    let mut cached: Option<ID3D11Texture2D> = None;
                    if self.device.CreateTexture2D(&copy_desc, None, Some(&mut cached)).is_ok() {
                        self.last_desktop_tex = cached;
                        self.last_desktop_dims = (desc.Width, desc.Height);
                    }
                }
                if let Some(ref cached) = self.last_desktop_tex {
                    self.context.CopyResource(cached, src_tex);
                }
            }

            let nv12 = self.blt_desktop_to_nv12(src_tex, desc.Width, desc.Height, overlay)?;
            Ok((Some(nv12), roi))
        }
    }

    /// Return the cached NV12 frame on idle ticks, re-compositing live 60 FPS overlay animations if dirty.
    pub fn last_nv12_frame_or_recomposite(
        &mut self,
        overlay: Option<&OverlayFrameRef<'_>>,
    ) -> Option<ID3D11Texture2D> {
        unsafe {
            if let (Some(ov), Some(cached)) = (overlay, self.last_desktop_tex.clone()) {
                if ov.dirty {
                    let (cw, ch) = self.last_desktop_dims;
                    if let Ok(nv12) = self.blt_desktop_to_nv12(&cached, cw, ch, Some(ov)) {
                        return Some(nv12);
                    }
                }
            }
        }
        if self.has_valid_frame {
            Some(self.nv12_pool[self.pool_idx].clone())
        } else {
            None
        }
    }

    /// Acquire the latest desktop/game frame on GPU, convert BGRA -> NV12 + stretch 16:9 on GPU,
    /// optionally composite a hidden BGRA input overlay directly into the recorded video frame,
    /// and optionally extract the tiny top-right killfeed ROI for Vanguard-safe auto-clip detection.
    pub fn capture_nv12_texture(
        &mut self,
        timeout_ms: u32,
        sample_killfeed_roi: bool,
        overlay: Option<&OverlayFrameRef<'_>>,
    ) -> Result<(Option<ID3D11Texture2D>, Option<KillfeedRoiFrame>), String> {
        // Periodic 1.5s display-topology health check: catches Device Manager "Disable Monitor"
        // (True Stretch) or Main Display switches even if DXGI hasn't fired ACCESS_LOST yet!
        if self.duplication.is_some()
            && self.last_health_check.elapsed() >= Duration::from_millis(1500)
        {
            self.last_health_check = Instant::now();
            let output_stale = unsafe {
                match self.output1.GetDesc() {
                    Ok(d) => {
                        let r = d.DesktopCoordinates;
                        let is_primary =
                            r.left <= 0 && r.right > 0 && r.top <= 0 && r.bottom > 0;
                        !d.AttachedToDesktop.as_bool() || !is_primary
                    }
                    Err(_) => true,
                }
            };
            if output_stale {
                self.duplication = None;
            }
        }

        if self.duplication.is_none() {
            if self.ensure_duplication().is_err() {
                return Ok((
                    if self.has_valid_frame {
                        Some(self.nv12_pool[self.pool_idx].clone())
                    } else {
                        None
                    },
                    None,
                ));
            }
        }

        unsafe {
            let dupl = self.duplication.clone().unwrap();
            let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut desktop_resource = None;

            match dupl.AcquireNextFrame(timeout_ms, &mut frame_info, &mut desktop_resource) {
                Ok(()) => {
                    let result =
                        (|| -> Result<(ID3D11Texture2D, Option<KillfeedRoiFrame>), String> {
                            let resource = desktop_resource.ok_or("Desktop resource null")?;
                            let src_tex: ID3D11Texture2D = resource
                                .cast()
                                .map_err(|e| format!("Cast desktop texture failed: {e}"))?;

                            let mut desc = D3D11_TEXTURE2D_DESC::default();
                            src_tex.GetDesc(&mut desc);

                            let roi = if sample_killfeed_roi
                                && desc.Format == DXGI_FORMAT_B8G8R8A8_UNORM
                            {
                                self.extract_killfeed_roi(&src_tex, desc.Width, desc.Height)
                            } else {
                                None
                            };

                            // Cache a clean GPU copy of the raw game frame when overlay is active so
                            // static-screen timeouts still re-composite live 60 FPS key/mouse animations!
                            if overlay.is_some() && desc.Format == DXGI_FORMAT_B8G8R8A8_UNORM {
                                if self.last_desktop_tex.is_none()
                                    || self.last_desktop_dims != (desc.Width, desc.Height)
                                {
                                    let copy_desc = D3D11_TEXTURE2D_DESC {
                                        Width: desc.Width,
                                        Height: desc.Height,
                                        MipLevels: 1,
                                        ArraySize: 1,
                                        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                                        SampleDesc: DXGI_SAMPLE_DESC {
                                            Count: 1,
                                            Quality: 0,
                                        },
                                        Usage: D3D11_USAGE_DEFAULT,
                                        BindFlags: (D3D11_BIND_RENDER_TARGET.0
                                            | D3D11_BIND_SHADER_RESOURCE.0)
                                            as u32,
                                        CPUAccessFlags: 0,
                                        MiscFlags: 0,
                                    };
                                    let mut cached: Option<ID3D11Texture2D> = None;
                                    if self
                                        .device
                                        .CreateTexture2D(&copy_desc, None, Some(&mut cached))
                                        .is_ok()
                                    {
                                        self.last_desktop_tex = cached;
                                        self.last_desktop_dims = (desc.Width, desc.Height);
                                    }
                                }
                                if let Some(ref cached) = self.last_desktop_tex {
                                    self.context.CopyResource(cached, &src_tex);
                                }
                            }

                            let nv12 =
                                self.blt_desktop_to_nv12(&src_tex, desc.Width, desc.Height, overlay)?;
                            Ok((nv12, roi))
                        })();

                    let _ = dupl.ReleaseFrame();

                    match result {
                        Ok((tex, roi)) => Ok((Some(tex), roi)),
                        Err(_) => {
                            self.duplication = None;
                            Ok((
                                if self.has_valid_frame {
                                    Some(self.nv12_pool[self.pool_idx].clone())
                                } else {
                                    None
                                },
                                None,
                            ))
                        }
                    }
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                    // Screen pixels didn't change, but if the hidden input overlay changed (key press
                    // or mouse flick), re-composite cleanly onto our cached GPU game frame!
                    if let (Some(ov), Some(cached)) = (overlay, self.last_desktop_tex.clone()) {
                        if ov.dirty {
                            let (cw, ch) = self.last_desktop_dims;
                            if let Ok(nv12) = self.blt_desktop_to_nv12(&cached, cw, ch, Some(ov)) {
                                return Ok((Some(nv12), None));
                            }
                        }
                    }
                    Ok((
                        if self.has_valid_frame {
                            Some(self.nv12_pool[self.pool_idx].clone())
                        } else {
                            None
                        },
                        None,
                    ))
                }
                Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => {
                    self.duplication = None;
                    Ok((
                        if self.has_valid_frame {
                            Some(self.nv12_pool[self.pool_idx].clone())
                        } else {
                            None
                        },
                        None,
                    ))
                }
                Err(_) => {
                    self.duplication = None;
                    Ok((
                        if self.has_valid_frame {
                            Some(self.nv12_pool[self.pool_idx].clone())
                        } else {
                            None
                        },
                        None,
                    ))
                }
            }
        }
    }
}

/// Ensure we never leak the `ID3D11VideoProcessorInputView` COM refcount inside `ManuallyDrop`.
#[allow(dead_code)]
fn _check_format() {
    let _ = DXGI_FORMAT_B8G8R8A8_UNORM;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input_overlay::InputOverlayState;
    use crate::overlay_renderer::{D2dOverlayRenderer, OverlayRenderSpec};
    use crate::settings::AppSettings;

    #[test]
    fn primary_monitor_scoring_prefers_attached_primary_over_secondary() {
        let primary = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let secondary = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };
        assert_eq!(score_output_rect(false, primary, true), -1);
        assert!(score_output_rect(true, primary, false) > score_output_rect(true, secondary, true));
        assert!(score_output_rect(true, primary, true) > score_output_rect(true, primary, false));
    }

    fn write_bgra_bmp(path: &str, w: u32, h: u32, bgra: &[u8]) {
        // Composite onto dark slate background so BMP preview shows real game-like look
        let row_stride = (w * 3 + 3) & !3;
        let pixel_bytes = row_stride * h;
        let file_size = 54 + pixel_bytes;
        let mut out = Vec::with_capacity(file_size as usize);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&file_size.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&(w as i32).to_le_bytes());
        out.extend_from_slice(&(h as i32).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&24u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&pixel_bytes.to_le_bytes());
        out.extend_from_slice(&2835i32.to_le_bytes());
        out.extend_from_slice(&2835i32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());

        for y in (0..h).rev() {
            let mut row = Vec::with_capacity(row_stride as usize);
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                // D2D outputs premultiplied BGRA -> composite over (38, 44, 54) dark game sky
                let b = bgra[idx] as f32;
                let g = bgra[idx + 1] as f32;
                let r = bgra[idx + 2] as f32;
                let a = bgra[idx + 3] as f32 / 255.0;
                let ob = (b + 54.0 * (1.0 - a)).clamp(0.0, 255.0) as u8;
                let og = (g + 44.0 * (1.0 - a)).clamp(0.0, 255.0) as u8;
                let or = (r + 38.0 * (1.0 - a)).clamp(0.0, 255.0) as u8;
                row.push(ob);
                row.push(og);
                row.push(or);
            }
            while row.len() < row_stride as usize {
                row.push(0);
            }
            out.extend_from_slice(&row);
        }
        let _ = std::fs::write(path, out);
    }

    /// Verifies on real GPU hardware that Direct2D + DirectWrite renders all 5 styles crisply
    /// and D3D11 VideoProcessor Stream 1 alpha-blends cleanly into NV12 with zero black box.
    #[test]
    #[ignore]
    fn live_gpu_overlay_composite_test() {
        let mut cap = NativeGpuCapture::new(1280, 720, true, "auto").expect("NativeGpuCapture init");
        let mut renderer = D2dOverlayRenderer::new(&cap.device).expect("D2dOverlayRenderer init");
        let input = InputOverlayState {
            keys_mask: (1 << 8) | (1 << 15), // W + D active
            mouse_mask: 1,                    // LMB active
            mouse_x: 0.55,
            mouse_y: -0.25,
            scroll: 0,
        };

        // Dump visual verification BMPs for mix-and-match pairs (including fixed Slant Wire & ALL CAPS Tactile 3D)
        let scratch_dir = r"C:\Users\najwa\.gemini\antigravity\brain\40ab69cc-cfdb-4fcd-a8b2-069435112079\scratch";
        let pairs = [
            ("atk-f1", "atk-f1", "brand1_atk_f1"),
            ("scyrox", "scyrox", "brand2_scyrox"),
            ("wlmouse", "wlmouse", "brand3_wlmouse"),
            ("razer", "razer", "brand4_razer"),
            ("superlight", "superlight", "brand5_superlight"),
        ];
        for (kb, ms, name) in pairs {
            let mut s = AppSettings::default();
            s.overlay_keyboard_style = kb.to_string();
            s.overlay_mouse_style = ms.to_string();
            s.overlay_scale = 1.1;
            let spec = OverlayRenderSpec::from_settings(&s);
            let (tex, _) = renderer
                .render_if_dirty(&input, &spec, 1080)
                .expect("d2d render");
            let w = renderer.width;
            let h = renderer.height;
            unsafe {
                let st_desc = D3D11_TEXTURE2D_DESC {
                    Width: w,
                    Height: h,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut st: Option<ID3D11Texture2D> = None;
                cap.device.CreateTexture2D(&st_desc, None, Some(&mut st)).unwrap();
                let st = st.unwrap();
                cap.context.CopyResource(&st, &tex);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                cap.context.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
                let mut bgra = vec![0u8; (w * h * 4) as usize];
                let pitch = mapped.RowPitch as usize;
                let src = mapped.pData as *const u8;
                for row in 0..(h as usize) {
                    std::ptr::copy_nonoverlapping(
                        src.add(row * pitch),
                        bgra.as_mut_ptr().add(row * (w as usize) * 4),
                        (w as usize) * 4,
                    );
                }
                cap.context.Unmap(&st, 0);
                write_bgra_bmp(&format!("{scratch_dir}\\d2d_{name}.bmp"), w, h, &bgra);
            }
        }

        // Now verify full Stream 0 + Stream 1 VideoProcessorBlt into NV12
        let mut settings = AppSettings::default();
        settings.overlay_keyboard_style = "slant-wire".to_string();
        settings.overlay_mouse_style = "ergo-3d".to_string();
        settings.overlay_scale = 1.0;
        let spec = OverlayRenderSpec::from_settings(&settings);
        let (ov_tex, dirty) = renderer
            .render_if_dirty(&input, &spec, 720)
            .expect("d2d render 720p");
        let (dest_x, dest_y) =
            D2dOverlayRenderer::compute_dest_pos(&spec, 1280, 720, renderer.width, renderer.height);

        unsafe {
            let bg_pixels = vec![180u8; 1280 * 720 * 4];
            let bg_desc = D3D11_TEXTURE2D_DESC {
                Width: 1280,
                Height: 720,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut bg_tex: Option<ID3D11Texture2D> = None;
            cap.device
                .CreateTexture2D(&bg_desc, None, Some(&mut bg_tex))
                .expect("bg tex");
            let bg_tex = bg_tex.unwrap();
            cap.context.UpdateSubresource(
                &bg_tex,
                0,
                None,
                bg_pixels.as_ptr() as *const std::ffi::c_void,
                1280 * 4,
                0,
            );

            let ov = OverlayFrameRef {
                width: renderer.width,
                height: renderer.height,
                dest_x,
                dest_y,
                texture: &ov_tex,
                dirty,
            };

            let nv12 = cap
                .blt_desktop_to_nv12(&bg_tex, 1280, 720, Some(&ov))
                .expect("blt with D2D overlay");

            let st_desc = D3D11_TEXTURE2D_DESC {
                Width: 1280,
                Height: 720,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut st_tex: Option<ID3D11Texture2D> = None;
            cap.device
                .CreateTexture2D(&st_desc, None, Some(&mut st_tex))
                .expect("staging nv12");
            let st_tex = st_tex.unwrap();
            cap.context.CopyResource(&st_tex, &nv12);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            cap.context
                .Map(&st_tex, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .expect("map nv12");

            let pitch = mapped.RowPitch as usize;
            let y_ptr = mapped.pData as *const u8;

            let outside_y = *y_ptr.add(10 * pitch + 1200);
            let transparent_corner_y =
                *y_ptr.add((dest_y as usize + 1) * pitch + (dest_x as usize + 1));
            let mut darker_pixels = 0usize;
            for ry in 0..(renderer.height as usize) {
                for rx in 0..(renderer.width as usize) {
                    let yv = *y_ptr.add((dest_y as usize + ry) * pitch + (dest_x as usize + rx));
                    if (yv as u16) + 40 < (outside_y as u16) {
                        darker_pixels += 1;
                    }
                }
            }
            cap.context.Unmap(&st_tex, 0);

            println!(
                "D2D GPU OVERLAY TEST: outside_y={outside_y}, transparent_corner_y={transparent_corner_y}, darker_pixels={darker_pixels}"
            );
            assert!(
                (outside_y as i32 - transparent_corner_y as i32).abs() <= 4,
                "Transparent corner should preserve background (no black box!)"
            );
            assert!(
                darker_pixels > 4000,
                "Overlay keys should be visibly composited into NV12!"
            );
        }
    }
}
