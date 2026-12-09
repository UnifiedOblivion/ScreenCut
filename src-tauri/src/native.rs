//! The native thread: one message-only window that receives the global shortcuts, and owns the
//! capture overlay and the thumbnails. It sleeps in GetMessage between events, so an idle
//! ScreenCut uses no CPU. Other threads hand it work with `post`.

use crate::capture::{self, Rect};
use crate::hotkey::{self, Action};
use crate::overlay::{self, Intent, Shot};
use crate::settings::{self, Settings};
use crate::thumb::{self, Event};
use crate::util::{now_ms, wide};
use crate::{clip, dnd, store};
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, OnceLock};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

type Job = Box<dyn FnOnce() + Send>;

static TX: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
static HWND_: AtomicIsize = AtomicIsize::new(0);
const WM_JOB: u32 = WM_APP + 1;

/// Runs `f` on the native thread.
pub fn post(f: impl FnOnce() + Send + 'static) {
    if let Some(tx) = TX.get() {
        let _ = tx.lock().send(Box::new(f));
        unsafe {
            let _ = PostMessageW(Some(hwnd()), WM_JOB, WPARAM(0), LPARAM(0));
        }
    }
}

fn hwnd() -> HWND {
    HWND(HWND_.load(Ordering::Relaxed) as *mut _)
}

/// Shortcut registration as Settings shows it.
#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyState {
    pub keys: String,
    pub ok: bool,
    pub error: Option<String>,
}

static STATE: Mutex<BTreeMap<String, HotkeyState>> = Mutex::new(BTreeMap::new());

pub fn hotkey_state() -> BTreeMap<String, HotkeyState> {
    STATE.lock().clone()
}

/// Windows 11's "Use the Print screen key to open screen capture". Missing means on (the
/// default on current builds).
pub fn print_screen_taken() -> bool {
    unsafe {
        let mut v: u32 = 1;
        let mut n = 4u32;
        let r = RegGetValueW(HKEY_CURRENT_USER, w!("Control Panel\\Keyboard"), w!("PrintScreenKeyForSnippingEnabled"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n));
        r.is_err() || v != 0
    }
}

pub fn windows_wants_calm() -> bool {
    let mut on = windows::core::BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
    !on.as_bool()
}

pub fn start() {
    let (tx, rx) = channel::<Job>();
    let _ = TX.set(Mutex::new(tx));
    let (ready_tx, ready_rx) = channel::<()>();
    std::thread::Builder::new()
        .name("screencut-native".into())
        .spawn(move || unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let _ = OleInitialize(None);
            dark_menus();
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let wc = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(wndproc), hInstance: hinst.into(), lpszClassName: w!("ScreenCutNative"), ..Default::default() };
            RegisterClassExW(&wc);
            let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("ScreenCutNative"), w!("ScreenCut"), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(hinst.into()), None).expect("message window");
            HWND_.store(h.0 as isize, Ordering::Relaxed);
            thumb::set_sink(Box::new(on_thumb));
            register_hotkeys(&settings::get());
            let _ = ready_tx.send(());
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.message == WM_JOB && msg.hwnd == h {
                    while let Ok(job) = rx.try_recv() {
                        job();
                    }
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .expect("native thread");
    let _ = ready_rx.recv();
}

/// Lets the thumbnail's context menu follow the dark theme (uxtheme's SetPreferredAppMode).
unsafe fn dark_menus() {
    if let Ok(ux) = LoadLibraryW(w!("uxtheme.dll")) {
        // Exported by ordinal only: 135 SetPreferredAppMode, 136 FlushMenuThemes.
        if let Some(f) = GetProcAddress(ux, windows::core::PCSTR(135 as *const u8)) {
            let set: extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            set(2); // ForceDark
        }
        if let Some(f) = GetProcAddress(ux, windows::core::PCSTR(136 as *const u8)) {
            let flush: extern "system" fn() = std::mem::transmute(f);
            flush();
        }
    }
}

/// (Re)registers every shortcut from settings and records what worked.
pub fn register_hotkeys(s: &Settings) {
    let h = hwnd();
    let mut st = STATE.lock();
    st.clear();
    for a in Action::ALL {
        unsafe {
            let _ = UnregisterHotKey(Some(h), a.id());
        }
        let keys = s.hotkeys.get(settings::action_key(a)).cloned().unwrap_or_default();
        let mut state = HotkeyState { keys: keys.clone(), ok: false, error: None };
        if let Some(hk) = s.hotkey(a) {
            match unsafe { RegisterHotKey(Some(h), a.id(), hk.modifiers(), hk.vk) } {
                Ok(()) => state.ok = true,
                Err(_) => {
                    state.error = Some(if hk.vk == 0x2C && print_screen_taken() {
                        "Windows is using Print Screen for the Snipping Tool".into()
                    } else {
                        "Another app is using this shortcut".into()
                    });
                    log::warn!("hotkey {keys}: registration failed");
                }
            }
        }
        st.insert(settings::action_key(a).to_string(), state);
    }
}

pub fn record_hotkey(done: impl Fn(Option<String>) + Send + 'static) {
    post(move || {
        // Shortcuts are off while recording, so pressing the current one records it instead
        // of starting a capture.
        for a in Action::ALL {
            unsafe {
                let _ = UnregisterHotKey(Some(hwnd()), a.id());
            }
        }
        hotkey::start_recording(Box::new(move |h| {
            done(h.map(|h| h.to_string()));
            post(|| register_hotkeys(&settings::get()));
        }));
    });
}

pub fn cancel_recording() {
    post(|| {
        hotkey::stop_recording();
        register_hotkeys(&settings::get());
    });
}

const TIMER_GPU: usize = 7;

/// Releases the GPU device `gpu::WARM_MS` after the last capture, so a repeat capture is fast and
/// an idle ScreenCut holds no device. Each call restarts the countdown.
pub fn gpu_cool_later() {
    unsafe {
        let _ = SetTimer(Some(hwnd()), TIMER_GPU, crate::gpu::WARM_MS, None);
    }
}

/// Drops the capture GPU device right away when the overlay is closed (called when opening the
/// editor so its webview and the capture D3D11 device are not both resident at once).
pub fn release_gpu_if_idle() {
    if overlay::is_open() {
        return;
    }
    unsafe {
        let _ = KillTimer(Some(hwnd()), TIMER_GPU);
    }
    crate::gpu::release();
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_TIMER && wp.0 == TIMER_GPU {
        if overlay::is_open() {
            return LRESULT(0);
        }
        let _ = KillTimer(Some(h), TIMER_GPU);
        crate::gpu::release();
        return LRESULT(0);
    }
    if msg == WM_HOTKEY {
        if let Some(a) = Action::from_id(wp.0 as i32) {
            run(a, now_ms());
        }
        return LRESULT(0);
    }
    DefWindowProcW(h, msg, wp, lp)
}

/// Starts an action. `t_key` is when the shortcut (or tray click) arrived.
pub fn run(a: Action, t_key: f64) {
    if overlay::is_open() {
        return;
    }
    // While recording, the record shortcut (and the tray) stops it; other captures still work.
    if a == Action::Record && crate::record::active() {
        crate::record::stop(true);
        return;
    }
    let s = settings::get();
    match a {
        Action::Capture => open_overlay(Intent::Capture, t_key),
        Action::Text => open_overlay(Intent::Text, t_key),
        Action::Record => open_overlay(Intent::Record, t_key),
        Action::Timer => {
            // Pressed again while counting: cancel.
            if crate::toast::counting() {
                crate::toast::cancel_countdown();
                return;
            }
            crate::toast::countdown(s.timer_secs, Box::new(|| run(Action::Capture, now_ms())));
        }
        Action::Screen => {
            let mut p = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut p);
            }
            let mons = capture::monitors();
            let Some(m) = capture::monitor_at(&mons, p.x, p.y).cloned() else { return };
            shoot(&[m.clone()], m.rect, 0.0, "screen", t_key);
        }
        Action::AllScreens => {
            let mons = capture::monitors();
            let Some(first) = mons.first() else { return };
            let all = mons.iter().skip(1).fold(first.rect, |a, m| Rect { l: a.l.min(m.rect.l), t: a.t.min(m.rect.t), r: a.r.max(m.rect.r), b: a.b.max(m.rect.b) });
            shoot(&mons, all, 0.0, "screen", t_key);
        }
        Action::Window => match front_window() {
            Some((r, corner)) => {
                let mons: Vec<_> = capture::monitors().into_iter().filter(|m| m.rect.intersect(&r).is_some()).collect();
                shoot(&mons, r, corner, "window", t_key);
            }
            None => run(Action::Screen, t_key),
        },
        Action::Repeat => match store::last_rect() {
            Some(r) => {
                // Only the monitors the region touches are captured.
                let mons: Vec<_> = capture::monitors().into_iter().filter(|m| m.rect.intersect(&r).is_some()).collect();
                shoot(&mons, r, 0.0, "region", t_key);
            }
            None => run(Action::Capture, t_key),
        },
        Action::Last => show_last(),
        Action::History => crate::app::open_history(),
    }
}

fn open_overlay(intent: Intent, t_key: f64) {
    let s = settings::get();
    let o = overlay::Opts { magnifier: s.magnifier, calm: s.calm(), intent, keys: overlay::Keys::from_settings(&s) };
    overlay::open(o, t_key, Box::new(|out| match out {
        overlay::Outcome::Shot(shot) => on_shot(shot, now_ms(), "release"),
        overlay::Outcome::Colour(rgb) => colour_picked(rgb),
        overlay::Outcome::Cancelled => {}
    }));
}

/// The window in front, as the overlay would frame it: its visible bounds, and the corner radius
/// Windows 11 draws when it is not maximised. None over the desktop or the taskbar.
fn front_window() -> Option<(Rect, f32)> {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() {
            return None;
        }
        let class = capture::class_name(h);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") || class.starts_with("ScreenCut") {
            return None;
        }
        let mut r = RECT::default();
        if windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(h, windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, std::mem::size_of::<RECT>() as u32).is_err() {
            let _ = GetWindowRect(h, &mut r);
        }
        let rect = Rect { l: r.left, t: r.top, r: r.right, b: r.bottom };
        if rect.w() < 8 || rect.h() < 8 {
            return None;
        }
        let mons = capture::monitors();
        let m = capture::monitor_at(&mons, rect.center().0, rect.center().1)?;
        let zoomed = IsZoomed(h).as_bool() || mons.iter().any(|m| m.rect == rect);
        Some((rect, if zoomed { 0.0 } else { 8.0 * m.scale }))
    }
}

/// Captures `r` without the overlay, from the monitors given.
fn shoot(mons: &[capture::Monitor], r: Rect, corner: f32, kind: &'static str, t_key: f64) {
    if mons.is_empty() {
        return;
    }
    let frame = capture::grab_frame(mons);
    gpu_cool_later();
    // A window partly off screen keeps square corners: its own corners are not in the picture.
    let corner = match &frame {
        Some(f) if r.intersect(&f.rect()) == Some(r) => corner,
        _ => 0.0,
    };
    if let Some(img) = frame.and_then(|f| f.crop(r, corner)) {
        on_shot(Shot { img, rect: r, kind, intent: Intent::Capture }, t_key, "shortcut");
    }
}

pub fn show_last() {
    let Some(id) = store::last() else { return };
    show_card(id);
}

/// Brings a capture's card back (Show last capture, a click in History).
pub fn show_card(id: u64) {
    if thumb::has(id) {
        return;
    }
    let s = settings::get();
    let video = store::with(id, |c| c.video.as_ref().map(|_| c.duration_ms)).flatten();
    if let (Some(img), Some(rect)) = (store::load_current(id), store::with(id, |c| c.rect)) {
        let mut o = thumb::Opts::from_settings(&s);
        o.video_ms = video;
        // A capture from an earlier session has no screen position: the pointer's monitor.
        let rect = if rect.w() > 0 && capture::monitors().iter().any(|m| m.rect.intersect(&rect).is_some()) { rect } else { pointer_rect() };
        thumb::show(id, &img, rect, o);
    }
}

fn pointer_rect() -> Rect {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    Rect { l: p.x, t: p.y, r: p.x + 1, b: p.y + 1 }
}

fn colour_picked(rgb: [u8; 3]) {
    let hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
    if clip::set_text(hwnd(), &hex) {
        let c = ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | rgb[2] as u32;
        crate::toast::show(format!("Copied {hex}"), crate::toast::Glyph::Swatch(c), 1800);
    }
}

pub fn copy_files(files: &[std::path::PathBuf]) {
    clip::set_files(hwnd(), files);
}

pub fn copy_text(text: String) -> bool {
    clip::set_text(hwnd(), &text)
}

/// Reads the text in an image and copies it, on a worker thread; reports on a toast.
pub fn copy_text_of(img: crate::capture::Image) {
    std::thread::spawn(move || {
        let r = crate::ocr::recognize(img);
        post(move || match r {
            Ok(lines) if lines.iter().any(|l| !l.text.trim().is_empty()) => {
                let text = crate::ocr::text_of(&lines);
                if copy_text(text.clone()) {
                    let words: usize = lines.iter().map(|l| l.words.len()).sum();
                    let msg = if lines.len() == 1 {
                        let t: String = text.chars().take(32).collect();
                        format!("Copied “{}{}”", t, if text.chars().count() > 32 { "…" } else { "" })
                    } else {
                        format!("Copied {} lines of text ({} words)", lines.len(), words)
                    };
                    crate::toast::show(msg, crate::toast::Glyph::Check, 2200);
                }
            }
            Ok(_) => crate::toast::show("No text found there", crate::toast::Glyph::Alert, 2000),
            Err(e) => crate::toast::show(e, crate::toast::Glyph::Alert, 3600),
        });
    });
}

fn on_shot(shot: Shot, t0: f64, from: &str) {
    match shot.intent {
        Intent::Capture => {}
        Intent::Text => return copy_text_of(shot.img),
        Intent::Pin => {
            // Pinned where it was taken; kept in History like any capture, but not copied or
            // saved: a pin is for looking at.
            let img = Arc::new(shot.img);
            let id = store::add(img.clone(), shot.rect, None, |_, _| {});
            crate::pin::show(Some(id), (*img).clone(), Some(shot.rect));
            return;
        }
        Intent::Record => return crate::record::start(shot.rect, shot.img),
    }
    let s = settings::get();
    if s.capture_sound {
        crate::sound::shutter();
    }
    let img = Arc::new(shot.img);
    let save_to = s.save_to_folder.then(|| std::path::PathBuf::from(&s.folder));
    let copy = s.copy_to_clipboard;
    let id = store::add(img.clone(), shot.rect, save_to, move |_, png| {
        if copy {
            // The PNG joins the DIB once encoded (it keeps transparent window corners).
            post(move || clip::add_png(hwnd(), &png));
        }
    });
    let t_store = now_ms();
    if s.show_thumbnail {
        thumb::show(id, &img, shot.rect, thumb::Opts::from_settings(&s));
    }
    let t_thumb = now_ms();
    if copy {
        clip::set(hwnd(), &img, None);
    }
    log::info!(
        "capture {} {}x{}: {from} to thumbnail first frame {:.1} ms (thumbnail {:.1}), clipboard {:.1} ms",
        shot.kind,
        img.w,
        img.h,
        t_thumb - t0,
        t_thumb - t_store,
        now_ms() - t_thumb
    );
    crate::app::emit_captured(id);
}

fn on_thumb(e: Event) {
    match e {
        Event::Prewarm(id) => crate::app::prewarm_editor(id),
        Event::Edit(id) => {
            thumb::set_editing(id, true);
            crate::app::open_editor(id);
        }
        Event::Copy(id) if store::with(id, |c| c.video.is_some()) == Some(true) => {
            if let Some(Some(v)) = store::with(id, |c| c.video.clone()) {
                if clip::set_files(hwnd(), &[v]) {
                    thumb::flash(id, "Copied");
                }
            }
        }
        Event::Play(id) => {
            if let Some(Some(v)) = store::with(id, |c| c.video.clone()) {
                open_url(&v.to_string_lossy());
            }
        }
        Event::CopyText(id) => {
            if let Some(img) = store::load_current(id) {
                copy_text_of(img);
            }
        }
        Event::Pin(id) => {
            if let Some(img) = store::load_current(id) {
                crate::pin::show(Some(id), img, None);
            }
        }
        Event::Copy(id) => {
            let png = store::with(id, |c| {
                c.wait_ready();
                c.current()
            })
            .and_then(|p| std::fs::read(p).ok());
            if let (Some(img), Some(png)) = (store::load_current(id), png) {
                if clip::set(hwnd(), &img, Some(&png)) {
                    thumb::flash(id, "Copied");
                }
            }
        }
        Event::Save(id) => {
            let folder = std::path::PathBuf::from(settings::get().folder);
            if store::save_copy(id, &folder).is_some() {
                thumb::flash(id, "Saved");
            }
        }
        Event::Reveal(id) => {
            if let Some(p) = store::with(id, |c| {
                c.wait_ready();
                c.drag_path()
            }) {
                let args = wide(&format!("/select,\"{}\"", p.display()));
                unsafe {
                    ShellExecuteW(None, w!("open"), w!("explorer.exe"), PCWSTR(args.as_ptr()), None, SW_SHOWNORMAL);
                }
            }
        }
        Event::Drag { id, hwnd: h, card, gx, gy } => {
            let Some(path) = store::with(id, |c| {
                c.wait_ready();
                c.drag_path()
            }) else {
                thumb::dropped(id, false, false);
                return;
            };
            let png = std::fs::read(&path).ok();
            let t = now_ms();
            let out = dnd::drag(h, &path, None, png.as_deref(), &card, gx, gy);
            log::info!("drag {:?} after {:.0} ms: {}", out, now_ms() - t, path.display());
            if !path.exists() {
                // The target moved the file away (Shift-drag into a folder): put the saved copy
                // back from the working copy, so the capture's own folder stays complete.
                let restored = store::with(id, |c| (c.current() != path).then(|| std::fs::copy(c.current(), &path).is_ok()));
                log::info!("drag: target moved the file; restored: {:?}", restored.flatten());
            }
            thumb::dropped(id, out == dnd::Outcome::Dropped, settings::get().close_after_drop);
        }
        Event::Closed(id) => store::forget(id),
    }
}

/// The editor applied an edit: the card shows it, and the clipboard follows if it still holds
/// this capture.
pub fn edit_applied(id: u64, img: capture::Image, png: Vec<u8>) {
    post(move || {
        if thumb::has(id) {
            thumb::update(id, &img);
        } else {
            let s = settings::get();
            let rect = store::with(id, |c| c.rect).filter(|r| r.w() > 0 && capture::monitors().iter().any(|m| m.rect.intersect(r).is_some())).unwrap_or_else(pointer_rect);
            thumb::show(id, &img, rect, thumb::Opts::from_settings(&s));
            thumb::set_editing(id, true);
        }
        if settings::get().copy_to_clipboard && clip::still_ours() {
            clip::set(hwnd(), &img, Some(&png));
        }
    });
}

pub fn editor_closed(id: u64) {
    post(move || {
        if thumb::has(id) {
            thumb::set_editing(id, false);
        }
    });
}

pub fn copy_capture(id: u64) {
    post(move || on_thumb(Event::Copy(id)));
}

pub fn open_url(url: &str) {
    let u = wide(url);
    unsafe {
        ShellExecuteW(None, w!("open"), PCWSTR(u.as_ptr()), None, None, SW_SHOWNORMAL);
    }
}

/// Windows' folder picker, opened at `current`. Runs on the calling thread, which it puts in a
/// single-threaded apartment for the dialog.
pub fn pick_folder(owner: Option<isize>, current: &str) -> Option<String> {
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let opts = dlg.GetOptions().ok()?;
        let _ = dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
        let w = wide(current);
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(w.as_ptr()), None) {
            let _ = dlg.SetFolder(&item);
        }
        let owner = owner.map(|h| HWND(h as *mut _));
        dlg.Show(owner).ok()?;
        let item = dlg.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
        s
    }
}

pub fn reveal(id: u64) {
    post(move || on_thumb(Event::Reveal(id)));
}
