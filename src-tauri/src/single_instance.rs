//! Pure-Rust Win32 Single-Instance Guard + Tray Wake Signaling.
//! Prevents duplicate Chronix instances and wakes the existing window (even when hidden in tray).

use tauri::AppHandle;

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::thread;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject,
        EVENT_MODIFY_STATE, INFINITE,
    };

    const MUTEX_NAME: &str = "Local\\Chronix_SingleInstance_Mutex_v1";
    const WAKE_EVENT_NAME: &str = "Local\\Chronix_WakeWindow_Event_v1";

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub struct InstanceGuard {
        _mutex_raw: usize,
        wake_event_raw: usize,
    }

    impl InstanceGuard {
        /// Returns `Some(guard)` if this is the primary instance, or `None` after signaling
        /// the existing primary instance to reopen/focus its window.
        pub fn acquire_or_wake_existing() -> Option<Self> {
            unsafe {
                let m_wide = to_wide(MUTEX_NAME);
                let mutex = CreateMutexW(None, true, PCWSTR(m_wide.as_ptr())).ok()?;
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    // Signal existing instance to bring its window to front
                    let e_wide = to_wide(WAKE_EVENT_NAME);
                    if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(e_wide.as_ptr())) {
                        let _ = SetEvent(ev);
                    }
                    return None;
                }

                let e_wide = to_wide(WAKE_EVENT_NAME);
                let wake_ev = CreateEventW(None, false, false, PCWSTR(e_wide.as_ptr()))
                    .unwrap_or(HANDLE::default());

                Some(Self {
                    _mutex_raw: mutex.0 as usize,
                    wake_event_raw: wake_ev.0 as usize,
                })
            }
        }

        pub fn spawn_wake_listener(&self, app: AppHandle) {
            let ev_raw = self.wake_event_raw;
            if ev_raw == 0 {
                return;
            }
            thread::spawn(move || loop {
                unsafe {
                    let ev = HANDLE(ev_raw as *mut std::ffi::c_void);
                    WaitForSingleObject(ev, INFINITE);
                }
                crate::tray::open_or_recreate_main_window(&app);
            });
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::*;
    pub struct InstanceGuard;
    impl InstanceGuard {
        pub fn acquire_or_wake_existing() -> Option<Self> {
            Some(Self)
        }
        pub fn spawn_wake_listener(&self, _app: AppHandle) {}
    }
}

pub use imp::InstanceGuard;
