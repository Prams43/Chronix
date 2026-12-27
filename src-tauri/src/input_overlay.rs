//! 100% Native Windows Keyboard & Raw Mouse Input Tracker for Chronix Input Overlay.
//!
//! Architecture (100% Vanguard-safe, zero hooks, zero DLL injection):
//! - Uses `RegisterRawInputDevices` (`RIDEV_INPUTSINK`) on a hidden `HWND_MESSAGE` window to capture
//!   true relative mouse deltas (`lLastX`, `lLastY`) and scroll wheel ticks even inside cursor-locked
//!   fullscreen FPS games (VALORANT, Point Blank, CS2).
//! - Uses `GetAsyncKeyState` at 60 Hz for instantaneous keyboard & mouse button states across both
//!   standard and Administrator games.
//! - Automatically sleeps at 0% CPU whenever both the live overlay window and the settings preview
//!   tab are inactive.

use parking_lot::Mutex;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Compact 60 Hz input snapshot emitted to the overlay window and live preview.
#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InputOverlayState {
    /// Bitmask of 27 FPS keyboard keys (see `TRACKED_KEYS`).
    pub keys_mask: u32,
    /// Bitmask of mouse buttons: 0=LMB, 1=RMB, 2=MMB, 3=Mouse4, 4=Mouse5.
    pub mouse_mask: u8,
    /// Smoothed normalized mouse movement X in -1.0 ..= 1.0 (for live aim radar).
    pub mouse_x: f32,
    /// Smoothed normalized mouse movement Y in -1.0 ..= 1.0 (for live aim radar).
    pub mouse_y: f32,
    /// Scroll wheel pulse: +1 = Up, -1 = Down, 0 = Idle.
    pub scroll: i8,
}

/// Ordered Virtual-Key codes matching bits 0..26 of `keys_mask`.
pub const TRACKED_KEYS: [i32; 27] = [
    0xC0, // 0: `~
    0x31, // 1: 1
    0x32, // 2: 2
    0x33, // 3: 3
    0x34, // 4: 4
    0x35, // 5: 5
    0x09, // 6: Tab
    0x51, // 7: Q
    0x57, // 8: W
    0x45, // 9: E
    0x52, // 10: R
    0x54, // 11: T
    0x14, // 12: CapsLock
    0x41, // 13: A
    0x53, // 14: S
    0x44, // 15: D
    0x46, // 16: F
    0x47, // 17: G
    0x10, // 18: Shift
    0x5A, // 19: Z
    0x58, // 20: X
    0x43, // 21: C
    0x56, // 22: V
    0x42, // 23: B
    0x11, // 24: Ctrl
    0x12, // 25: Alt
    0x20, // 26: Space
];

const MOUSE_BUTTON_VKS: [i32; 5] = [
    0x01, // 0: LMB
    0x02, // 1: RMB
    0x04, // 2: MMB
    0x05, // 3: Mouse4 (XBUTTON1)
    0x06, // 4: Mouse5 (XBUTTON2)
];

static RAW_DX: AtomicI32 = AtomicI32::new(0);
static RAW_DY: AtomicI32 = AtomicI32::new(0);
static RAW_WHEEL: AtomicI32 = AtomicI32::new(0);

pub struct InputOverlayTracker {
    preview_active: Arc<AtomicBool>,
    recording_active: Arc<AtomicBool>,
    latest_state: Arc<Mutex<InputOverlayState>>,
}

impl InputOverlayTracker {
    pub fn new() -> Self {
        Self {
            preview_active: Arc::new(AtomicBool::new(false)),
            recording_active: Arc::new(AtomicBool::new(false)),
            latest_state: Arc::new(Mutex::new(InputOverlayState {
                keys_mask: 0,
                mouse_mask: 0,
                mouse_x: 0.0,
                mouse_y: 0.0,
                scroll: 0,
            })),
        }
    }

    pub fn set_preview_active(&self, active: bool) {
        self.preview_active.store(active, Ordering::SeqCst);
    }

    pub fn set_recording_active(&self, active: bool) {
        self.recording_active.store(active, Ordering::SeqCst);
    }

    pub fn current_state(&self) -> InputOverlayState {
        *self.latest_state.lock()
    }

    pub fn spawn(&self, app: AppHandle) {
        // 1. Background Raw Input message-only window for cursor-locked FPS mouse movement deltas
        #[cfg(target_os = "windows")]
        thread::spawn(run_raw_mouse_message_loop);

        // 2. Adaptive 60 Hz sampler (sleeps cleanly at 0% CPU when neither recording-overlay nor preview is active)
        let preview_flag = self.preview_active.clone();
        let recording_flag = self.recording_active.clone();
        let latest_arc = self.latest_state.clone();
        thread::spawn(move || {
            let mut smooth_x: f32 = 0.0;
            let mut smooth_y: f32 = 0.0;
            let mut scroll_dir: i8 = 0;
            let mut scroll_until = Instant::now();
            let mut last_emitted = InputOverlayState {
                keys_mask: 0,
                mouse_mask: 0,
                mouse_x: 0.0,
                mouse_y: 0.0,
                scroll: 0,
            };

            loop {
                let rec_open = recording_flag.load(Ordering::Relaxed);
                let preview_open =
                    preview_flag.load(Ordering::Relaxed) && app.get_webview_window("main").is_some();

                if !rec_open && !preview_open {
                    // Drain any accumulated deltas while dormant and sleep cleanly (0% CPU)
                    RAW_DX.swap(0, Ordering::Relaxed);
                    RAW_DY.swap(0, Ordering::Relaxed);
                    RAW_WHEEL.swap(0, Ordering::Relaxed);
                    smooth_x = 0.0;
                    smooth_y = 0.0;
                    scroll_dir = 0;
                    thread::sleep(Duration::from_millis(120));
                    continue;
                }

                let keys_mask = poll_keys_mask();
                let mouse_mask = poll_mouse_mask();

                let dx = RAW_DX.swap(0, Ordering::Relaxed) as f32;
                let dy = RAW_DY.swap(0, Ordering::Relaxed) as f32;
                let wheel = RAW_WHEEL.swap(0, Ordering::Relaxed);

                if wheel > 0 {
                    scroll_dir = 1;
                    scroll_until = Instant::now() + Duration::from_millis(140);
                } else if wheel < 0 {
                    scroll_dir = -1;
                    scroll_until = Instant::now() + Duration::from_millis(140);
                } else if scroll_dir != 0 && Instant::now() >= scroll_until {
                    scroll_dir = 0;
                }

                // Responsive spring-return vector for live aim direction radar
                let target_x = (dx / 26.0).clamp(-1.35, 1.35);
                let target_y = (dy / 26.0).clamp(-1.35, 1.35);
                smooth_x = smooth_x * 0.72 + target_x * 0.58;
                smooth_y = smooth_y * 0.72 + target_y * 0.58;

                // Clamp inside unit circle so the radar dot stays cleanly inside its ring
                let mag = (smooth_x * smooth_x + smooth_y * smooth_y).sqrt();
                if mag > 1.0 {
                    smooth_x /= mag;
                    smooth_y /= mag;
                } else if mag < 0.015 {
                    smooth_x = 0.0;
                    smooth_y = 0.0;
                }

                let state = InputOverlayState {
                    keys_mask,
                    mouse_mask,
                    mouse_x: (smooth_x * 100.0).round() / 100.0,
                    mouse_y: (smooth_y * 100.0).round() / 100.0,
                    scroll: scroll_dir,
                };

                if state != last_emitted {
                    last_emitted = state;
                    *latest_arc.lock() = state;
                    if preview_open {
                        let _ = app.emit_to("main", "input-overlay-state", state);
                    }
                }

                thread::sleep(Duration::from_millis(16));
            }
        });
    }
}

#[cfg(target_os = "windows")]
fn is_vk_down(vk: i32) -> bool {
    unsafe {
        let state = windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(vk);
        (state as u16 & 0x8000) != 0
    }
}

#[cfg(not(target_os = "windows"))]
fn is_vk_down(_vk: i32) -> bool {
    false
}

fn poll_keys_mask() -> u32 {
    let mut mask = 0u32;
    for (idx, &vk) in TRACKED_KEYS.iter().enumerate() {
        if is_vk_down(vk) {
            mask |= 1u32 << idx;
        }
    }
    mask
}

fn poll_mouse_mask() -> u8 {
    let mut mask = 0u8;
    for (idx, &vk) in MOUSE_BUTTON_VKS.iter().enumerate() {
        if is_vk_down(vk) {
            mask |= 1u8 << idx;
        }
    }
    mask
}

#[cfg(target_os = "windows")]
fn run_raw_mouse_message_loop() {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::{
        GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
        RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEMOUSE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        HWND_MESSAGE, MSG, RI_MOUSE_WHEEL, WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT, WNDCLASSW,
    };

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_INPUT {
            let mut raw = RAWINPUT::default();
            let mut size = std::mem::size_of::<RAWINPUT>() as u32;
            let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
            let copied = GetRawInputData(
                HRAWINPUT(lparam.0 as *mut _),
                RID_INPUT,
                Some(&mut raw as *mut _ as *mut std::ffi::c_void),
                &mut size,
                header_size,
            );
            if copied != u32::MAX && raw.header.dwType == RIM_TYPEMOUSE.0 {
                let mouse = raw.data.mouse;
                if mouse.lLastX != 0 {
                    RAW_DX.fetch_add(mouse.lLastX, Ordering::Relaxed);
                }
                if mouse.lLastY != 0 {
                    RAW_DY.fetch_add(mouse.lLastY, Ordering::Relaxed);
                }
                let btn_flags = mouse.Anonymous.Anonymous.usButtonFlags as u32;
                if (btn_flags & RI_MOUSE_WHEEL) != 0 {
                    let wheel_delta = mouse.Anonymous.Anonymous.usButtonData as i16;
                    if wheel_delta > 0 {
                        RAW_WHEEL.fetch_add(1, Ordering::Relaxed);
                    } else if wheel_delta < 0 {
                        RAW_WHEEL.fetch_sub(1, Ordering::Relaxed);
                    }
                }
            }
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    unsafe {
        let hinstance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name: Vec<u16> = "ChronixRawMouseSink\0".encode_utf16().collect();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR::null(),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(hinstance),
            None,
        ) else {
            return;
        };

        let rid = [RAWINPUTDEVICE {
            usUsagePage: 0x01, // HID_USAGE_PAGE_GENERIC
            usUsage: 0x02,     // HID_USAGE_GENERIC_MOUSE
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        }];
        let _ = RegisterRawInputDevices(&rid, std::mem::size_of::<RAWINPUTDEVICE>() as u32);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, Some(hwnd), 0, 0).as_bool() {
            let _ = DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracked_keys_fit_in_u32_bitmask() {
        assert_eq!(TRACKED_KEYS.len(), 27);
        assert!(TRACKED_KEYS.len() <= 32);
        assert_eq!(TRACKED_KEYS[8], 0x57); // W
        assert_eq!(TRACKED_KEYS[13], 0x41); // A
        assert_eq!(TRACKED_KEYS[14], 0x53); // S
        assert_eq!(TRACKED_KEYS[15], 0x44); // D
        assert_eq!(TRACKED_KEYS[26], 0x20); // Space
    }
}
