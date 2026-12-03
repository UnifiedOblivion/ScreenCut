//! Global shortcuts: parsing and naming ("Ctrl+Shift+PrintScreen"), and recording a new one in
//! Settings through a keyboard hook that exists only while the recorder is open.
//!
//! Registration itself is RegisterHotKey on the native thread (native.rs): Windows delivers
//! WM_HOTKEY to a message-only window, so an idle ScreenCut runs no code at all between presses.

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub vk: u32,
}

impl Hotkey {
    pub fn modifiers(&self) -> HOT_KEY_MODIFIERS {
        let mut m = MOD_NOREPEAT;
        if self.ctrl {
            m |= MOD_CONTROL;
        }
        if self.alt {
            m |= MOD_ALT;
        }
        if self.shift {
            m |= MOD_SHIFT;
        }
        if self.win {
            m |= MOD_WIN;
        }
        m
    }

    pub fn parse(s: &str) -> Option<Hotkey> {
        let mut h = Hotkey::default();
        for part in s.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => h.ctrl = true,
                "alt" => h.alt = true,
                "shift" => h.shift = true,
                "win" | "super" | "meta" => h.win = true,
                _ => {
                    if h.vk != 0 {
                        return None;
                    }
                    h.vk = vk_from_name(part)?;
                }
            }
        }
        (h.vk != 0).then_some(h)
    }

    pub fn parts(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.ctrl {
            v.push("Ctrl".into());
        }
        if self.alt {
            v.push("Alt".into());
        }
        if self.shift {
            v.push("Shift".into());
        }
        if self.win {
            v.push("Win".into());
        }
        v.push(vk_name(self.vk));
        v
    }

    pub fn to_string(&self) -> String {
        self.parts().join("+")
    }

    /// True when `vk` was just pressed with exactly this key's modifiers held (for keys inside
    /// ScreenCut's own windows, which are matched rather than registered).
    pub fn pressed(&self, vk: u32) -> bool {
        if vk != self.vk {
            return false;
        }
        let held = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        held(VK_CONTROL) == self.ctrl && held(VK_MENU) == self.alt && held(VK_SHIFT) == self.shift && (held(VK_LWIN) || held(VK_RWIN)) == self.win
    }
}

const NAMED: &[(u32, &str)] = &[
    (0x2C, "PrintScreen"),
    (0x20, "Space"),
    (0x0D, "Enter"),
    (0x09, "Tab"),
    (0x08, "Backspace"),
    (0x2D, "Insert"),
    (0x2E, "Delete"),
    (0x24, "Home"),
    (0x23, "End"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x25, "Left"),
    (0x26, "Up"),
    (0x27, "Right"),
    (0x28, "Down"),
    (0x13, "Pause"),
    (0x91, "ScrollLock"),
    (0xC0, "`"),
    (0xBD, "-"),
    (0xBB, "="),
    (0xDB, "["),
    (0xDD, "]"),
    (0xDC, "\\"),
    (0xBA, ";"),
    (0xDE, "'"),
    (0xBC, ","),
    (0xBE, "."),
    (0xBF, "/"),
];

pub fn vk_name(vk: u32) -> String {
    if let Some((_, n)) = NAMED.iter().find(|(v, _)| *v == vk) {
        return (*n).to_string();
    }
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).map(String::from).unwrap_or_default(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        _ => format!("Key{vk}"),
    }
}

pub fn vk_from_name(n: &str) -> Option<u32> {
    if let Some((v, _)) = NAMED.iter().find(|(_, name)| name.eq_ignore_ascii_case(n)) {
        return Some(*v);
    }
    let up = n.to_ascii_uppercase();
    if up == "PRTSC" || up == "PRTSCN" || up == "SNAPSHOT" {
        return Some(0x2C);
    }
    if up.len() == 1 {
        let c = up.as_bytes()[0];
        if c.is_ascii_uppercase() || c.is_ascii_digit() {
            return Some(c as u32);
        }
    }
    if let Some(num) = up.strip_prefix('F').and_then(|d| d.parse::<u32>().ok()) {
        if (1..=24).contains(&num) {
            return Some(0x6F + num);
        }
    }
    if let Some(num) = up.strip_prefix("NUM").and_then(|d| d.parse::<u32>().ok()) {
        if num <= 9 {
            return Some(0x60 + num);
        }
    }
    up.strip_prefix("KEY").and_then(|d| d.parse().ok())
}

/// What a global shortcut can do. Stored in settings by the names in `settings::action_key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Draw a region or click a window.
    Capture,
    /// The whole monitor under the pointer, straight to the thumbnail.
    Screen,
    /// The window in front, straight to the thumbnail.
    Window,
    /// Every monitor at once, as one image.
    AllScreens,
    /// The same region as the last capture, straight to the thumbnail.
    Repeat,
    /// Draw over text; the text goes to the clipboard.
    Text,
    /// Capture area or window after the self-timer.
    Timer,
    /// Start a screen recording, or stop the one running.
    Record,
    /// Bring back the most recent capture's thumbnail.
    Last,
    /// Open History.
    History,
}

impl Action {
    pub const ALL: [Action; 10] = [
        Action::Capture,
        Action::Screen,
        Action::Window,
        Action::AllScreens,
        Action::Repeat,
        Action::Text,
        Action::Timer,
        Action::Record,
        Action::Last,
        Action::History,
    ];
    pub fn id(self) -> i32 {
        match self {
            Action::Capture => 1,
            Action::Screen => 2,
            Action::Repeat => 3,
            Action::Last => 4,
            Action::Window => 5,
            Action::AllScreens => 6,
            Action::Text => 7,
            Action::Timer => 8,
            Action::Record => 9,
            Action::History => 10,
        }
    }
    pub fn from_id(id: i32) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.id() == id)
    }
}

// ---------------------------------------------------------------------------------------------
// Recording a new shortcut. A low-level hook sees PrintScreen and Win combinations that a webview
// never receives, and swallows them so the recorder does not also trigger Windows. It is
// installed when Settings asks and removed as soon as a key combination is complete.

static RECORD: Mutex<Option<Recorder>> = Mutex::new(None);

struct Recorder {
    /// The recorder's own thread, which owns the hook and pumps its messages.
    thread: u32,
    held: Hotkey,
    /// Keys whose press was swallowed: only their releases are swallowed too. A release whose
    /// press went through must reach Windows, or the key stays held system-wide.
    swallowed: Vec<u32>,
    done: Box<dyn Fn(Option<Hotkey>) + Send>,
}

/// Starts recording. The hook lives on a thread of its own that owns no windows: hooked on the
/// native thread, key presses went missing whenever ScreenCut's own Settings window had focus.
pub fn start_recording(done: Box<dyn Fn(Option<Hotkey>) + Send>) {
    stop_recording();
    let (tx, rx) = std::sync::mpsc::channel::<Option<u32>>();
    let spawned = std::thread::Builder::new().name("screencut-recorder".into()).spawn(move || unsafe {
        let mut msg = MSG::default();
        // Creates the thread's message queue before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        let module = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).ok().map(|m| m.into());
        match SetWindowsHookExW(WH_KEYBOARD_LL, Some(record_proc), module, 0) {
            Ok(hook) => {
                let _ = tx.send(Some(windows::Win32::System::Threading::GetCurrentThreadId()));
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
                let _ = UnhookWindowsHookEx(hook);
            }
            Err(e) => {
                log::error!("hotkey recorder hook: {e}");
                let _ = tx.send(None);
            }
        }
    });
    match spawned.ok().and_then(|_| rx.recv().ok().flatten()) {
        Some(thread) => *RECORD.lock() = Some(Recorder { thread, held: Hotkey::default(), swallowed: Vec::new(), done }),
        None => done(None),
    }
}

/// Ends a recording with a combination seen elsewhere (the Settings page's own key events).
pub fn finish_with(h: Option<Hotkey>) {
    let rec = RECORD.lock().take();
    if let Some(rec) = rec {
        quit(rec.thread);
        (rec.done)(h);
    }
}

pub fn stop_recording() {
    if let Some(r) = RECORD.lock().take() {
        quit(r.thread);
    }
}

fn quit(thread: u32) {
    unsafe {
        let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
    }
}

unsafe extern "system" fn record_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, w, l);
    }
    let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
    let down = w.0 as u32 == WM_KEYDOWN || w.0 as u32 == WM_SYSKEYDOWN;
    let vk = k.vkCode;
    let mut finished: Option<(Option<Hotkey>, Box<dyn Fn(Option<Hotkey>) + Send>)> = None;
    {
        let mut g = RECORD.lock();
        let Some(r) = g.as_mut() else {
            return CallNextHookEx(None, code, w, l);
        };
        let is_mod = matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5);
        let set_mod = |r: &mut Recorder, on: bool| match vk {
            0x11 | 0xA2 | 0xA3 => r.held.ctrl = on,
            0x12 | 0xA4 | 0xA5 => r.held.alt = on,
            0x10 | 0xA0 | 0xA1 => r.held.shift = on,
            _ => r.held.win = on,
        };
        // PrintScreen often arrives as a release only, and counts as a press.
        if !down && vk != 0x2C {
            if is_mod {
                set_mod(r, false);
            }
            return match r.swallowed.iter().position(|&s| s == vk) {
                Some(i) => {
                    r.swallowed.swap_remove(i);
                    LRESULT(1)
                }
                None => CallNextHookEx(None, code, w, l),
            };
        }
        if down && !r.swallowed.contains(&vk) {
            r.swallowed.push(vk);
        }
        if is_mod {
            set_mod(r, true);
        } else if vk == 0x1B && down && !(r.held.ctrl || r.held.alt || r.held.shift || r.held.win) {
            // Esc alone cancels the recording.
            let rec = g.take().unwrap();
            quit(rec.thread);
            finished = Some((None, rec.done));
        } else {
            let mut h = r.held;
            h.vk = vk;
            // A modifier the hook missed went through to Windows, so its key state shows it held.
            let held = |k: VIRTUAL_KEY| GetAsyncKeyState(k.0 as i32) < 0;
            h.ctrl |= held(VK_CONTROL);
            h.alt |= held(VK_MENU);
            h.shift |= held(VK_SHIFT);
            h.win |= held(VK_LWIN) || held(VK_RWIN);
            let rec = g.take().unwrap();
            quit(rec.thread);
            finished = Some((Some(h), rec.done));
        }
    }
    if let Some((h, done)) = finished {
        done(h);
    }
    // Presses are swallowed while recording, so Win combinations do not open Start and
    // PrintScreen does not open the Snipping Tool.
    LRESULT(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trips_names() {
        // Names come back in Ctrl, Alt, Shift, Win order.
        for s in ["PrintScreen", "Shift+PrintScreen", "Ctrl+Shift+S", "Ctrl+Alt+F12", "Shift+Win+2", "Alt+`"] {
            let h = Hotkey::parse(s).unwrap();
            assert_eq!(h.to_string(), s);
        }
        assert_eq!(Hotkey::parse("ctrl+prtsc").unwrap().to_string(), "Ctrl+PrintScreen");
        assert!(Hotkey::parse("Ctrl+Shift").is_none());
        assert!(Hotkey::parse("A+B").is_none());
    }
}
