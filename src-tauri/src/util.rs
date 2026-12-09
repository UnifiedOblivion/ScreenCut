//! Small shared helpers: wide strings, a monotonic clock in milliseconds, the app's folders and a
//! file logger that never holds more than a few hundred KB.

use parking_lot::Mutex;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Milliseconds since an arbitrary fixed point, from the performance counter.
pub fn now_ms() -> f64 {
    static FREQ: OnceLock<f64> = OnceLock::new();
    let f = *FREQ.get_or_init(|| {
        let mut f = 0i64;
        unsafe {
            let _ = QueryPerformanceFrequency(&mut f);
        }
        f as f64
    });
    let mut c = 0i64;
    unsafe {
        let _ = QueryPerformanceCounter(&mut c);
    }
    c as f64 * 1000.0 / f
}

fn detect_portable_root(exe_dir: &Path, cli_portable: bool) -> Option<PathBuf> {
    let data = exe_dir.join("data");
    let marker = cli_portable
        || exe_dir.join("portable.txt").is_file()
        || exe_dir.join("portable").is_file()
        || data.join("settings.json").is_file();
    if !marker {
        return None;
    }
    std::fs::create_dir_all(&data).ok()?;
    Some(data)
}

/// In portable mode (a `portable.txt` or `portable` file beside the executable, `--portable`, or
/// an existing `data\settings.json` beside it), all app state lives under `<exe_dir>\data`.
pub fn portable_root() -> Option<&'static PathBuf> {
    static ROOT: OnceLock<Option<PathBuf>> = OnceLock::new();
    ROOT.get_or_init(|| {
        let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
        let cli = std::env::args().any(|a| a == "--portable");
        detect_portable_root(&exe_dir, cli)
    })
    .as_ref()
}

pub fn is_portable() -> bool {
    portable_root().is_some()
}

/// %APPDATA%\ScreenCut (or `<exe_dir>\data` in portable mode): settings.
pub fn config_dir() -> PathBuf {
    if let Some(root) = portable_root() {
        return root.clone();
    }
    let d = dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("ScreenCut");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// %LOCALAPPDATA%\ScreenCut (or `<exe_dir>\data` in portable mode): log and capture working copies.
pub fn data_dir() -> PathBuf {
    if let Some(root) = portable_root() {
        return root.clone();
    }
    let d = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("ScreenCut");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// WebView2 user-data folder when running in portable mode (`<exe_dir>\data\webview`), keeping
/// `%LOCALAPPDATA%` untouched. `None` lets Tauri use its standard installed location.
pub fn webview_data_dir() -> Option<PathBuf> {
    let root = portable_root()?;
    let d = root.join("webview");
    let _ = std::fs::create_dir_all(&d);
    Some(d)
}

pub fn cache_dir() -> PathBuf {
    let d = data_dir().join("captures");
    let _ = std::fs::create_dir_all(&d);
    d
}

struct FileLog {
    file: Mutex<Option<std::fs::File>>,
}

impl log::Log for FileLog {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        let line = format!("{} {:<5} {}\n", chrono::Local::now().format("%H:%M:%S%.3f"), r.level(), r.args());
        if cfg!(debug_assertions) {
            eprint!("{line}");
        }
        if let Some(f) = self.file.lock().as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }
    fn flush(&self) {}
}

pub fn init_log() {
    let path = data_dir().join("screencut.log");
    // Start fresh once the log passes 256 KB; it only ever holds timings and errors.
    if std::fs::metadata(&path).map(|m| m.len() > 256 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    let file = std::fs::OpenOptions::new().create(true).append(true).open(&path).ok();
    let logger: &'static FileLog = Box::leak(Box::new(FileLog { file: Mutex::new(file) }));
    let _ = log::set_logger(logger);
    log::set_max_level(log::LevelFilter::Info);
}

/// The ease Vellum calls --ease-out, cubic-bezier(0.16, 1, 0.3, 1), solved for y at time t.
pub fn ease_out(t: f64) -> f64 {
    bezier(0.16, 1.0, 0.3, 1.0, t)
}

/// Vellum's --ease-tactile, cubic-bezier(0.3, 1.32, 0.55, 1): a hair of overshoot.
pub fn ease_tactile(t: f64) -> f64 {
    bezier(0.3, 1.32, 0.55, 1.0, t)
}

/// Vellum's --ease-in, cubic-bezier(0.55, 0, 1, 0.45), for exits.
pub fn ease_in(t: f64) -> f64 {
    bezier(0.55, 0.0, 1.0, 0.45, t)
}

fn bezier(x1: f64, y1: f64, x2: f64, y2: f64, t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t == 0.0 || t == 1.0 {
        return t;
    }
    let cx = |s: f64| 3.0 * x1 * s * (1.0 - s).powi(2) + 3.0 * x2 * s * s * (1.0 - s) + s.powi(3);
    let cy = |s: f64| 3.0 * y1 * s * (1.0 - s).powi(2) + 3.0 * y2 * s * s * (1.0 - s) + s.powi(3);
    // Bisection on x(s) = t; 24 steps is far below a pixel at any size we animate.
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if cx(mid) < t {
            lo = mid
        } else {
            hi = mid
        }
    }
    cy((lo + hi) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eases_hit_their_ends() {
        for f in [ease_out, ease_tactile, ease_in] {
            assert_eq!(f(0.0), 0.0);
            assert_eq!(f(1.0), 1.0);
        }
        assert!(ease_out(0.5) > 0.8, "ease-out front-loads its motion");
        assert!((0..=100).any(|i| ease_tactile(i as f64 / 100.0) > 1.0), "tactile overshoots");
    }

    #[test]
    fn portable_mode_detects_markers_and_creates_data_dir() {
        let base = std::env::temp_dir().join(format!("screencut-portable-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();

        assert!(detect_portable_root(&base, false).is_none());
        assert_eq!(detect_portable_root(&base, true), Some(base.join("data")));
        assert!(base.join("data").is_dir());

        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("portable.txt"), "portable").unwrap();
        assert_eq!(detect_portable_root(&base, false), Some(base.join("data")));

        let _ = std::fs::remove_file(base.join("portable.txt"));
        std::fs::write(base.join("data").join("settings.json"), "{}").unwrap();
        assert_eq!(detect_portable_root(&base, false), Some(base.join("data")));

        let _ = std::fs::remove_dir_all(&base);
    }
}
