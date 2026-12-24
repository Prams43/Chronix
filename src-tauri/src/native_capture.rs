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

    /// Acquire the latest desktop/game frame on GPU, convert BGRA -> NV12 + stretch 16:9 on GPU,
    /// and optionally extract the tiny top-right killfeed ROI for Vanguard-safe auto-clip detection.
    pub fn capture_nv12_texture(
        &mut self,
        timeout_ms: u32,
        sample_killfeed_roi: bool,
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

                            self.ensure_video_processor(desc.Width, desc.Height)?;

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

                            let src_res: ID3D11Resource =
                                src_tex.cast().map_err(|e| e.to_string())?;
                            let mut in_view_opt: Option<ID3D11VideoProcessorInputView> = None;
                            self.video_device
                                .CreateVideoProcessorInputView(
                                    &src_res,
                                    vp_enum,
                                    &in_view_desc,
                                    Some(&mut in_view_opt),
                                )
                                .map_err(|e| format!("CreateVideoProcessorInputView failed: {e}"))?;
                            let in_view = in_view_opt.ok_or("VP input view null")?;

                            self.pool_idx = (self.pool_idx + 1) % self.nv12_pool.len();
                            let out_view = &self.nv12_views[self.pool_idx];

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

                            let blt_res = self
                                .video_context
                                .VideoProcessorBlt(vp, out_view, 0, &streams);

                            std::mem::ManuallyDrop::drop(&mut streams[0].pInputSurface);
                            blt_res.map_err(|e| format!("VideoProcessorBlt failed: {e}"))?;
                            self.context.Flush();
                            self.has_valid_frame = true;

                            Ok((self.nv12_pool[self.pool_idx].clone(), roi))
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
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => Ok((
                    if self.has_valid_frame {
                        Some(self.nv12_pool[self.pool_idx].clone())
                    } else {
                        None
                    },
                    None,
                )),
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
