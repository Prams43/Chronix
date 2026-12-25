use parking_lot::Mutex;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::core::GUID;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, EDataFlow, IAudioCaptureClient, IAudioClient, IAudioRenderClient,
    IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
    WAVE_FORMAT_PCM,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
};

pub const TARGET_SAMPLE_RATE: u32 = 48_000;
pub const TARGET_CHANNELS: usize = 2;
/// 1024 stereo frames = 21.333ms (exact AAC-LC frame size!)
pub const AAC_FRAME_SAMPLES: usize = 1024;
/// Ultra-tight 40ms queue cap (~2 AAC frames) so WASAPI audio stays razor-synced with video!
const MAX_QUEUE_SAMPLES: usize = (TARGET_SAMPLE_RATE as usize * 40 / 1000) * TARGET_CHANNELS;

const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 0x0003;
const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: GUID =
    GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

/// 100% Native Windows WASAPI Audio Capture (OBS-grade polling loopback + silent keep-alive + auto-reconnect).
///
/// Immune to `cpal` 0.15 WASAPI event-callback freezes, Realtek silent endpoint suspension,
/// headset plug/unplug switches, and Valorant audio session resets!
pub struct NativeAudioCapture {
    sys_queue: Arc<Mutex<VecDeque<f32>>>,
    mic_queue: Arc<Mutex<VecDeque<f32>>>,
    capture_system: bool,
    capture_mic: bool,
    system_volume: f32,
    mic_volume: f32,
    stop_flag: Arc<AtomicBool>,
    sys_thread: Option<JoinHandle<()>>,
    mic_thread: Option<JoinHandle<()>>,
}

impl NativeAudioCapture {
    pub fn start(
        capture_system: bool,
        capture_mic: bool,
        system_volume: f32,
        mic_volume: f32,
    ) -> Self {
        let sys_queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(
            MAX_QUEUE_SAMPLES * 2,
        )));
        let mic_queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(
            MAX_QUEUE_SAMPLES * 2,
        )));
        let stop_flag = Arc::new(AtomicBool::new(false));

        let sys_thread = if capture_system {
            let q = sys_queue.clone();
            let stop = stop_flag.clone();
            Some(thread::spawn(move || {
                run_wasapi_capture_loop(eRender, true, q, stop);
            }))
        } else {
            None
        };

        let mic_thread = if capture_mic {
            let q = mic_queue.clone();
            let stop = stop_flag.clone();
            Some(thread::spawn(move || {
                run_wasapi_capture_loop(eCapture, false, q, stop);
            }))
        } else {
            None
        };

        Self {
            sys_queue,
            mic_queue,
            capture_system,
            capture_mic,
            system_volume,
            mic_volume,
            stop_flag,
            sys_thread,
            mic_thread,
        }
    }

    pub fn flush(&self) {
        self.sys_queue.lock().clear();
        self.mic_queue.lock().clear();
    }

    /// Pop exactly `frame_count` stereo frames (mixed desktop + mic, padded with silence when idle)
    /// as interleaved `i16` PCM bytes ready for Media Foundation AAC encoder.
    pub fn pop_pcm_i16_bytes(&self, frame_count: usize, out: &mut Vec<u8>) {
        let total_samples = frame_count * TARGET_CHANNELS;
        out.clear();
        out.reserve(total_samples * 2);

        let mut sys_q = if self.capture_system {
            Some(self.sys_queue.lock())
        } else {
            None
        };
        let mut mic_q = if self.capture_mic {
            Some(self.mic_queue.lock())
        } else {
            None
        };

        for _ in 0..total_samples {
            let s = sys_q.as_mut().and_then(|q| q.pop_front()).unwrap_or(0.0);
            let m = mic_q.as_mut().and_then(|q| q.pop_front()).unwrap_or(0.0);
            let mixed = (s * self.system_volume + m * self.mic_volume).clamp(-1.0, 1.0);
            let pcm = (mixed * 32767.0) as i16;
            out.extend_from_slice(&pcm.to_le_bytes());
        }
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(h) = self.sys_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.mic_thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for NativeAudioCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

fn get_device_id(device: &IMMDevice) -> Option<String> {
    unsafe {
        let pwstr = device.GetId().ok()?;
        let s = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0 as *const _));
        s
    }
}

#[derive(Clone, Copy)]
enum WasapiSampleKind {
    Float32,
    Int16,
    Int32,
}

struct FormatInfo {
    sample_rate: u32,
    channels: usize,
    kind: WasapiSampleKind,
}

unsafe fn parse_wave_format(fmt_ptr: *const WAVEFORMATEX) -> FormatInfo {
    let wf = &*fmt_ptr;
    let tag = wf.wFormatTag;
    let bits = wf.wBitsPerSample;
    let channels = wf.nChannels.max(1) as usize;
    let sample_rate = wf.nSamplesPerSec.max(8000);

    let is_float = if tag == WAVE_FORMAT_IEEE_FLOAT_TAG {
        true
    } else if tag == WAVE_FORMAT_EXTENSIBLE_TAG {
        let ext = fmt_ptr as *const WAVEFORMATEXTENSIBLE;
        let sub = std::ptr::addr_of!((*ext).SubFormat).read_unaligned();
        sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
    } else {
        false
    };

    let kind = if is_float && bits == 32 {
        WasapiSampleKind::Float32
    } else if tag as u32 == WAVE_FORMAT_PCM && bits == 16 {
        WasapiSampleKind::Int16
    } else if bits == 16 {
        WasapiSampleKind::Int16
    } else if bits == 32 {
        WasapiSampleKind::Int32
    } else {
        WasapiSampleKind::Float32
    };

    FormatInfo {
        sample_rate,
        channels,
        kind,
    }
}

/// Self-healing native WASAPI polling capture loop.
/// Automatically recovers from `AUDCLNT_E_DEVICE_INVALIDATED`, headset switches, and Realtek idle sleep!
fn run_wasapi_capture_loop(
    data_flow: EDataFlow,
    is_loopback: bool,
    queue: Arc<Mutex<VecDeque<f32>>>,
    stop_flag: Arc<AtomicBool>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

        while !stop_flag.load(Ordering::Relaxed) {
            let Ok(enumerator) =
                CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                thread::sleep(Duration::from_millis(500));
                continue;
            };

            let Ok(device) = enumerator.GetDefaultAudioEndpoint(data_flow, eConsole) else {
                thread::sleep(Duration::from_millis(500));
                continue;
            };
            let current_id = get_device_id(&device);

            let Ok(audio_client) = device.Activate::<IAudioClient>(CLSCTX_ALL, None) else {
                thread::sleep(Duration::from_millis(500));
                continue;
            };

            let Ok(mix_fmt_ptr) = audio_client.GetMixFormat() else {
                thread::sleep(Duration::from_millis(500));
                continue;
            };

            let fmt_info = parse_wave_format(mix_fmt_ptr);
            let stream_flags = if is_loopback {
                AUDCLNT_STREAMFLAGS_LOOPBACK
            } else {
                0
            };

            // 100ms shared-mode ring buffer (1_000_000 in 100ns units)
            let init_res = audio_client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                stream_flags,
                1_000_000,
                0,
                mix_fmt_ptr,
                None,
            );

            // OBS trick for loopback: open a silent playback client on the same output device so
            // Windows/Realtek NEVER suspends loopback delivery during quiet moments between rounds!
            let silent_keepalive: Option<IAudioClient> = if is_loopback && init_res.is_ok() {
                start_silent_keepalive(&device, mix_fmt_ptr)
            } else {
                None
            };

            CoTaskMemFree(Some(mix_fmt_ptr as *const _));

            if init_res.is_err() {
                thread::sleep(Duration::from_millis(500));
                continue;
            }

            let Ok(capture_client) = audio_client.GetService::<IAudioCaptureClient>() else {
                thread::sleep(Duration::from_millis(500));
                continue;
            };

            if audio_client.Start().is_err() {
                thread::sleep(Duration::from_millis(500));
                continue;
            }

            let mut f32_scratch: Vec<f32> = Vec::with_capacity(4096);
            let mut last_device_check = Instant::now();

            while !stop_flag.load(Ordering::Relaxed) {
                // Every 1.2s check if user switched Windows default output/input device (e.g. plugged headset!)
                if last_device_check.elapsed() >= Duration::from_millis(1200) {
                    last_device_check = Instant::now();
                    if let Ok(new_dev) = enumerator.GetDefaultAudioEndpoint(data_flow, eConsole) {
                        let new_id = get_device_id(&new_dev);
                        if new_id != current_id {
                            break; // Re-open cleanly on the new default device!
                        }
                    }
                }

                // Drain all queued WASAPI packets
                let mut stream_broken = false;
                loop {
                    let pkt_frames = match capture_client.GetNextPacketSize() {
                        Ok(n) => n,
                        Err(_) => {
                            stream_broken = true;
                            break;
                        }
                    };
                    if pkt_frames == 0 {
                        break;
                    }

                    let mut data_ptr: *mut u8 = std::ptr::null_mut();
                    let mut num_frames = 0u32;
                    let mut flags = 0u32;

                    if capture_client
                        .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                        .is_err()
                    {
                        stream_broken = true;
                        break;
                    }

                    if num_frames > 0 {
                        let is_silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0
                            || data_ptr.is_null();
                        let total_samples = (num_frames as usize) * fmt_info.channels;
                        f32_scratch.clear();
                        f32_scratch.reserve(total_samples);

                        if is_silent {
                            f32_scratch.resize(total_samples, 0.0);
                        } else {
                            match fmt_info.kind {
                                WasapiSampleKind::Float32 => {
                                    let slice = std::slice::from_raw_parts(
                                        data_ptr as *const f32,
                                        total_samples,
                                    );
                                    f32_scratch.extend_from_slice(slice);
                                }
                                WasapiSampleKind::Int16 => {
                                    let slice = std::slice::from_raw_parts(
                                        data_ptr as *const i16,
                                        total_samples,
                                    );
                                    f32_scratch.extend(slice.iter().map(|&s| s as f32 / 32768.0));
                                }
                                WasapiSampleKind::Int32 => {
                                    let slice = std::slice::from_raw_parts(
                                        data_ptr as *const i32,
                                        total_samples,
                                    );
                                    f32_scratch
                                        .extend(slice.iter().map(|&s| s as f32 / 2147483648.0));
                                }
                            }
                        }

                        push_interleaved_resampled(
                            &queue,
                            &f32_scratch,
                            fmt_info.sample_rate,
                            fmt_info.channels,
                        );
                    }

                    if capture_client.ReleaseBuffer(num_frames).is_err() {
                        stream_broken = true;
                        break;
                    }
                }

                if stream_broken {
                    break; // Instantly reconnect on next outer loop iteration!
                }

                thread::sleep(Duration::from_millis(6));
            }

            let _ = audio_client.Stop();
            if let Some(ka) = silent_keepalive {
                let _ = ka.Stop();
            }

            if !stop_flag.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(150));
            }
        }
    }
}

/// OBS-style silent playback client: submits one silent buffer and keeps the render engine awake
/// so WASAPI loopback delivers uninterrupted frames even across Valorant round pauses!
unsafe fn start_silent_keepalive(
    device: &IMMDevice,
    mix_fmt_ptr: *const WAVEFORMATEX,
) -> Option<IAudioClient> {
    let client = device.Activate::<IAudioClient>(CLSCTX_ALL, None).ok()?;
    client
        .Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1_000_000, 0, mix_fmt_ptr, None)
        .ok()?;
    let buf_frames = client.GetBufferSize().ok()?;
    let render = client.GetService::<IAudioRenderClient>().ok()?;
    let _ptr = render.GetBuffer(buf_frames).ok()?;
    let _ = render.ReleaseBuffer(buf_frames, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32);
    client.Start().ok()?;
    Some(client)
}

fn push_interleaved_resampled(
    queue: &Arc<Mutex<VecDeque<f32>>>,
    input: &[f32],
    src_rate: u32,
    src_channels: usize,
) {
    if input.is_empty() || src_channels == 0 {
        return;
    }

    let src_frames = input.len() / src_channels;
    if src_frames == 0 {
        return;
    }

    let mut q = queue.lock();
    if src_rate == TARGET_SAMPLE_RATE {
        for frame in 0..src_frames {
            let base = frame * src_channels;
            let left = input[base];
            let right = if src_channels >= 2 {
                input[base + 1]
            } else {
                left
            };
            q.push_back(left);
            q.push_back(right);
        }
    } else {
        let ratio = src_rate as f64 / TARGET_SAMPLE_RATE as f64;
        let out_frames = ((src_frames as f64) / ratio).round().max(1.0) as usize;
        for out_i in 0..out_frames {
            let src_pos = (out_i as f64) * ratio;
            let idx0 = (src_pos.floor() as usize).min(src_frames - 1);
            let idx1 = (idx0 + 1).min(src_frames - 1);
            let frac = (src_pos - idx0 as f64) as f32;

            let l0 = input[idx0 * src_channels];
            let l1 = input[idx1 * src_channels];
            let r0 = if src_channels >= 2 {
                input[idx0 * src_channels + 1]
            } else {
                l0
            };
            let r1 = if src_channels >= 2 {
                input[idx1 * src_channels + 1]
            } else {
                l1
            };

            q.push_back(l0 + (l1 - l0) * frac);
            q.push_back(r0 + (r1 - r0) * frac);
        }
    }

    while q.len() > MAX_QUEUE_SAMPLES {
        q.pop_front();
    }
}

/// Play a clean, modern two-tone notification chime directly via Native Windows WASAPI Render.
///
/// Unlike `kernel32::Beep()`, this outputs through Chronix's own audio stream on the active
/// default playback device (headset, USB DAC, Bluetooth, NVIDIA Broadcast, speakers), works even
/// when Windows "System Sounds" is muted, and works in 0-MB Gaming Mode (System Tray).
pub fn play_chime_wasapi(success: bool) -> Result<(), String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

        let enumerator =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("GetDefaultAudioEndpoint failed: {e}"))?;
        let client = device
            .Activate::<IAudioClient>(CLSCTX_ALL, None)
            .map_err(|e| format!("Activate IAudioClient failed: {e}"))?;
        let mix_fmt_ptr = client
            .GetMixFormat()
            .map_err(|e| format!("GetMixFormat failed: {e}"))?;
        let fmt_info = parse_wave_format(mix_fmt_ptr);

        // Request a 350ms shared-mode render buffer so the entire chime fits in one zero-glitch write
        let init_res = client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            0,
            3_500_000,
            0,
            mix_fmt_ptr,
            None,
        );
        CoTaskMemFree(Some(mix_fmt_ptr as *const _));
        init_res.map_err(|e| format!("WASAPI chime Initialize failed: {e}"))?;

        let buf_frames = client
            .GetBufferSize()
            .map_err(|e| format!("GetBufferSize failed: {e}"))? as usize;
        let render = client
            .GetService::<IAudioRenderClient>()
            .map_err(|e| format!("GetService IAudioRenderClient failed: {e}"))?;

        let sr = fmt_info.sample_rate as f32;
        let total_sec = if success { 0.24_f32 } else { 0.26_f32 };
        let total_frames = ((sr * total_sec) as usize).min(buf_frames);
        if total_frames == 0 {
            return Ok(());
        }

        // Synthesize crisp glass-marimba chime (no harsh square-wave clicks!)
        let mut mono = vec![0.0_f32; total_frames];
        if success {
            // Note 1: A5 (880 Hz) at 0..105ms, Note 2: D6 (1174.66 Hz) at 75..235ms
            synth_tone(&mut mono, sr, 0.0, 0.11, 880.0, 0.30);
            synth_tone(&mut mono, sr, 0.075, 0.16, 1174.66, 0.34);
        } else {
            // Gentle low error cue: E4 (329.63 Hz) -> C4 (261.63 Hz)
            synth_tone(&mut mono, sr, 0.0, 0.11, 329.63, 0.30);
            synth_tone(&mut mono, sr, 0.11, 0.14, 261.63, 0.30);
        }

        let ptr = render
            .GetBuffer(total_frames as u32)
            .map_err(|e| format!("Render GetBuffer failed: {e}"))?;

        let ch = fmt_info.channels;
        match fmt_info.kind {
            WasapiSampleKind::Float32 => {
                let out = std::slice::from_raw_parts_mut(ptr as *mut f32, total_frames * ch);
                for (i, &val) in mono.iter().enumerate() {
                    let v = val.clamp(-0.95, 0.95);
                    for c in 0..ch {
                        out[i * ch + c] = v;
                    }
                }
            }
            WasapiSampleKind::Int16 => {
                let out = std::slice::from_raw_parts_mut(ptr as *mut i16, total_frames * ch);
                for (i, &val) in mono.iter().enumerate() {
                    let v = (val.clamp(-0.95, 0.95) * 32767.0) as i16;
                    for c in 0..ch {
                        out[i * ch + c] = v;
                    }
                }
            }
            WasapiSampleKind::Int32 => {
                let out = std::slice::from_raw_parts_mut(ptr as *mut i32, total_frames * ch);
                for (i, &val) in mono.iter().enumerate() {
                    let v = (val.clamp(-0.95, 0.95) * 2147483647.0) as i32;
                    for c in 0..ch {
                        out[i * ch + c] = v;
                    }
                }
            }
        }

        render
            .ReleaseBuffer(total_frames as u32, 0)
            .map_err(|e| format!("Render ReleaseBuffer failed: {e}"))?;
        client
            .Start()
            .map_err(|e| format!("Render Start failed: {e}"))?;

        // Wait cleanly until the chime finishes playing out of the audio endpoint
        let wait_ms = ((total_frames as f64 / fmt_info.sample_rate as f64) * 1000.0) as u64 + 65;
        thread::sleep(Duration::from_millis(wait_ms));
        let _ = client.Stop();
        Ok(())
    }
}

fn synth_tone(buf: &mut [f32], sample_rate: f32, start_sec: f32, dur_sec: f32, freq_hz: f32, gain: f32) {
    let start_i = (start_sec * sample_rate) as usize;
    let len = (dur_sec * sample_rate) as usize;
    let two_pi = std::f32::consts::TAU;
    let attack_samples = (0.006 * sample_rate).max(1.0);

    for k in 0..len {
        let idx = start_i + k;
        if idx >= buf.len() {
            break;
        }
        let t = k as f32 / sample_rate;
        let norm = k as f32 / (len.max(1) as f32);
        let attack = (k as f32 / attack_samples).min(1.0);
        let decay = (-4.2 * norm).exp();
        let fade_out = if norm > 0.88 { (1.0 - norm) / 0.12 } else { 1.0 };
        // Fundamental + subtle 2nd harmonic so it reads clearly on laptop speakers and headsets alike
        let wave = (two_pi * freq_hz * t).sin() + 0.18 * (two_pi * freq_hz * 2.0 * t).sin();
        buf[idx] += wave * gain * attack * decay * fade_out;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn live_native_wasapi_loopback_test() {
        let mut cap = NativeAudioCapture::start(true, false, 1.0, 1.0);
        #[cfg(target_os = "windows")]
        {
            #[link(name = "user32")]
            extern "system" {
                fn MessageBeep(utype: u32) -> i32;
            }
            thread::sleep(Duration::from_millis(250));
            unsafe {
                MessageBeep(0);
            }
        }
        let mut max_amp: i16 = 0;
        let mut buf = Vec::new();
        for _ in 0..50 {
            thread::sleep(Duration::from_millis(20));
            cap.pop_pcm_i16_bytes(AAC_FRAME_SAMPLES, &mut buf);
            for chunk in buf.chunks_exact(2) {
                let s = i16::from_le_bytes([chunk[0], chunk[1]]).saturating_abs();
                if s > max_amp {
                    max_amp = s;
                }
            }
        }
        println!("NATIVE WASAPI MAX PCM AMPLITUDE: {max_amp}");
        assert!(max_amp > 500, "Expected non-silent WASAPI loopback capture");
        cap.stop();
    }

    #[test]
    #[ignore]
    fn live_wasapi_chime_test() {
        play_chime_wasapi(true).expect("WASAPI save chime should play cleanly");
    }
}
