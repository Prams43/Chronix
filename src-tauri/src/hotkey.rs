//! Conflict-free Native Windows Global Hotkey Poller (`GetAsyncKeyState`).
//!
//! Why this beats `RegisterHotKey`:
//! - Zero "already registered" errors even if NVIDIA / Discord / Medal uses the same key.
//! - Works inside elevated (Run as Administrator) and fullscreen DirectInput games like Point Blank & VALORANT.
//! - Supports ANY custom keybind: single keys, modifier combos (Ctrl/Alt/Shift/Win + A-Z / 0-9 / F1-F24 /
//!   Numpad / punctuation / navigation), and side mouse buttons (`Mouse4`, `Mouse5`, `MiddleMouse`).

use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedHotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub main_vk: i32,
    pub canonical: String,
}

/// Parse a user hotkey string (e.g. "Alt+F8", "Ctrl+Shift+X", "F10", "Mouse4", "Numpad0", "Alt+`").
pub fn parse_hotkey(raw: &str) -> Result<ParsedHotkey, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Hotkey cannot be empty".to_string());
    }

    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut win = false;
    let mut main_vk: Option<(i32, String)> = None;

    for part in trimmed.split('+').map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let lower = part.to_lowercase();
        match lower.as_str() {
            "ctrl" | "control" | "commandorcontrol" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "win" | "super" | "meta" | "cmd" => win = true,
            _ => {
                if main_vk.is_some() {
                    return Err(format!("Multiple main keys in hotkey '{trimmed}'"));
                }
                let (vk, label) = token_to_vk(part)
                    .ok_or_else(|| format!("Unsupported key '{part}' in hotkey '{trimmed}'"))?;
                main_vk = Some((vk, label));
            }
        }
    }

    let (vk, label) =
        main_vk.ok_or_else(|| format!("Hotkey '{trimmed}' needs a main key (not only modifiers)"))?;

    let mut parts = Vec::new();
    if ctrl {
        parts.push("Ctrl".to_string());
    }
    if alt {
        parts.push("Alt".to_string());
    }
    if shift {
        parts.push("Shift".to_string());
    }
    if win {
        parts.push("Win".to_string());
    }
    parts.push(label);

    Ok(ParsedHotkey {
        ctrl,
        alt,
        shift,
        win,
        main_vk: vk,
        canonical: parts.join("+"),
    })
}

fn token_to_vk(raw: &str) -> Option<(i32, String)> {
    let upper = raw.trim().to_uppercase();
    // Single ASCII letter A..Z
    if upper.len() == 1 {
        let b = upper.as_bytes()[0];
        if b.is_ascii_uppercase() {
            return Some((b as i32, upper));
        }
        if b.is_ascii_digit() {
            return Some((b as i32, upper));
        }
    }

    // Function keys F1..F24
    if let Some(rest) = upper.strip_prefix('F') {
        if let Ok(n) = rest.parse::<i32>() {
            if (1..=24).contains(&n) {
                return Some((0x70 + (n - 1), format!("F{n}")));
            }
        }
    }

    // Numpad 0..9
    if let Some(rest) = upper.strip_prefix("NUMPAD") {
        if let Ok(n) = rest.parse::<i32>() {
            if (0..=9).contains(&n) {
                return Some((0x60 + n, format!("Numpad{n}")));
            }
        }
    }

    match upper.as_str() {
        // Side / Middle mouse buttons
        "MOUSE4" | "XBUTTON1" | "MB4" => Some((0x05, "Mouse4".into())),
        "MOUSE5" | "XBUTTON2" | "MB5" => Some((0x06, "Mouse5".into())),
        "MIDDLEMOUSE" | "MOUSE3" | "MB3" => Some((0x04, "MiddleMouse".into())),

        // Navigation & editing
        "INSERT" | "INS" => Some((0x2D, "Insert".into())),
        "DELETE" | "DEL" => Some((0x2E, "Delete".into())),
        "HOME" => Some((0x24, "Home".into())),
        "END" => Some((0x23, "End".into())),
        "PAGEUP" | "PGUP" => Some((0x21, "PageUp".into())),
        "PAGEDOWN" | "PGDN" => Some((0x22, "PageDown".into())),
        "TAB" => Some((0x09, "Tab".into())),
        "SPACE" | "SPACEBAR" => Some((0x20, "Space".into())),
        "BACKSPACE" => Some((0x08, "Backspace".into())),
        "ENTER" | "RETURN" => Some((0x0D, "Enter".into())),
        "PAUSE" => Some((0x13, "Pause".into())),
        "SCROLLLOCK" => Some((0x91, "ScrollLock".into())),
        "PRINTSCREEN" | "PRTSC" => Some((0x2C, "PrintScreen".into())),
        "CAPSLOCK" => Some((0x14, "CapsLock".into())),

        // Arrows
        "UP" | "ARROWUP" => Some((0x26, "Up".into())),
        "DOWN" | "ARROWDOWN" => Some((0x28, "Down".into())),
        "LEFT" | "ARROWLEFT" => Some((0x25, "Left".into())),
        "RIGHT" | "ARROWRIGHT" => Some((0x27, "Right".into())),

        // Numpad operators
        "NUMPADMULTIPLY" | "NUM*" => Some((0x6A, "Numpad*".into())),
        "NUMPADADD" | "NUM+" => Some((0x6B, "Numpad+".into())),
        "NUMPADSUBTRACT" | "NUM-" => Some((0x6D, "Numpad-".into())),
        "NUMPADDECIMAL" | "NUM." => Some((0x6E, "Numpad.".into())),
        "NUMPADDIVIDE" | "NUM/" => Some((0x6F, "Numpad/".into())),

        // OEM Punctuation (US layout virtual keys)
        "MINUS" | "-" => Some((0xBD, "-".into())),
        "EQUAL" | "=" => Some((0xBB, "=".into())),
        "BRACKETLEFT" | "[" => Some((0xDB, "[".into())),
        "BRACKETRIGHT" | "]" => Some((0xDD, "]".into())),
        "BACKSLASH" | "\\" => Some((0xDC, "\\".into())),
        "SEMICOLON" | ";" => Some((0xBA, ";".into())),
        "QUOTE" | "'" => Some((0xDE, "'".into())),
        "COMMA" | "," => Some((0xBC, ",".into())),
        "PERIOD" | "." => Some((0xBE, ".".into())),
        "SLASH" | "/" => Some((0xBF, "/".into())),
        "BACKQUOTE" | "`" | "~" => Some((0xC0, "`".into())),
        _ => None,
    }
}

pub struct HotkeyManager {
    active: Arc<Mutex<Option<ParsedHotkey>>>,
    paused: Arc<AtomicBool>,
    wait_for_release: Arc<AtomicBool>,
    suppress_until: Arc<Mutex<Instant>>,
}

impl HotkeyManager {
    pub fn new(initial: &str) -> Self {
        let parsed = parse_hotkey(initial).ok();
        Self {
            active: Arc::new(Mutex::new(parsed)),
            paused: Arc::new(AtomicBool::new(false)),
            wait_for_release: Arc::new(AtomicBool::new(false)),
            suppress_until: Arc::new(Mutex::new(Instant::now())),
        }
    }

    pub fn set_hotkey(&self, raw: &str) -> Result<String, String> {
        let parsed = parse_hotkey(raw)?;
        let canonical = parsed.canonical.clone();
        // Arm release-wait & settle window BEFORE updating the active key so holding the
        // newly recorded key/mouse button can never immediately trigger a clip save.
        self.wait_for_release.store(true, Ordering::SeqCst);
        *self.suppress_until.lock() = Instant::now() + Duration::from_millis(750);
        *self.active.lock() = Some(parsed);
        Ok(canonical)
    }

    pub fn set_paused(&self, paused: bool) {
        if !paused {
            // Require the physical key to be released + brief settle after leaving keybind recorder
            self.wait_for_release.store(true, Ordering::SeqCst);
            *self.suppress_until.lock() = Instant::now() + Duration::from_millis(750);
        }
        self.paused.store(paused, Ordering::SeqCst);
    }

    pub fn spawn_poller<F>(&self, on_trigger: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let active = self.active.clone();
        let paused = self.paused.clone();
        let wait_for_release = self.wait_for_release.clone();
        let suppress_until = self.suppress_until.clone();
        let cb = Arc::new(on_trigger);

        thread::spawn(move || {
            let mut was_down = false;
            let mut last_fired = Instant::now() - Duration::from_secs(5);

            loop {
                thread::sleep(Duration::from_millis(30));

                if paused.load(Ordering::SeqCst) {
                    was_down = true;
                    continue;
                }

                let binding = active.lock().clone();
                let Some(hk) = binding else {
                    was_down = false;
                    continue;
                };

                let is_down = check_pressed(&hk);

                // After rebinding or unpausing, wait until the user completely releases the key
                if wait_for_release.load(Ordering::SeqCst) {
                    if !is_down {
                        wait_for_release.store(false, Ordering::SeqCst);
                        was_down = false;
                    } else {
                        was_down = true;
                    }
                    continue;
                }

                // Short grace window right after rebinding prevents accidental double-fire
                if Instant::now() < *suppress_until.lock() {
                    was_down = is_down;
                    continue;
                }

                if is_down && !was_down && last_fired.elapsed() >= Duration::from_millis(450) {
                    last_fired = Instant::now();
                    let cb_clone = cb.clone();
                    thread::spawn(move || cb_clone());
                }
                was_down = is_down;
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

fn check_pressed(hk: &ParsedHotkey) -> bool {
    const VK_CONTROL: i32 = 0x11;
    const VK_MENU: i32 = 0x12; // Alt
    const VK_SHIFT: i32 = 0x10;
    const VK_LWIN: i32 = 0x5B;
    const VK_RWIN: i32 = 0x5C;

    if !is_vk_down(hk.main_vk) {
        return false;
    }

    let ctrl_down = is_vk_down(VK_CONTROL);
    let alt_down = is_vk_down(VK_MENU);
    let shift_down = is_vk_down(VK_SHIFT);
    let win_down = is_vk_down(VK_LWIN) || is_vk_down(VK_RWIN);

    // Require exact modifier match so pressing Alt+F8 does not misfire on plain F8 (and vice versa)
    ctrl_down == hk.ctrl
        && alt_down == hk.alt
        && shift_down == hk.shift
        && win_down == hk.win
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_custom_combos_and_mouse_buttons() {
        let hk1 = parse_hotkey("alt+f8").unwrap();
        assert!(hk1.alt && !hk1.ctrl && hk1.main_vk == 0x77);
        assert_eq!(hk1.canonical, "Alt+F8");

        let hk2 = parse_hotkey("ctrl+shift+x").unwrap();
        assert!(hk2.ctrl && hk2.shift && hk2.main_vk == 'X' as i32);
        assert_eq!(hk2.canonical, "Ctrl+Shift+X");

        let hk3 = parse_hotkey("Mouse4").unwrap();
        assert!(!hk3.ctrl && !hk3.alt && hk3.main_vk == 0x05);
        assert_eq!(hk3.canonical, "Mouse4");

        let hk4 = parse_hotkey("Numpad0").unwrap();
        assert_eq!(hk4.main_vk, 0x60);
        assert_eq!(hk4.canonical, "Numpad0");

        let hk5 = parse_hotkey("Alt+`").unwrap();
        assert!(hk5.alt && hk5.main_vk == 0xC0);
        assert_eq!(hk5.canonical, "Alt+`");
    }

    #[test]
    fn rebinding_and_unpausing_arm_release_wait_guard() {
        let mgr = HotkeyManager::new("Alt+F8");
        assert!(!mgr.wait_for_release.load(Ordering::SeqCst));

        mgr.set_hotkey("F10").unwrap();
        assert!(mgr.wait_for_release.load(Ordering::SeqCst));

        mgr.wait_for_release.store(false, Ordering::SeqCst);
        mgr.set_paused(true);
        mgr.set_paused(false);
        assert!(mgr.wait_for_release.load(Ordering::SeqCst));
    }
}
