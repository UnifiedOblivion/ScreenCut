//! Settings, stored as JSON in %APPDATA%\ScreenCut\settings.json. Every field has a default, so
//! an older or hand-edited file still loads.

use crate::hotkey::{Action, Hotkey};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Global action name -> shortcut ("" when unset).
    pub hotkeys: BTreeMap<String, String>,
    /// Keys inside ScreenCut: "capture.*" while the overlay is up, "editor.*" in the editor.
    /// "" when unset.
    pub keys: BTreeMap<String, String>,
    pub copy_to_clipboard: bool,
    pub save_to_folder: bool,
    /// Keeps the untouched original file when a saved capture is edited, writing the edit to a
    /// sibling "(edited)" file instead of overwriting it.
    pub keep_original: bool,
    pub folder: String,
    /// "png" or "jpg": the file a capture is saved and dragged as.
    pub format: String,
    /// JPEG quality, 50–100.
    pub jpg_quality: u8,
    /// The file name, with {date}, {time} and {size} filled in.
    pub name_pattern: String,
    pub show_thumbnail: bool,
    /// "right" or "left": the bottom corner the thumbnail sits in.
    pub corner: String,
    /// 0 keeps the thumbnail until it is closed.
    pub dismiss_secs: u32,
    pub close_after_drop: bool,
    pub magnifier: bool,
    /// A shutter click when a capture lands.
    pub capture_sound: bool,
    /// The self-timer's wait.
    pub timer_secs: u32,
    /// Days a capture stays in History (its working copy in the cache folder).
    pub history_days: u32,
    /// "mp4" or "gif".
    pub record_format: String,
    /// Frames per second for MP4 (GIF runs at 15).
    pub record_fps: u32,
    pub record_cursor: bool,
    /// Draws a ring where you click while recording.
    pub record_clicks: bool,
    /// Records what the PC plays alongside an MP4.
    pub record_audio: bool,
    pub record_folder: String,
    /// "system", "full" or "reduced".
    pub motion: String,
}

impl Default for Settings {
    fn default() -> Self {
        let mut hotkeys = BTreeMap::new();
        for a in Action::ALL {
            hotkeys.insert(action_key(a).to_string(), default_hotkey(a).to_string());
        }
        Settings {
            hotkeys,
            keys: default_keys(),
            copy_to_clipboard: true,
            save_to_folder: true,
            keep_original: false,
            folder: default_folder().to_string_lossy().into_owned(),
            format: "png".into(),
            jpg_quality: 90,
            name_pattern: DEFAULT_NAME.into(),
            show_thumbnail: true,
            corner: "right".into(),
            dismiss_secs: 8,
            close_after_drop: true,
            magnifier: true,
            capture_sound: true,
            timer_secs: 3,
            history_days: 7,
            record_format: "mp4".into(),
            record_fps: 30,
            record_cursor: true,
            record_clicks: true,
            record_audio: false,
            record_folder: default_record_folder().to_string_lossy().into_owned(),
            motion: "system".into(),
        }
    }
}

pub const DEFAULT_NAME: &str = "ScreenCut {date} at {time}";

pub fn action_key(a: Action) -> &'static str {
    match a {
        Action::Capture => "capture",
        Action::Screen => "screen",
        Action::Window => "window",
        Action::AllScreens => "allScreens",
        Action::Repeat => "repeat",
        Action::Text => "text",
        Action::Timer => "timer",
        Action::Record => "record",
        Action::Last => "last",
        Action::History => "history",
    }
}

pub fn default_hotkey(a: Action) -> &'static str {
    match a {
        // Ctrl+Shift+digit is free in Windows, browsers, VS Code, Slack, Teams and Discord;
        // PrintScreen is an opt-in because Windows 11 gives it to the Snipping Tool by default.
        Action::Capture => "Ctrl+Shift+4",
        Action::Screen => "Ctrl+Shift+3",
        Action::Repeat => "Ctrl+Shift+5",
        Action::Text => "Ctrl+Shift+2",
        Action::Record => "Ctrl+Shift+6",
        Action::Window | Action::AllScreens | Action::Timer | Action::Last | Action::History => "",
    }
}

/// Keys inside ScreenCut. Single letters while capturing and for the editor's tools, as in
/// Photoshop and Figma; Ctrl combinations for the editor's commands.
pub const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("capture.screen", "Space"),
    ("capture.window", "Enter"),
    ("capture.magnifier", "M"),
    ("capture.colour", "C"),
    ("capture.text", "T"),
    ("capture.pin", "P"),
    ("editor.select", "V"),
    ("editor.arrow", "A"),
    ("editor.line", "L"),
    ("editor.rect", "R"),
    ("editor.ellipse", "E"),
    ("editor.text", "T"),
    ("editor.step", "N"),
    ("editor.highlight", "H"),
    ("editor.pen", "P"),
    ("editor.spotlight", "S"),
    ("editor.redact", "B"),
    ("editor.crop", "C"),
    ("editor.background", "G"),
    ("editor.smaller", "["),
    ("editor.larger", "]"),
    ("editor.undo", "Ctrl+Z"),
    ("editor.redo", "Ctrl+Y"),
    ("editor.duplicate", "Ctrl+D"),
    ("editor.copy", "Ctrl+C"),
    ("editor.save", "Ctrl+S"),
    ("editor.pin", "Ctrl+P"),
    // Not Ctrl+Shift+C: the editor's web view keeps it (and Ctrl+Shift+E, Ctrl+G) for itself.
    ("editor.copyText", "Ctrl+Shift+T"),
    ("editor.autoRedact", "Ctrl+Shift+R"),
    ("editor.done", "Enter"),
    ("editor.fit", "Ctrl+0"),
    ("editor.actual", "Ctrl+1"),
    ("editor.zoomIn", "Ctrl+="),
    ("editor.zoomOut", "Ctrl+-"),
    ("editor.compare", "\\"),
];

pub fn default_keys() -> BTreeMap<String, String> {
    DEFAULT_KEYS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub fn default_folder() -> PathBuf {
    if let Some(root) = crate::util::portable_root() {
        return root.join("Screenshots");
    }
    dirs::picture_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default()).join("ScreenCut")
}

pub fn default_record_folder() -> PathBuf {
    if let Some(root) = crate::util::portable_root() {
        return root.join("Recordings");
    }
    dirs::video_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default()).join("ScreenCut")
}

impl Settings {
    pub fn hotkey(&self, a: Action) -> Option<Hotkey> {
        self.hotkeys.get(action_key(a)).and_then(|s| Hotkey::parse(s))
    }
    /// A key inside ScreenCut ("capture.colour"), parsed.
    pub fn key(&self, id: &str) -> Option<Hotkey> {
        self.keys.get(id).and_then(|s| Hotkey::parse(s))
    }
    /// Fills in what an older file does not have: a shortcut added since keeps its default
    /// rather than reading as cleared, and out-of-range values come back to theirs.
    fn complete(mut self) -> Self {
        for a in Action::ALL {
            self.hotkeys.entry(action_key(a).to_string()).or_insert_with(|| default_hotkey(a).to_string());
        }
        for (k, v) in DEFAULT_KEYS {
            self.keys.entry(k.to_string()).or_insert_with(|| v.to_string());
        }
        // An early build's default that the editor's web view never passes on.
        if self.keys.get("editor.copyText").map(String::as_str) == Some("Ctrl+Shift+C") {
            self.keys.insert("editor.copyText".into(), "Ctrl+Shift+T".into());
        }
        let d = Settings::default();
        if !matches!(self.format.as_str(), "png" | "jpg") {
            self.format = d.format;
        }
        self.jpg_quality = self.jpg_quality.clamp(50, 100);
        if self.name_pattern.trim().is_empty() {
            self.name_pattern = d.name_pattern;
        }
        if !matches!(self.timer_secs, 3 | 5 | 10) {
            self.timer_secs = 3;
        }
        if self.history_days == 0 {
            self.history_days = 7;
        }
        if !matches!(self.record_format.as_str(), "mp4" | "gif") {
            self.record_format = d.record_format;
        }
        if !matches!(self.record_fps, 30 | 60) {
            self.record_fps = 30;
        }
        if self.record_folder.trim().is_empty() {
            self.record_folder = d.record_folder;
        }
        self
    }
    pub fn calm(&self) -> bool {
        match self.motion.as_str() {
            "reduced" => true,
            "full" => false,
            _ => crate::native::windows_wants_calm(),
        }
    }
}

static SETTINGS: RwLock<Option<Settings>> = RwLock::new(None);

fn path() -> PathBuf {
    crate::util::config_dir().join("settings.json")
}

pub fn load() -> Settings {
    let s = std::fs::read_to_string(path())
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .unwrap_or_default()
        .complete();
    *SETTINGS.write() = Some(s.clone());
    s
}

pub fn get() -> Settings {
    if let Some(s) = SETTINGS.read().as_ref() {
        return s.clone();
    }
    load()
}

pub fn set(s: Settings) {
    let s = s.complete();
    if let Ok(t) = serde_json::to_string_pretty(&s) {
        let tmp = path().with_extension("json.tmp");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, path());
        }
    }
    *SETTINGS.write() = Some(s);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_file_fills_defaults() {
        let s: Settings = serde_json::from_str(r#"{"dismissSecs": 0}"#).unwrap();
        assert_eq!(s.dismiss_secs, 0);
        assert!(s.copy_to_clipboard);
        assert_eq!(s.hotkey(Action::Capture), Hotkey::parse("Ctrl+Shift+4"));
    }

    #[test]
    fn older_file_keeps_new_defaults() {
        // A v0.1 file lists only the first four shortcuts, one of them cleared.
        let s: Settings = serde_json::from_str(r#"{"hotkeys": {"capture": "Ctrl+Shift+4", "screen": "", "repeat": "Ctrl+Shift+5", "last": ""}}"#).unwrap();
        let s = s.complete();
        assert_eq!(s.hotkeys["screen"], "");
        assert_eq!(s.hotkeys["text"], "Ctrl+Shift+2");
        assert_eq!(s.keys["editor.arrow"], "A");
        assert_eq!(s.format, "png");
    }

    #[test]
    fn default_keys_parse() {
        for (id, k) in DEFAULT_KEYS {
            assert!(Hotkey::parse(k).is_some(), "{id}: {k}");
        }
    }
}
