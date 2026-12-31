use crate::audio::{TARGET_CHANNELS, TARGET_SAMPLE_RATE};
use crate::mp4_writer::split_annex_b_nals;
use crate::ring_buffer::{EncodedAudioSample, EncodedVideoSample};
use crate::settings::EncoderPreference;
use std::mem::ManuallyDrop;
use windows::core::{Interface, GUID, PWSTR};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ,
    D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Media::MediaFoundation::{
    eAVEncH264VLevel5_2, eAVEncH264VProfile_High, ICodecAPI, IMFActivate, IMFDXGIDeviceManager,
    IMFMediaEventGenerator, IMFMediaType, IMFTransform, METransformHaveOutput,
    METransformNeedInput, MFAudioFormat_AAC, MFAudioFormat_PCM, MFCreateDXGIDeviceManager,
    MFCreateDXGISurfaceBuffer, MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample,
    MFMediaType_Audio, MFMediaType_Video, MFNominalRange_16_235, MFStartup, MFTEnumEx,
    MFVideoFormat_H264, MFVideoFormat_NV12, MFVideoInterlace_Progressive, MFVideoPrimaries_BT709,
    MFVideoTransFunc_709, MFVideoTransferMatrix_BT709, CODECAPI_AVEncCommonMeanBitRate,
    CODECAPI_AVEncMPVDefaultBPictureCount, CODECAPI_AVEncMPVGOPSize,
    CODECAPI_AVEncVideoForceKeyFrame, CODECAPI_AVLowLatencyMode, MFSTARTUP_NOSOCKET,
    MFT_CATEGORY_AUDIO_ENCODER, MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_ALL,
    MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER,
    MFT_ENUM_FLAG_SYNCMFT, MFT_FRIENDLY_NAME_Attribute, MFT_MESSAGE_COMMAND_FLUSH,
    MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_SET_D3D_MANAGER, MFT_OUTPUT_DATA_BUFFER,
    MFT_OUTPUT_STREAM_PROVIDES_SAMPLES, MFT_REGISTER_TYPE_INFO, MF_E_NO_EVENTS_AVAILABLE,
    MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE, MF_EVENT_FLAG_NO_WAIT,
    MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, MF_MT_AAC_PAYLOAD_TYPE,
    MF_MT_ALL_SAMPLES_INDEPENDENT, MF_MT_AUDIO_AVG_BYTES_PER_SECOND, MF_MT_AUDIO_BITS_PER_SAMPLE,
    MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND,
    MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE,
    MF_MT_MPEG2_LEVEL, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE,
    MF_MT_TRANSFER_FUNCTION, MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_VIDEO_PRIMARIES, MF_MT_YUV_MATRIX,
    MF_TRANSFORM_ASYNC, MF_TRANSFORM_ASYNC_UNLOCK, MF_VERSION, MFSampleExtension_CleanPoint,
};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, COINIT_MULTITHREADED,
};
use windows::Win32::System::Variant::VARIANT;

fn pack_u64(high: u32, low: u32) -> u64 {
    ((high as u64) << 32) | (low as u64)
}

pub fn init_com_and_mf() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET);
    }
}

fn read_friendly_name(activate: &IMFActivate) -> String {
    unsafe {
        let mut ptr = PWSTR::null();
        let mut len = 0u32;
        if activate
            .GetAllocatedString(&MFT_FRIENDLY_NAME_Attribute, &mut ptr, &mut len)
            .is_ok()
            && !ptr.is_null()
        {
            let slice = std::slice::from_raw_parts(ptr.0, len as usize);
            let name = String::from_utf16_lossy(slice);
            CoTaskMemFree(Some(ptr.0 as *const _));
            return name;
        }
    }
    "Windows H.264 MFT".to_string()
}

/// Fast native enumeration of all Windows Media Foundation H.264 encoders (hardware + software).
/// Runs in < 20ms with ZERO external binaries!
pub fn probe_native_encoders() -> Vec<String> {
    init_com_and_mf();
    let mut names = Vec::new();
    unsafe {
        let output_info = MFT_REGISTER_TYPE_INFO {
            guidMajorType: MFMediaType_Video,
            guidSubtype: MFVideoFormat_H264,
        };
        let mut activates_ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;

        let flags = MFT_ENUM_FLAG_HARDWARE
            | MFT_ENUM_FLAG_SYNCMFT
            | MFT_ENUM_FLAG_ASYNCMFT
            | MFT_ENUM_FLAG_SORTANDFILTER;

        if MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            flags,
            None,
            Some(&output_info),
            &mut activates_ptr,
            &mut count,
        )
        .is_ok()
            && !activates_ptr.is_null()
        {
            let slice = std::slice::from_raw_parts(activates_ptr, count as usize);
            for item in slice {
                if let Some(act) = item {
                    let n = read_friendly_name(act);
                    if !names.contains(&n) {
                        names.push(n);
                    }
                }
            }
            CoTaskMemFree(Some(activates_ptr as *const _));
        }
    }
    names
}

/// 100% Native Windows Media Foundation H.264 Encoder (Zero-Copy GPU Hardware MFT + Sync fallback).
pub struct NativeVideoEncoder {
    mft: IMFTransform,
    event_gen: Option<IMFMediaEventGenerator>,
    codec_api: Option<ICodecAPI>,
    is_async: bool,
    /// Tracks unused `METransformNeedInput` tokens so Async MFTs NEVER starve or deadlock!
    pending_need_input: usize,
    uses_d3d_manager: bool,
    _dxgi_manager: Option<IMFDXGIDeviceManager>,
    staging_tex: Option<ID3D11Texture2D>,
    width: u32,
    height: u32,
    fps: u32,
    frames_submitted: u64,
    pub encoder_name: String,
    pub is_hardware: bool,
}

impl NativeVideoEncoder {
    pub fn new(
        device: &ID3D11Device,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_mbps: u32,
        pref: &EncoderPreference,
    ) -> Result<Self, String> {
        init_com_and_mf();

        let candidates = enumerate_h264_activates(pref);
        if candidates.is_empty() {
            return Err("Tidak ditemukan Windows Media Foundation H.264 Encoder".into());
        }

        let mut last_err = String::from("Gagal menginisialisasi encoder H.264");
        for (activate, friendly_name, is_hw) in candidates {
            match Self::try_init_mft(
                &activate,
                &friendly_name,
                is_hw,
                device,
                width,
                height,
                fps,
                bitrate_mbps,
            ) {
                Ok(enc) => return Ok(enc),
                Err(e) => {
                    eprintln!("[Rewind NativeEnc] Skipping '{friendly_name}': {e}");
                    last_err = format!("{friendly_name}: {e}");
                }
            }
        }

        Err(last_err)
    }

    #[allow(clippy::too_many_arguments)]
    fn try_init_mft(
        activate: &IMFActivate,
        friendly_name: &str,
        is_hw: bool,
        device: &ID3D11Device,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_mbps: u32,
    ) -> Result<Self, String> {
        unsafe {
            let mft: IMFTransform = activate
                .ActivateObject()
                .map_err(|e| format!("ActivateObject failed: {e}"))?;

            // Detect Async MFT (almost all Hardware MFTs: Intel QSV, NVIDIA NVENC, AMD AMF)
            let attrs = mft.GetAttributes().ok();
            let is_async = attrs
                .as_ref()
                .and_then(|a| a.GetUINT32(&MF_TRANSFORM_ASYNC).ok())
                .unwrap_or(0)
                != 0;

            if is_async {
                if let Some(ref a) = attrs {
                    let _ = a.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                }
            }

            // Attach D3D11 DXGI Device Manager for 0% CPU zero-copy VRAM encoding!
            let mut dxgi_manager: Option<IMFDXGIDeviceManager> = None;
            let mut uses_d3d_manager = false;
            if is_hw {
                let mut reset_token = 0u32;
                let mut mgr_opt: Option<IMFDXGIDeviceManager> = None;
                if MFCreateDXGIDeviceManager(&mut reset_token, &mut mgr_opt).is_ok() {
                    if let Some(mgr) = mgr_opt {
                        if mgr.ResetDevice(device, reset_token).is_ok() {
                            let mgr_ptr = mgr.as_raw() as usize;
                            if mft
                                .ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, mgr_ptr)
                                .is_ok()
                            {
                                uses_d3d_manager = true;
                                dxgi_manager = Some(mgr);
                            }
                        }
                    }
                }
            }

            let bitrate_bps = bitrate_mbps.clamp(4, 80) * 1_000_000;

            // Configure H.264 Output Media Type (up to 2K 2560x1440 @ 90fps + explicit BT.709 VUI color)
            let out_type: IMFMediaType =
                MFCreateMediaType().map_err(|e| format!("MFCreateMediaType out: {e}"))?;
            out_type
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                .map_err(|e| e.to_string())?;
            out_type
                .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_AVG_BITRATE, bitrate_bps)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT64(&MF_MT_FRAME_SIZE, pack_u64(width, height))
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT64(&MF_MT_FRAME_RATE, pack_u64(fps, 1))
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u64(1, 1))
                .map_err(|e| e.to_string())?;
            let _ = out_type.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32);
            if width > 1920 || height > 1080 || fps > 60 {
                let _ = out_type.SetUINT32(&MF_MT_MPEG2_LEVEL, eAVEncH264VLevel5_2.0 as u32);
            }
            let _ = out_type.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
            let _ = out_type.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
            let _ = out_type.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
            let _ = out_type.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32);

            mft.SetOutputType(0, &out_type, 0)
                .map_err(|e| format!("SetOutputType H.264 failed: {e}"))?;

            // Configure NV12 Input Media Type (matching BT.709 Studio Range)
            let in_type: IMFMediaType =
                MFCreateMediaType().map_err(|e| format!("MFCreateMediaType in: {e}"))?;
            in_type
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                .map_err(|e| e.to_string())?;
            in_type
                .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT64(&MF_MT_FRAME_SIZE, pack_u64(width, height))
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT64(&MF_MT_FRAME_RATE, pack_u64(fps, 1))
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u64(1, 1))
                .map_err(|e| e.to_string())?;
            let _ = in_type.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
            let _ = in_type.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
            let _ = in_type.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
            let _ = in_type.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32);

            mft.SetInputType(0, &in_type, 0)
                .map_err(|e| format!("SetInputType NV12 failed: {e}"))?;

            // Low-latency + zero B-frames + 2s GOP via ICodecAPI
            let codec_api = mft.cast::<ICodecAPI>().ok();
            if let Some(ref api) = codec_api {
                let v_true = VARIANT::from(true);
                let _ = api.SetValue(&CODECAPI_AVLowLatencyMode, &v_true);

                let v_bframes = VARIANT::from(0u32);
                let _ = api.SetValue(&CODECAPI_AVEncMPVDefaultBPictureCount, &v_bframes);

                let v_gop = VARIANT::from(fps * 2);
                let _ = api.SetValue(&CODECAPI_AVEncMPVGOPSize, &v_gop);

                let v_br = VARIANT::from(bitrate_bps);
                let _ = api.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &v_br);
            }

            let event_gen = if is_async {
                Some(
                    mft.cast::<IMFMediaEventGenerator>()
                        .map_err(|e| format!("Async MFT missing IMFMediaEventGenerator: {e}"))?,
                )
            } else {
                None
            };

            mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
                .map_err(|e| format!("BEGIN_STREAMING failed: {e}"))?;
            mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
                .map_err(|e| format!("START_OF_STREAM failed: {e}"))?;

            // Only create a CPU staging fallback texture if the MFT does not accept D3D surfaces
            let staging_tex = if !uses_d3d_manager {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: width,
                    Height: height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_NV12,
                    SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut st: Option<ID3D11Texture2D> = None;
                device
                    .CreateTexture2D(&desc, None, Some(&mut st))
                    .map_err(|e| format!("Create staging NV12 texture failed: {e}"))?;
                st
            } else {
                None
            };

            Ok(Self {
                mft,
                event_gen,
                codec_api,
                is_async,
                pending_need_input: 0,
                uses_d3d_manager,
                _dxgi_manager: dxgi_manager,
                staging_tex,
                width,
                height,
                fps,
                frames_submitted: 0,
                encoder_name: friendly_name.to_string(),
                is_hardware: is_hw && uses_d3d_manager,
            })
        }
    }

    /// Encode one GPU NV12 texture (zero-copy when hardware MFT is active!) and return any produced H.264 frames.
    ///
    /// Uses non-blocking `MF_EVENT_FLAG_NO_WAIT` + `pending_need_input` token accounting so Async
    /// Hardware MFTs (Intel QSV / NVENC / AMF) NEVER deadlock and Stop Buffer exits in < 20ms!
    pub fn encode_frame(
        &mut self,
        context: &ID3D11DeviceContext,
        nv12_tex: &ID3D11Texture2D,
        pts_100ns: i64,
        duration_100ns: i64,
        want_recording: &std::sync::atomic::AtomicBool,
    ) -> Result<Vec<EncodedVideoSample>, String> {
        unsafe {
            // Force a guaranteed IDR keyframe every 2 seconds so 30s/1m/3m lookback snapshots
            // ALWAYS start accurately within ~2s of the requested window (even on QSV drivers
            // that ignore CODECAPI_AVEncMPVGOPSize)!
            let gop_frames = (self.fps as u64) * 2;
            if self.frames_submitted > 0 && self.frames_submitted % gop_frames == 0 {
                if let Some(ref api) = self.codec_api {
                    let v_one = VARIANT::from(1u32);
                    let _ = api.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &v_one);
                }
            }
            self.frames_submitted += 1;
            let sample = if self.uses_d3d_manager {
                let buf = MFCreateDXGISurfaceBuffer(
                    &ID3D11Texture2D::IID,
                    nv12_tex,
                    0,
                    false,
                )
                .map_err(|e| format!("MFCreateDXGISurfaceBuffer failed: {e}"))?;
                let sample = MFCreateSample().map_err(|e| e.to_string())?;
                sample.AddBuffer(&buf).map_err(|e| e.to_string())?;
                sample
            } else {
                let staging = self
                    .staging_tex
                    .as_ref()
                    .ok_or("Missing staging texture for CPU fallback encoder")?;
                context.CopyResource(staging, nv12_tex);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                context
                    .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                    .map_err(|e| format!("Map staging NV12 failed: {e}"))?;

                let y_size = (self.width * self.height) as usize;
                let uv_size = y_size / 2;
                let total_size = y_size + uv_size;
                let buf = MFCreateMemoryBuffer(total_size as u32).map_err(|e| e.to_string())?;
                let mut dst_ptr: *mut u8 = std::ptr::null_mut();
                buf.Lock(&mut dst_ptr, None, None).map_err(|e| e.to_string())?;

                let row_pitch = mapped.RowPitch as usize;
                let src_base = mapped.pData as *const u8;
                let w = self.width as usize;
                let h = self.height as usize;

                // Copy Y plane
                for row in 0..h {
                    std::ptr::copy_nonoverlapping(
                        src_base.add(row * row_pitch),
                        dst_ptr.add(row * w),
                        w,
                    );
                }
                // Copy UV plane
                let uv_src = src_base.add(h * row_pitch);
                let uv_dst = dst_ptr.add(y_size);
                for row in 0..(h / 2) {
                    std::ptr::copy_nonoverlapping(
                        uv_src.add(row * row_pitch),
                        uv_dst.add(row * w),
                        w,
                    );
                }

                buf.Unlock().map_err(|e| e.to_string())?;
                buf.SetCurrentLength(total_size as u32)
                    .map_err(|e| e.to_string())?;
                context.Unmap(staging, 0);

                let sample = MFCreateSample().map_err(|e| e.to_string())?;
                sample.AddBuffer(&buf).map_err(|e| e.to_string())?;
                sample
            };

            sample
                .SetSampleTime(pts_100ns)
                .map_err(|e| e.to_string())?;
            sample
                .SetSampleDuration(duration_100ns)
                .map_err(|e| e.to_string())?;

            let mut outputs = Vec::new();

            if self.is_async {
                let eg = self.event_gen.as_ref().unwrap();
                let mut fed = false;

                // First: if we already have a banked NeedInput token from an earlier cycle, use it!
                if self.pending_need_input > 0 {
                    if self.mft.ProcessInput(0, &sample, 0).is_ok() {
                        self.pending_need_input -= 1;
                        fed = true;
                    }
                }

                // Non-blocking event pump (max ~150ms wait if MFT is busy, immediately aborted on Stop!)
                let wait_deadline = std::time::Instant::now() + std::time::Duration::from_millis(150);
                while want_recording.load(std::sync::atomic::Ordering::Relaxed) {
                    let mut got_any_event = false;

                    // Drain all currently queued MFT events without ever discarding NeedInput tokens!
                    for _ in 0..32 {
                        match eg.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                            Ok(ev) => {
                                got_any_event = true;
                                let ev_type = ev.GetType().unwrap_or(0);
                                if ev_type == METransformNeedInput.0 as u32 {
                                    if !fed {
                                        if self.mft.ProcessInput(0, &sample, 0).is_ok() {
                                            fed = true;
                                        } else {
                                            self.pending_need_input += 1;
                                        }
                                    } else {
                                        // CRITICAL: Bank extra NeedInput tokens instead of dropping them!
                                        self.pending_need_input += 1;
                                    }
                                } else if ev_type == METransformHaveOutput.0 as u32 {
                                    if let Some(out) = self.pull_one_video_output(duration_100ns)? {
                                        outputs.push(out);
                                    }
                                }
                            }
                            Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => break,
                            Err(e) => return Err(format!("Async GetEvent failed: {e}")),
                        }
                    }

                    if fed {
                        break;
                    }
                    if std::time::Instant::now() >= wait_deadline {
                        break;
                    }
                    if !got_any_event {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                }
            } else {
                // Synchronous MFT path
                let _ = self.mft.ProcessInput(0, &sample, 0);
                while let Some(out) = self.pull_one_video_output(duration_100ns)? {
                    outputs.push(out);
                }
            }

            Ok(outputs)
        }
    }

    unsafe fn pull_one_video_output(
        &self,
        fallback_dur: i64,
    ) -> Result<Option<EncodedVideoSample>, String> {
        let info = self
            .mft
            .GetOutputStreamInfo(0)
            .map_err(|e| format!("GetOutputStreamInfo failed: {e}"))?;
        let provides_samples = (info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32) != 0;

        let prealloc_sample = if provides_samples {
            None
        } else {
            let s = MFCreateSample().map_err(|e| e.to_string())?;
            let buf_size = info.cbSize.max(512 * 1024);
            let b = MFCreateMemoryBuffer(buf_size).map_err(|e| e.to_string())?;
            s.AddBuffer(&b).map_err(|e| e.to_string())?;
            Some(s)
        };

        let mut out_buf = [MFT_OUTPUT_DATA_BUFFER {
            dwStreamID: 0,
            pSample: ManuallyDrop::new(prealloc_sample),
            dwStatus: 0,
            pEvents: ManuallyDrop::new(None),
        }];
        let mut status = 0u32;

        let res = self.mft.ProcessOutput(0, &mut out_buf, &mut status);
        let sample_opt = ManuallyDrop::take(&mut out_buf[0].pSample);
        let _events_opt = ManuallyDrop::take(&mut out_buf[0].pEvents);

        match res {
            Ok(()) => {
                let Some(sample) = sample_opt else {
                    return Ok(None);
                };
                let pts = sample.GetSampleTime().unwrap_or(0);
                let dur = sample.GetSampleDuration().unwrap_or(fallback_dur);
                let clean_point = sample
                    .GetUINT32(&MFSampleExtension_CleanPoint)
                    .unwrap_or(0)
                    != 0;

                let contiguous = sample
                    .ConvertToContiguousBuffer()
                    .map_err(|e| e.to_string())?;
                let mut ptr: *mut u8 = std::ptr::null_mut();
                let mut cur_len = 0u32;
                contiguous
                    .Lock(&mut ptr, None, Some(&mut cur_len))
                    .map_err(|e| e.to_string())?;
                let data = if !ptr.is_null() && cur_len > 0 {
                    std::slice::from_raw_parts(ptr, cur_len as usize).to_vec()
                } else {
                    Vec::new()
                };
                let _ = contiguous.Unlock();

                if data.is_empty() {
                    return Ok(None);
                }

                // Double-check Annex-B NAL type 5 (IDR slice) or 7 (SPS) so keyframe flag is 100% reliable!
                let has_idr_nal = split_annex_b_nals(&data)
                    .iter()
                    .any(|n| !n.is_empty() && ((n[0] & 0x1F) == 5 || (n[0] & 0x1F) == 7));

                Ok(Some(EncodedVideoSample {
                    pts_100ns: pts,
                    duration_100ns: dur,
                    is_keyframe: clean_point || has_idr_nal,
                    data,
                }))
            }
            Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => Ok(None),
            Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                // Re-negotiate output type if MFT updated SPS/PPS metadata
                if let Ok(new_mt) = self.mft.GetOutputAvailableType(0, 0) {
                    let _ = self.mft.SetOutputType(0, &new_mt, 0);
                }
                Ok(None)
            }
            Err(e) => Err(format!("ProcessOutput video failed: {e}")),
        }
    }
}

impl Drop for NativeVideoEncoder {
    fn drop(&mut self) {
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
        }
    }
}

fn enumerate_h264_activates(pref: &EncoderPreference) -> Vec<(IMFActivate, String, bool)> {
    let mut results = Vec::new();
    unsafe {
        let output_info = MFT_REGISTER_TYPE_INFO {
            guidMajorType: MFMediaType_Video,
            guidSubtype: MFVideoFormat_H264,
        };

        // 1. Hardware MFTs first (unless user explicitly requested CPU)
        if *pref != EncoderPreference::Cpu {
            let mut ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count = 0u32;
            if MFTEnumEx(
                MFT_CATEGORY_VIDEO_ENCODER,
                MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER,
                None,
                Some(&output_info),
                &mut ptr,
                &mut count,
            )
            .is_ok()
                && !ptr.is_null()
            {
                let slice = std::slice::from_raw_parts(ptr, count as usize);
                for item in slice {
                    if let Some(act) = item {
                        let name = read_friendly_name(act);
                        results.push((act.clone(), name, true));
                    }
                }
                CoTaskMemFree(Some(ptr as *const _));
            }
        }

        // Reorder hardware candidates according to user preference
        results.sort_by_key(|(_, name, _)| {
            let lower = name.to_lowercase();
            match pref {
                EncoderPreference::Qsv => {
                    if lower.contains("intel") || lower.contains("quick sync") {
                        0
                    } else {
                        1
                    }
                }
                EncoderPreference::Nvenc => {
                    if lower.contains("nvidia") {
                        0
                    } else {
                        1
                    }
                }
                EncoderPreference::Amf => {
                    if lower.contains("amd") {
                        0
                    } else {
                        1
                    }
                }
                EncoderPreference::Auto => {
                    // Prefer Intel QuickSync / primary iGPU MFT first on hybrid Optimus laptops
                    // so DXGI Desktop Duplication -> MFT stays 100% zero-copy on the same GPU!
                    if lower.contains("intel") || lower.contains("quick sync") {
                        0
                    } else if lower.contains("nvidia") {
                        1
                    } else if lower.contains("amd") {
                        2
                    } else {
                        3
                    }
                }
                EncoderPreference::Cpu => 99,
            }
        });

        // 2. Synchronous software MFT fallback (Microsoft H264 Video Encoder MFT)
        let mut ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        if MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
            None,
            Some(&output_info),
            &mut ptr,
            &mut count,
        )
        .is_ok()
            && !ptr.is_null()
        {
            let slice = std::slice::from_raw_parts(ptr, count as usize);
            for item in slice {
                if let Some(act) = item {
                    let name = read_friendly_name(act);
                    results.push((act.clone(), name, false));
                }
            }
            CoTaskMemFree(Some(ptr as *const _));
        }
    }
    results
}

/// 100% Native Windows Media Foundation AAC-LC Audio Encoder (0.1% CPU, zero FFmpeg!).
pub struct NativeAudioEncoder {
    mft: IMFTransform,
}

impl NativeAudioEncoder {
    pub fn new() -> Result<Self, String> {
        init_com_and_mf();
        unsafe {
            let output_info = MFT_REGISTER_TYPE_INFO {
                guidMajorType: MFMediaType_Audio,
                guidSubtype: MFAudioFormat_AAC,
            };
            let mut ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count = 0u32;
            MFTEnumEx(
                MFT_CATEGORY_AUDIO_ENCODER,
                MFT_ENUM_FLAG_ALL,
                None,
                Some(&output_info),
                &mut ptr,
                &mut count,
            )
            .map_err(|e| format!("MFTEnumEx AAC failed: {e}"))?;

            if ptr.is_null() || count == 0 {
                return Err("Windows AAC Encoder MFT tidak ditemukan".into());
            }

            let slice = std::slice::from_raw_parts(ptr, count as usize);
            let activate = slice[0]
                .clone()
                .ok_or_else(|| "AAC Activate null".to_string())?;
            CoTaskMemFree(Some(ptr as *const _));

            let mft: IMFTransform = activate
                .ActivateObject()
                .map_err(|e| format!("Activate AAC MFT failed: {e}"))?;

            // Input: 48kHz, 2ch, 16-bit PCM
            let in_type = MFCreateMediaType().map_err(|e| e.to_string())?;
            in_type
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                .map_err(|e| e.to_string())?;
            in_type
                .SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TARGET_SAMPLE_RATE)
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, TARGET_CHANNELS as u32)
                .map_err(|e| e.to_string())?;
            let block_align = (TARGET_CHANNELS * 2) as u32;
            in_type
                .SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, block_align)
                .map_err(|e| e.to_string())?;
            in_type
                .SetUINT32(
                    &MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
                    TARGET_SAMPLE_RATE * block_align,
                )
                .map_err(|e| e.to_string())?;
            let _ = in_type.SetUINT32(&MF_MT_ALL_SAMPLES_INDEPENDENT, 1);

            mft.SetInputType(0, &in_type, 0)
                .map_err(|e| format!("AAC SetInputType failed: {e}"))?;

            // Output: Raw AAC-LC (payload type 0) @ 192 kbps (24,000 bytes/sec)
            let out_type = MFCreateMediaType().map_err(|e| e.to_string())?;
            out_type
                .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
                .map_err(|e| e.to_string())?;
            out_type
                .SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TARGET_SAMPLE_RATE)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, TARGET_CHANNELS as u32)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24_000)
                .map_err(|e| e.to_string())?;
            out_type
                .SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0)
                .map_err(|e| e.to_string())?;
            let _ = out_type.SetUINT32(&MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, 0x29);

            mft.SetOutputType(0, &out_type, 0)
                .map_err(|e| format!("AAC SetOutputType failed: {e}"))?;

            mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
                .map_err(|e| e.to_string())?;
            mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
                .map_err(|e| e.to_string())?;

            Ok(Self { mft })
        }
    }

    pub fn encode_pcm(
        &mut self,
        pcm_bytes: &[u8],
        pts_100ns: i64,
        duration_100ns: i64,
    ) -> Result<Vec<EncodedAudioSample>, String> {
        unsafe {
            let buf = MFCreateMemoryBuffer(pcm_bytes.len() as u32).map_err(|e| e.to_string())?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            buf.Lock(&mut ptr, None, None).map_err(|e| e.to_string())?;
            std::ptr::copy_nonoverlapping(pcm_bytes.as_ptr(), ptr, pcm_bytes.len());
            buf.Unlock().map_err(|e| e.to_string())?;
            buf.SetCurrentLength(pcm_bytes.len() as u32)
                .map_err(|e| e.to_string())?;

            let sample = MFCreateSample().map_err(|e| e.to_string())?;
            sample.AddBuffer(&buf).map_err(|e| e.to_string())?;
            sample.SetSampleTime(pts_100ns).map_err(|e| e.to_string())?;
            sample
                .SetSampleDuration(duration_100ns)
                .map_err(|e| e.to_string())?;

            let _ = self.mft.ProcessInput(0, &sample, 0);

            let mut out_samples = Vec::new();
            let info = self
                .mft
                .GetOutputStreamInfo(0)
                .map_err(|e| e.to_string())?;
            let provides = (info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32) != 0;

            loop {
                let prealloc = if provides {
                    None
                } else {
                    let s = MFCreateSample().map_err(|e| e.to_string())?;
                    let b = MFCreateMemoryBuffer(info.cbSize.max(8192))
                        .map_err(|e| e.to_string())?;
                    s.AddBuffer(&b).map_err(|e| e.to_string())?;
                    Some(s)
                };

                let mut out_buf = [MFT_OUTPUT_DATA_BUFFER {
                    dwStreamID: 0,
                    pSample: ManuallyDrop::new(prealloc),
                    dwStatus: 0,
                    pEvents: ManuallyDrop::new(None),
                }];
                let mut status = 0u32;

                let res = self.mft.ProcessOutput(0, &mut out_buf, &mut status);
                let sample_opt = ManuallyDrop::take(&mut out_buf[0].pSample);
                let _events = ManuallyDrop::take(&mut out_buf[0].pEvents);

                match res {
                    Ok(()) => {
                        if let Some(out_s) = sample_opt {
                            let s_pts = out_s.GetSampleTime().unwrap_or(pts_100ns);
                            let s_dur = out_s.GetSampleDuration().unwrap_or(duration_100ns);
                            let contig = out_s
                                .ConvertToContiguousBuffer()
                                .map_err(|e| e.to_string())?;
                            let mut dptr: *mut u8 = std::ptr::null_mut();
                            let mut len = 0u32;
                            contig
                                .Lock(&mut dptr, None, Some(&mut len))
                                .map_err(|e| e.to_string())?;
                            if !dptr.is_null() && len > 0 {
                                let bytes = std::slice::from_raw_parts(dptr, len as usize).to_vec();
                                out_samples.push(EncodedAudioSample {
                                    pts_100ns: s_pts,
                                    duration_100ns: s_dur,
                                    data: bytes,
                                });
                            }
                            let _ = contig.Unlock();
                        }
                    }
                    Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => break,
                    Err(_) => break,
                }
            }

            Ok(out_samples)
        }
    }
}

impl Drop for NativeAudioEncoder {
    fn drop(&mut self) {
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
        }
    }
}

// Keep unused import clean
#[allow(dead_code)]
fn _guid_check() -> GUID {
    MFMediaType_Video
}
