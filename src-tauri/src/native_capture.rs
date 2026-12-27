use crate::valorant_kill::KillfeedRoiFrame;
use windows::core::Interface;
use windows::Win32::Foundation::{HMODULE, RECT};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11Resource,
    ID3D11Texture2D, ID3D11VideoContext, ID3D11VideoDevice, ID3D11VideoProcessor,
    ID3D11VideoProcessorEnumerator, ID3D11VideoProcessorInputView,
    ID3D11VideoProcessorOutputView, D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE,
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_SDK_VERSION, D3D11_TEX2D_VPIV, D3D11_TEX2D_VPOV, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
    D3D11_VIDEO_PROCESSOR_CONTENT_DESC, D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0, D3D11_VIDEO_PROCESSOR_STREAM,
    D3D11_VIDEO_USAGE_PLAYBACK_NORMAL, D3D11_VPIV_DIMENSION_TEXTURE2D,
    D3D11_VPOV_DIMENSION_TEXTURE2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO,
};

const NV12_POOL_SIZE: usize = 8;

/// Optional hidden BGRA input-overlay frame to composite directly onto the recorded video on GPU.
pub struct OverlayFrameRef<'a> {
    pub width: u32,
    pub height: u32,
    pub dest_x: u32,
    pub dest_y: u32,
    pub bgra: &'a [u8],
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
    overlay_tex: Option<ID3D11Texture2D>,
    overlay_view: Option<ID3D11VideoProcessorInputView>,
    overlay_dims: (u32, u32),
    roi_staging: Option<ID3D11Texture2D>,
    roi_dims: (u32, u32),
    pub out_width: u32,
    pub out_height: u32,
    pub stretch_to_16_9: bool,
    pub adapter_name: String,
}

impl NativeGpuCapture {
    pub fn new(out_width: u32, out_height: u32, stretch_to_16_9: bool) -> Result<Self, String> {
        unsafe {
            let factory: IDXGIFactory1 =
                CreateDXGIFactory1().map_err(|e| format!("CreateDXGIFactory1 failed: {e}"))?;

            // Find the adapter that owns the primary monitor output (Output 0)
            let mut chosen_adapter: Option<IDXGIAdapter1> = None;
            let mut chosen_output: Option<IDXGIOutput1> = None;
            let mut adapter_name = String::from("GPU");

            for idx in 0..8 {
                let Ok(adapter) = factory.EnumAdapters1(idx) else {
                    break;
                };
                if let Ok(output) = adapter.EnumOutputs(0) {
                    if let Ok(out1) = output.cast::<IDXGIOutput1>() {
                        if let Ok(desc) = adapter.GetDesc1() {
                            let len = desc
                                .Description
                                .iter()
                                .position(|&c| c == 0)
                                .unwrap_or(desc.Description.len());
                            adapter_name = String::from_utf16_lossy(&desc.Description[..len]);
                        }
                        chosen_adapter = Some(adapter);
                        chosen_output = Some(out1);
                        break;
                    }
                }
            }

            let adapter =
                chosen_adapter.ok_or_else(|| "Tidak ditemukan monitor/adapter DXGI aktif".to_string())?;
            let output1 =
                chosen_output.ok_or_else(|| "Tidak ditemukan IDXGIOutput1 primer".to_string())?;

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
                overlay_tex: None,
                overlay_view: None,
                overlay_dims: (0, 0),
                roi_staging: None,
                roi_dims: (0, 0),
                out_width,
                out_height,
                stretch_to_16_9,
                adapter_name,
            };

            cap.ensure_duplication()?;
            Ok(cap)
        }
    }

    fn ensure_duplication(&mut self) -> Result<(), String> {
        if self.duplication.is_some() {
            return Ok(());
        }
        unsafe {
            let dupl = self
                .output1
                .DuplicateOutput(&self.device)
                .map_err(|e| format!("DuplicateOutput failed: {e}"))?;
            self.duplication = Some(dupl);
            Ok(())
        }
    }

    fn ensure_video_processor(&mut self, src_w: u32, src_h: u32) -> Result<(), String> {
        if self.vp.is_some() && self.vp_src_dims == (src_w, src_h) {
            return Ok(());
        }

        unsafe {
            let content_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: DXGI_RATIONAL {
                    Numerator: 60,
                    Denominator: 1,
                },
                InputWidth: src_w,
                InputHeight: src_h,
                OutputFrameRate: DXGI_RATIONAL {
                    Numerator: 60,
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

    /// Ensure the GPU BGRA overlay texture & VideoProcessor input view match `(ov_w, ov_h)` and upload pixels when dirty.
    unsafe fn prepare_overlay_stream(
        &mut self,
        ov: &OverlayFrameRef<'_>,
    ) -> Result<ID3D11VideoProcessorInputView, String> {
        let vp_enum = self.vp_enum.as_ref().ok_or("vp_enum not initialized")?;

        if self.overlay_tex.is_none() || self.overlay_dims != (ov.width, ov.height) {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: ov.width,
                Height: ov.height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut tex: Option<ID3D11Texture2D> = None;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut tex))
                .map_err(|e| format!("CreateTexture2D overlay failed: {e}"))?;
            self.overlay_tex = tex;
            self.overlay_view = None;
            self.overlay_dims = (ov.width, ov.height);
        }

        let tex = self.overlay_tex.as_ref().ok_or("overlay texture null")?;

        if ov.dirty || self.overlay_view.is_none() {
            let row_pitch = ov.width * 4;
            self.context.UpdateSubresource(
                tex,
                0,
                None,
                ov.bgra.as_ptr() as *const std::ffi::c_void,
                row_pitch,
                0,
            );
        }

        if self.overlay_view.is_none() {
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
            let res: ID3D11Resource = tex.cast().map_err(|e| e.to_string())?;
            let mut iv: Option<ID3D11VideoProcessorInputView> = None;
            self.video_device
                .CreateVideoProcessorInputView(&res, vp_enum, &in_view_desc, Some(&mut iv))
                .map_err(|e| format!("CreateVideoProcessorInputView overlay failed: {e}"))?;
            self.overlay_view = iv;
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
        let overlay_iv = if let Some(ov) = overlay {
            match self.prepare_overlay_stream(ov) {
                Ok(iv) => Some((iv, ov)),
                Err(_) => None,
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

            let res = self.video_context.VideoProcessorBlt(vp, out_view, 0, &streams);
            std::mem::ManuallyDrop::drop(&mut streams[0].pInputSurface);
            std::mem::ManuallyDrop::drop(&mut streams[1].pInputSurface);
            res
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

    /// Acquire the latest desktop/game frame on GPU, convert BGRA -> NV12 + stretch 16:9 on GPU,
    /// optionally composite a hidden BGRA input overlay directly into the recorded video frame,
    /// and optionally extract the tiny top-right killfeed ROI for Vanguard-safe auto-clip detection.
    pub fn capture_nv12_texture(
        &mut self,
        timeout_ms: u32,
        sample_killfeed_roi: bool,
        overlay: Option<&OverlayFrameRef<'_>>,
    ) -> Result<(Option<ID3D11Texture2D>, Option<KillfeedRoiFrame>), String> {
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
    use crate::overlay_renderer::{OverlayRenderSpec, OverlayRenderer};
    use crate::settings::AppSettings;

    /// Verifies on real GPU hardware that D3D11 VideoProcessor Stream 1 alpha-blends our
    /// BGRA overlay cleanly onto a background frame with ZERO black-box artifacts.
    #[test]
    #[ignore]
    fn live_gpu_overlay_composite_test() {
        let mut cap = NativeGpuCapture::new(1280, 720, true).expect("NativeGpuCapture init");
        let mut renderer = OverlayRenderer::new();
        let mut settings = AppSettings::default();
        settings.overlay_style = "slant-wire".to_string();
        settings.overlay_scale = 1.0;
        let spec = OverlayRenderSpec::from_settings(&settings);
        let input = InputOverlayState {
            keys_mask: (1 << 8) | (1 << 15), // W + D active
            mouse_mask: 1,
            mouse_x: 0.6,
            mouse_y: -0.2,
            scroll: 0,
        };
        let dirty = renderer.render_if_dirty(&input, &spec, 720);
        let (dest_x, dest_y) =
            OverlayRenderer::compute_dest_pos(&spec, 1280, 720, renderer.width, renderer.height);

        // Create a uniform mid-bright grey BGRA background texture (RGB = 180,180,180)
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
                bgra: &renderer.bgra,
                dirty,
            };

            let nv12 = cap
                .blt_desktop_to_nv12(&bg_tex, 1280, 720, Some(&ov))
                .expect("blt with overlay");

            // Read back NV12 Y plane via staging texture to verify alpha blending!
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

            // 1. Sample outside overlay (top-right corner): should be bright grey (~165-185)
            let outside_y = *y_ptr.add(10 * pitch + 1200);
            // 2. Sample transparent corner pixel INSIDE overlay rect (dest_x + 1, dest_y + 1):
            //    MUST match outside_y (proves per-pixel alpha works with ZERO black box!)
            let transparent_corner_y =
                *y_ptr.add((dest_y as usize + 1) * pitch + (dest_x as usize + 1));
            // 3. Count dark key-interior pixels inside overlay rect (proves overlay was drawn!)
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
                "GPU OVERLAY TEST: outside_y={outside_y}, transparent_corner_y={transparent_corner_y}, darker_pixels={darker_pixels}"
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
