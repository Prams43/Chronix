use crate::recorder::{new_hidden_command, resolve_ffmpeg_path};
use serde::Serialize;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipItem {
    pub path: String,
    pub filename: String,
    pub game_tag: String,
    pub size_bytes: u64,
    pub modified_epoch_ms: u64,
    pub duration_seconds: f64,
}

pub fn list_clips(output_dir: &str) -> Vec<ClipItem> {
    let dir = Path::new(output_dir);
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };

    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "mp4" && ext != "mkv" {
            continue;
        }

        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("clip.mp4")
            .to_string();

        let parts: Vec<&str> = filename.split('_').collect();
        let game_tag = if parts.len() >= 3
            && matches!(parts[1], "DM" | "COMP" | "TDM" | "REEL")
            && parts[2].ends_with('K')
        {
            format!("{} • {} {}", parts[0], parts[1], parts[2])
        } else if parts.len() >= 2
            && matches!(parts[1], "1K" | "2K" | "3K" | "4K" | "ACE")
        {
            format!("{} • {}", parts[0], parts[1])
        } else {
            parts.first().copied().unwrap_or("Replay").to_string()
        };

        let modified_epoch_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        let duration_seconds = read_mp4_duration_seconds(&path).unwrap_or(0.0);

        items.push(ClipItem {
            path: path.to_string_lossy().to_string(),
            filename,
            game_tag,
            size_bytes: meta.len(),
            modified_epoch_ms,
            duration_seconds,
        });
    }

    items.sort_by(|a, b| b.modified_epoch_ms.cmp(&a.modified_epoch_ms));
    items
}

#[cfg(target_os = "windows")]
fn move_to_recycle_bin(paths: &[String]) -> Result<usize, String> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
        SHFILEOPSTRUCTW,
    };

    let existing: Vec<String> = paths
        .iter()
        .filter(|p| Path::new(p).exists())
        .map(|p| {
            // SHFileOperationW expects full Windows paths with backslashes and no \\?\ prefix
            let canon = fs::canonicalize(p)
                .map(|c| c.to_string_lossy().to_string())
                .unwrap_or_else(|_| p.clone());
            canon
                .strip_prefix(r"\\?\")
                .unwrap_or(&canon)
                .replace('/', "\\")
        })
        .collect();

    if existing.is_empty() {
        return Ok(0);
    }

    let mut wide_buf: Vec<u16> = Vec::new();
    for p in &existing {
        wide_buf.extend(p.encode_utf16());
        wide_buf.push(0);
    }
    wide_buf.push(0); // double-null terminated list required by SHFileOperationW

    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(wide_buf.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };

    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 || op.fAnyOperationsAborted.as_bool() {
        return Err(format!("Failed to move clip(s) to Recycle Bin (code {code})"));
    }
    Ok(existing.len())
}

#[cfg(not(target_os = "windows"))]
fn move_to_recycle_bin(paths: &[String]) -> Result<usize, String> {
    delete_clips_permanent(paths)
}

fn delete_clips_permanent(paths: &[String]) -> Result<usize, String> {
    let mut deleted = 0usize;
    let mut last_err: Option<String> = None;
    for path in paths {
        match fs::remove_file(path) {
            Ok(()) => deleted += 1,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => last_err = Some(format!("Failed to delete {path}: {e}")),
        }
    }
    if deleted == 0 {
        if let Some(err) = last_err {
            return Err(err);
        }
    }
    Ok(deleted)
}

pub fn delete_clip(path: &str, permanent: bool) -> Result<(), String> {
    if permanent {
        fs::remove_file(path).map_err(|e| format!("Failed to delete clip permanently: {e}"))
    } else {
        let single = [path.to_string()];
        move_to_recycle_bin(&single)?;
        Ok(())
    }
}

pub fn delete_clips(paths: &[String], permanent: bool) -> Result<usize, String> {
    if paths.is_empty() {
        return Ok(0);
    }
    if permanent {
        delete_clips_permanent(paths)
    } else {
        move_to_recycle_bin(paths)
    }
}

pub fn open_folder(dir: &str) -> Result<(), String> {
    let _ = fs::create_dir_all(dir);
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    }
    Ok(())
}

/// Opens a native Windows Explorer folder picker (`IFileOpenDialog` with `FOS_PICKFOLDERS`)
/// on a dedicated COM STA thread so it never hits `RPC_E_CHANGED_MODE` on Tokio MTA workers.
/// Returns `Ok(None)` when the user cancels the dialog.
#[cfg(target_os = "windows")]
pub fn pick_folder(initial_dir: &str, owner_hwnd: Option<isize>) -> Result<Option<String>, String> {
    use windows::core::{HRESULT, PCWSTR};
    use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName,
        FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
    };

    let initial = initial_dir.trim().to_string();

    std::thread::spawn(move || -> Result<Option<String>, String> {
        struct ComStaGuard;
        impl Drop for ComStaGuard {
            fn drop(&mut self) {
                unsafe { CoUninitialize() };
            }
        }

        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|e| format!("COM STA init failed: {e}"))?;
        }
        let _com_guard = ComStaGuard;

        unsafe {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .map_err(|e| format!("Failed to create folder picker dialog: {e}"))?;

            let opts = dialog
                .GetOptions()
                .map_err(|e| format!("Failed to read folder picker options: {e}"))?;
            dialog
                .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
                .map_err(|e| format!("Failed to set folder picker options: {e}"))?;

            let title_wide: Vec<u16> = "Select Chronix Clips Folder\0".encode_utf16().collect();
            let _ = dialog.SetTitle(PCWSTR(title_wide.as_ptr()));

            let ok_wide: Vec<u16> = "Select Folder\0".encode_utf16().collect();
            let _ = dialog.SetOkButtonLabel(PCWSTR(ok_wide.as_ptr()));

            if !initial.is_empty() {
                let candidate = Path::new(&initial);
                let start_dir = if candidate.is_dir() {
                    Some(candidate.to_path_buf())
                } else {
                    candidate
                        .parent()
                        .filter(|p| p.is_dir())
                        .map(|p| p.to_path_buf())
                };
                if let Some(dir) = start_dir {
                    let clean = dir.to_string_lossy().replace('/', "\\");
                    let wide: Vec<u16> = clean.encode_utf16().chain(std::iter::once(0)).collect();
                    if let Ok(item) =
                        SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide.as_ptr()), None)
                    {
                        let _ = dialog.SetFolder(&item);
                    }
                }
            }

            let hwnd = owner_hwnd.map(|raw| HWND(raw as *mut std::ffi::c_void));
            if let Err(err) = dialog.Show(hwnd) {
                if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                    return Ok(None);
                }
                return Err(format!("Folder picker failed: {err}"));
            }

            let item = dialog
                .GetResult()
                .map_err(|e| format!("Failed to read selected folder: {e}"))?;
            let pwstr = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|e| format!("Failed to resolve folder path: {e}"))?;

            let chosen = pwstr
                .to_string()
                .map_err(|e| format!("Selected path contains invalid UTF-16: {e}"));
            CoTaskMemFree(Some(pwstr.0 as *const std::ffi::c_void));

            Ok(Some(chosen?))
        }
    })
    .join()
    .map_err(|_| "Folder picker thread panicked".to_string())?
}

#[cfg(not(target_os = "windows"))]
pub fn pick_folder(_initial_dir: &str, _owner_hwnd: Option<isize>) -> Result<Option<String>, String> {
    Err("Native folder picker is only supported on Windows".to_string())
}

/// Lossless instant trim (`-c copy`) -> finishes in < 0.5 seconds!
pub fn trim_clip(input_path: &str, start_sec: f64, end_sec: f64) -> Result<ClipItem, String> {
    let ffmpeg = resolve_ffmpeg_path().ok_or("FFmpeg tidak ditemukan")?;
    if end_sec <= start_sec + 0.2 {
        return Err("Durasi trim terlalu pendek".into());
    }

    let in_path = Path::new(input_path);
    let out_path = derive_output_path(in_path, "trim");

    let status = new_hidden_command(&ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{start_sec:.3}"),
            "-to",
            &format!("{end_sec:.3}"),
            "-i",
        ])
        .arg(in_path)
        .args(["-c", "copy", "-movflags", "+faststart", "-y"])
        .arg(&out_path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Gagal menjalankan trim: {e}"))?;

    if !status.status.success() {
        return Err(format!(
            "Trim gagal: {}",
            String::from_utf8_lossy(&status.stderr)
        ));
    }

    build_clip_item(&out_path)
}

/// 1-click compress to fit under Discord's 10 MB free upload limit!
pub fn compress_for_discord(
    input_path: &str,
    start_sec: Option<f64>,
    end_sec: Option<f64>,
) -> Result<ClipItem, String> {
    let ffmpeg = resolve_ffmpeg_path().ok_or("FFmpeg tidak ditemukan")?;
    let in_path = Path::new(input_path);
    let full_dur = read_mp4_duration_seconds(in_path).unwrap_or(30.0).max(1.0);
    let s = start_sec.unwrap_or(0.0).max(0.0);
    let e = end_sec.unwrap_or(full_dur).min(full_dur);
    let dur = (e - s).max(1.0);

    // Target 9.0 MB total (leaving safe headroom under Discord's 10 MB cap)
    let target_bits = 9.0 * 1024.0 * 1024.0 * 8.0;
    let audio_kbps = if dur > 120.0 { 64.0 } else { 96.0 };
    let total_kbps = (target_bits / dur) / 1000.0;
    let video_kbps = (total_kbps - audio_kbps).clamp(250.0, 8000.0) as u32;

    let scale_h = if video_kbps < 1200 { 720 } else { 1080 };
    let out_path = derive_output_path(in_path, "discord");

    let mut cmd = new_hidden_command(&ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error"]);
    if start_sec.is_some() {
        cmd.args(["-ss", &format!("{s:.3}")]);
    }
    if end_sec.is_some() {
        cmd.args(["-to", &format!("{e:.3}")]);
    }
    cmd.arg("-i").arg(in_path);
    cmd.args([
        "-vf",
        &format!("scale=-2:'min(ih,{scale_h})'"),
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-b:v",
        &format!("{video_kbps}k"),
        "-maxrate",
        &format!("{}k", (video_kbps as f32 * 1.15) as u32),
        "-bufsize",
        &format!("{}k", video_kbps * 2),
        "-c:a",
        "aac",
        "-b:a",
        &format!("{}k", audio_kbps as u32),
        "-movflags",
        "+faststart",
        "-y",
    ]);
    cmd.arg(&out_path);

    let out = cmd
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Gagal kompres Discord: {e}"))?;

    if !out.status.success() {
        return Err(format!(
            "Kompresi Discord gagal: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    build_clip_item(&out_path)
}

/// 1-click vertical 9:16 export (TikTok / Reels / Shorts) with blurred backdrop + crisp center gameplay.
pub fn export_vertical_9_16(
    input_path: &str,
    start_sec: Option<f64>,
    end_sec: Option<f64>,
) -> Result<ClipItem, String> {
    let ffmpeg = resolve_ffmpeg_path().ok_or("FFmpeg tidak ditemukan")?;
    let in_path = Path::new(input_path);
    let out_path = derive_output_path(in_path, "vertical");

    let mut cmd = new_hidden_command(&ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error"]);
    if let Some(s) = start_sec {
        cmd.args(["-ss", &format!("{s:.3}")]);
    }
    if let Some(e) = end_sec {
        cmd.args(["-to", &format!("{e:.3}")]);
    }
    cmd.arg("-i").arg(in_path);
    cmd.args([
        "-filter_complex",
        "[0:v]scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,boxblur=24:4[bg];[0:v]scale=1080:-2[fg];[bg][fg]overlay=(W-w)/2:(H-h)/2[out]",
        "-map",
        "[out]",
        "-map",
        "0:a?",
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "20",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-movflags",
        "+faststart",
        "-y",
    ]);
    cmd.arg(&out_path);

    let out = cmd
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Gagal export 9:16: {e}"))?;

    if !out.status.success() {
        return Err(format!(
            "Export 9:16 gagal: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    build_clip_item(&out_path)
}

fn derive_output_path(input: &Path, suffix: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("clip");
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let ts = chrono::Local::now().format("%H%M%S");
    parent.join(format!("{stem}_{suffix}_{ts}.mp4"))
}

fn build_clip_item(path: &Path) -> Result<ClipItem, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("clip.mp4")
        .to_string();
    let game_tag = filename.split('_').next().unwrap_or("Replay").to_string();
    let modified_epoch_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let duration_seconds = read_mp4_duration_seconds(path).unwrap_or(0.0);

    Ok(ClipItem {
        path: path.to_string_lossy().to_string(),
        filename,
        game_tag,
        size_bytes: meta.len(),
        modified_epoch_ms,
        duration_seconds,
    })
}

/// Ultra-fast pure-Rust MP4 `moov -> mvhd` box parser to get clip duration in microseconds
/// without spawning external `ffprobe` processes!
pub fn read_mp4_duration_seconds(path: &Path) -> Option<f64> {
    let mut file = File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    find_mvhd_duration(&mut file, 0, file_len)
}

fn find_mvhd_duration(file: &mut File, start: u64, end: u64) -> Option<f64> {
    let mut pos = start;
    let mut header = [0u8; 8];

    while pos + 8 <= end {
        file.seek(SeekFrom::Start(pos)).ok()?;
        file.read_exact(&mut header).ok()?;

        let size32 = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as u64;
        let box_type = &header[4..8];

        let (box_size, header_len) = if size32 == 1 {
            let mut ext = [0u8; 8];
            file.read_exact(&mut ext).ok()?;
            (u64::from_be_bytes(ext), 16u64)
        } else if size32 == 0 {
            (end - pos, 8u64)
        } else {
            (size32, 8u64)
        };

        if box_size < header_len || pos + box_size > end {
            break;
        }

        if box_type == b"moov" {
            return find_mvhd_duration(file, pos + header_len, pos + box_size);
        }

        if box_type == b"mvhd" {
            let mut version_flags = [0u8; 4];
            file.read_exact(&mut version_flags).ok()?;
            let version = version_flags[0];
            if version == 0 {
                let mut buf = [0u8; 16];
                file.read_exact(&mut buf).ok()?;
                let timescale = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]) as f64;
                let duration = u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]) as f64;
                if timescale > 0.0 {
                    return Some((duration / timescale * 10.0).round() / 10.0);
                }
            } else if version == 1 {
                let mut buf = [0u8; 28];
                file.read_exact(&mut buf).ok()?;
                let timescale = u32::from_be_bytes([buf[16], buf[17], buf[18], buf[19]]) as f64;
                let duration = u64::from_be_bytes([
                    buf[20], buf[21], buf[22], buf[23], buf[24], buf[25], buf[26], buf[27],
                ]) as f64;
                if timescale > 0.0 {
                    return Some((duration / timescale * 10.0).round() / 10.0);
                }
            }
            return None;
        }

        pos += box_size;
    }

    None
}
