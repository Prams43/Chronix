//! 100% Native Rust Windows Graphics Capture (WGC) Backend.
//!
//! Uses Microsoft's official Windows 10/11 `Windows.Graphics.Capture` API (the exact same
//! zero-hook, Vanguard-safe OS API used by OBS Studio, Medal, and Discord).
//!
//! Supports two modes:
//! - **WGC Monitor (`CreateForMonitor`)**: Captures any display cleanly even on hybrid
//!   AMD iGPU + NVIDIA RTX laptops or Disable Monitor True Stretch setups.
//! - **WGC Game Window (`CreateForWindow`)**: Captures the active game window (`VALORANT`,
//!   `Point Blank`, etc.) directly on GPU so the Desktop behind the game can NEVER appear!

use crate::settings::WatchedGame;
use std::time::{Duration, Instant};
use windows::core::{Interface, BOOL, PWSTR};
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11Texture2D};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::{
    MonitorFromPoint, MonitorFromWindow, HMONITOR, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WgcTarget {
    Monitor(isize),
    Window(isize),
}

pub struct WgcCapture {
    winrt_device: IDirect3DDevice,
    item: Option<GraphicsCaptureItem>,
    frame_pool: Option<Direct3D11CaptureFramePool>,
    session: Option<GraphicsCaptureSession>,
    pool_size: SizeInt32,
    pub active_target: Option<WgcTarget>,
    last_target_scan: Instant,
}

impl WgcCapture {
    pub fn new(d3d_device: &ID3D11Device) -> Result<Self, String> {
        unsafe {
            // Safe to call even if COM/WinRT was already initialized on this thread
            let _ = RoInitialize(RO_INIT_MULTITHREADED);

            let dxgi_dev: IDXGIDevice = d3d_device
                .cast()
                .map_err(|e| format!("WGC cast IDXGIDevice failed: {e}"))?;
            let inspectable = CreateDirect3D11DeviceFromDXGIDevice(&dxgi_dev)
                .map_err(|e| format!("CreateDirect3D11DeviceFromDXGIDevice failed: {e}"))?;
            let winrt_device: IDirect3DDevice = inspectable
                .cast()
                .map_err(|e| format!("Cast IDirect3DDevice failed: {e}"))?;

            Ok(Self {
                winrt_device,
                item: None,
                frame_pool: None,
                session: None,
                pool_size: SizeInt32 { Width: 0, Height: 0 },
                active_target: None,
                last_target_scan: Instant::now() - Duration::from_secs(5),
            })
        }
    }

    pub fn close_session(&mut self) {
        if let Some(s) = self.session.take() {
            let _ = s.Close();
        }
        if let Some(fp) = self.frame_pool.take() {
            let _ = fp.Close();
        }
        self.item = None;
        self.active_target = None;
        self.pool_size = SizeInt32 { Width: 0, Height: 0 };
    }

    /// Start or switch WGC to capture either a specific `HMONITOR` or a specific game `HWND`.
    pub fn set_target(&mut self, target: WgcTarget) -> Result<(), String> {
        if self.active_target == Some(target) && self.session.is_some() {
            return Ok(());
        }
        self.close_session();

        unsafe {
            let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
                .map_err(|e| format!("WGC IGraphicsCaptureItemInterop failed: {e}"))?;

            let item: GraphicsCaptureItem = match target {
                WgcTarget::Monitor(hmon_raw) => interop
                    .CreateForMonitor(HMONITOR(hmon_raw as *mut _))
                    .map_err(|e| format!("WGC CreateForMonitor failed: {e}"))?,
                WgcTarget::Window(hwnd_raw) => interop
                    .CreateForWindow(HWND(hwnd_raw as *mut _))
                    .map_err(|e| format!("WGC CreateForWindow failed: {e}"))?,
            };

            let size = item
                .Size()
                .map_err(|e| format!("WGC item.Size() failed: {e}"))?;
            if size.Width <= 0 || size.Height <= 0 {
                return Err("WGC target has zero dimensions".into());
            }

            let frame_pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
                &self.winrt_device,
                DirectXPixelFormat::B8G8R8A8UIntNormalized,
                2,
                size,
            )
            .map_err(|e| format!("WGC CreateFreeThreaded failed: {e}"))?;

            let session = frame_pool
                .CreateCaptureSession(&item)
                .map_err(|e| format!("WGC CreateCaptureSession failed: {e}"))?;

            // Hide the yellow capture border on Windows 11 (20348+) so gameplay stays 100% clean
            let _ = session.SetIsBorderRequired(false);
            let _ = session.SetIsCursorCaptureEnabled(true);

            session
                .StartCapture()
                .map_err(|e| format!("WGC StartCapture failed: {e}"))?;

            self.item = Some(item);
            self.frame_pool = Some(frame_pool);
            self.session = Some(session);
            self.pool_size = size;
            self.active_target = Some(target);
            Ok(())
        }
    }

    /// Periodically resolve the best target for `wgc-window` or `wgc-monitor` mode.
    pub fn sync_target(
        &mut self,
        prefer_game_window: bool,
        watched_games: &[WatchedGame],
        preferred_hmonitor: Option<isize>,
    ) -> Result<(), String> {
        if self.session.is_some() && self.last_target_scan.elapsed() < Duration::from_millis(650) {
            return Ok(());
        }
        self.last_target_scan = Instant::now();

        if prefer_game_window {
            if let Some(hwnd) = find_active_game_window(watched_games) {
                if self.set_target(WgcTarget::Window(hwnd)).is_ok() {
                    return Ok(());
                }
            }
        }

        // Fallback / Monitor mode: pick explicitly selected monitor, else foreground game monitor, else primary
        let hmon = preferred_hmonitor
            .or_else(|| find_foreground_monitor(watched_games))
            .unwrap_or_else(primary_hmonitor);
        self.set_target(WgcTarget::Monitor(hmon))
    }

    /// Grab the latest GPU `ID3D11Texture2D` from the WGC frame pool (drains to newest frame for zero lag).
    pub fn try_acquire_texture(&mut self) -> Result<Option<ID3D11Texture2D>, String> {
        let Some(ref pool) = self.frame_pool else {
            return Ok(None);
        };

        let mut latest_frame = None;
        while let Ok(frame) = pool.TryGetNextFrame() {
            latest_frame = Some(frame);
        }

        let Some(frame) = latest_frame else {
            return Ok(None);
        };

        let content_size = frame.ContentSize().unwrap_or(self.pool_size);
        let surface = frame
            .Surface()
            .map_err(|e| format!("WGC frame.Surface() failed: {e}"))?;
        let access: IDirect3DDxgiInterfaceAccess = surface
            .cast()
            .map_err(|e| format!("WGC cast IDirect3DDxgiInterfaceAccess failed: {e}"))?;
        let tex: ID3D11Texture2D = unsafe {
            access
                .GetInterface()
                .map_err(|e| format!("WGC GetInterface<ID3D11Texture2D> failed: {e}"))?
        };

        // Recreate pool smoothly if game changed resolution (e.g. True Stretch / Alt-Tab)
        if content_size.Width > 0
            && content_size.Height > 0
            && (content_size.Width != self.pool_size.Width
                || content_size.Height != self.pool_size.Height)
        {
            if let Some(ref pool) = self.frame_pool {
                if pool
                    .Recreate(
                        &self.winrt_device,
                        DirectXPixelFormat::B8G8R8A8UIntNormalized,
                        2,
                        content_size,
                    )
                    .is_ok()
                {
                    self.pool_size = content_size;
                }
            }
        }

        Ok(Some(tex))
    }
}

impl Drop for WgcCapture {
    fn drop(&mut self) {
        self.close_session();
    }
}

pub fn primary_hmonitor() -> isize {
    unsafe {
        let pt = windows::Win32::Foundation::POINT { x: 0, y: 0 };
        MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY).0 as isize
    }
}

fn process_exe_basename(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        full.rsplit(['\\', '/']).next().map(|s| s.to_lowercase())
    }
}

fn hwnd_matches_watched_game(hwnd: HWND, watched_games: &[WatchedGame]) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        if (rect.right - rect.left) < 320 || (rect.bottom - rect.top) < 240 {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let Some(exe) = process_exe_basename(pid) else {
            return false;
        };
        watched_games
            .iter()
            .any(|g| g.enabled && g.process_name.eq_ignore_ascii_case(&exe))
    }
}

/// Find the visible, non-minimized HWND of any running watched game (preferring foreground window).
pub fn find_active_game_window(watched_games: &[WatchedGame]) -> Option<isize> {
    unsafe {
        let fg = GetForegroundWindow();
        if hwnd_matches_watched_game(fg, watched_games) {
            return Some(fg.0 as isize);
        }

        struct SearchCtx<'a> {
            games: &'a [WatchedGame],
            best: Option<(i32, isize)>,
        }
        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam.0 as *mut SearchCtx<'_>);
            if hwnd_matches_watched_game(hwnd, ctx.games) {
                let mut r = RECT::default();
                if GetWindowRect(hwnd, &mut r).is_ok() {
                    let area = (r.right - r.left).saturating_mul(r.bottom - r.top);
                    if ctx.best.map(|b| area > b.0).unwrap_or(true) {
                        ctx.best = Some((area, hwnd.0 as isize));
                    }
                }
            }
            BOOL(1)
        }

        let mut ctx = SearchCtx {
            games: watched_games,
            best: None,
        };
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut _ as isize));
        ctx.best.map(|(_, h)| h)
    }
}

/// Returns the `HMONITOR` currently hosting a watched game (or the foreground window if none matched).
pub fn find_foreground_monitor(watched_games: &[WatchedGame]) -> Option<isize> {
    unsafe {
        if let Some(game_hwnd) = find_active_game_window(watched_games) {
            let hm = MonitorFromWindow(HWND(game_hwnd as *mut _), MONITOR_DEFAULTTONEAREST);
            if !hm.0.is_null() {
                return Some(hm.0 as isize);
            }
        }
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            let hm = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            if !hm.0.is_null() {
                return Some(hm.0 as isize);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_capture::NativeGpuCapture;

    #[test]
    #[ignore]
    fn live_wgc_monitor_capture_test() {
        let cap = NativeGpuCapture::new(1280, 720, true, "auto").expect("d3d11 init");
        let mut wgc = WgcCapture::new(&cap.device).expect("WgcCapture init");
        wgc.set_target(WgcTarget::Monitor(primary_hmonitor()))
            .expect("WGC set primary monitor");
        let mut got_tex = false;
        for _ in 0..40 {
            if let Ok(Some(tex)) = wgc.try_acquire_texture() {
                let mut desc = windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE2D_DESC::default();
                unsafe { tex.GetDesc(&mut desc) };
                println!("WGC LIVE FRAME: {}x{}", desc.Width, desc.Height);
                assert!(desc.Width >= 320 && desc.Height >= 240);
                got_tex = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(got_tex, "WGC should capture a live GPU texture within 1s");
    }
}
