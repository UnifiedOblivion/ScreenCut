//! ScreenCut by OblivionForge. A tray app with no windows at rest: the native thread (native.rs)
//! answers the shortcuts and draws the capture overlay and thumbnails; the editor and Settings are
//! webviews created when opened and destroyed when closed.

mod capture;
mod clip;
mod dnd;
mod gfx;
mod gpu;
mod hotkey;
mod native;
mod ocr;
mod overlay;
mod pin;
mod record;
mod settings;
mod sound;
mod store;
mod thumb;
mod toast;
mod update;
mod util;

use hotkey::Action;
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};

static APP: OnceLock<AppHandle> = OnceLock::new();

/// Browser features and separate GPU process the editor, Settings and History never need, off to
/// keep WebView2 light (~59% less private memory and ~100 MB less working set with the editor
/// open, while software Skia keeps 2D canvas drawing and blur redactions fast and identical).
const BROWSER_ARGS: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,",
    "OptimizationHints,MediaRouter,SpareRendererForSitePerProcess,",
    "BackForwardCache,PaintHolding,HardwareMediaKeyHandling,GlobalMediaControls,",
    "AutofillServerCommunication,SafeBrowsing,msEdgeCollections,",
    "msEdgeShoppingAssistant,msEdgeSidebarV2 ",
    "--disable-background-networking --disable-component-update ",
    "--disable-sync --disable-extensions ",
    "--disable-gpu --disable-software-rasterizer --in-process-gpu ",
    "--num-raster-threads=1 --renderer-process-limit=1 ",
    "--disk-cache-size=1 --media-cache-size=1 ",
    "--js-flags=--optimize-for-size"
);

/// Puts a newly built WebView2 window into low-memory mode and turns off browser features
/// ScreenCut's windows never use (autofill, password autosave, swipe/pinch chrome, status bar).
fn configure_webview(w: &tauri::WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Settings4, ICoreWebView2Settings5, ICoreWebView2Settings6, ICoreWebView2_19,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    };
    use windows::core::Interface;

    let _ = w.with_webview(|wv| unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else { return };
        if let Ok(wv19) = core.cast::<ICoreWebView2_19>() {
            let _ = wv19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
        }
        if let Ok(s) = core.Settings() {
            let _ = s.SetIsStatusBarEnabled(false);
            let _ = s.SetIsZoomControlEnabled(false);
            let _ = s.SetIsBuiltInErrorPageEnabled(false);
            #[cfg(not(debug_assertions))]
            let _ = s.SetAreDevToolsEnabled(false);
            if let Ok(s4) = s.cast::<ICoreWebView2Settings4>() {
                let _ = s4.SetIsGeneralAutofillEnabled(false);
                let _ = s4.SetIsPasswordAutosaveEnabled(false);
            }
            if let Ok(s5) = s.cast::<ICoreWebView2Settings5>() {
                let _ = s5.SetIsPinchZoomEnabled(false);
            }
            if let Ok(s6) = s.cast::<ICoreWebView2Settings6>() {
                let _ = s6.SetIsSwipeNavigationEnabled(false);
            }
        }
    });
}

pub mod app {
    use super::*;

    #[derive(Default)]
    pub(crate) struct Editor {
        /// The capture the page has loaded and drawn.
        pub loaded: Option<u64>,
        /// The capture the user asked to see; the window shows once it is loaded.
        pub want: Option<u64>,
        pub shown: bool,
        /// True while a thread is constructing the WebView2 window, preventing concurrent builds.
        pub building: bool,
        /// Monotonic generation so a stale prewarm timer never destroys a newer editor window.
        pub gen: u64,
    }
    pub(crate) static EDITOR: Mutex<Editor> = Mutex::new(Editor { loaded: None, want: None, shown: false, building: false, gen: 0 });

    pub fn emit_captured(id: u64) {
        if let Some(app) = APP.get() {
            let _ = app.emit("screencut://captured", id);
        }
    }

    pub fn open_history() {
        if let Some(app) = APP.get() {
            super::open_history_window(app);
        }
    }

    /// The tray's "Unlock pinned images" follows whether any pin is locked.
    pub fn pins_changed() {
        let locked = crate::pin::any_locked();
        if let Some(t) = super::TRAY.get() {
            let _ = t.unlock.set_enabled(locked);
        }
    }

    /// The tray's record item reads "Stop recording" while one runs.
    pub fn recording_changed(on: bool) {
        if let Some(app) = APP.get() {
            if let Some(t) = super::TRAY.get() {
                let _ = t.record.set_text(super::tray_label(super::Action::Record, if on { "Stop recording" } else { "Record screen" }));
            }
            if let Some(tray) = app.tray_by_id("tray") {
                let _ = tray.set_tooltip(Some(if on { "ScreenCut: recording (click to stop)" } else { "ScreenCut" }));
            }
        }
    }

    /// The tray's update item switches between "Check for updates" and "Update available (vX.Y.Z)…".
    pub fn update_available_changed(version: Option<&str>) {
        if let Some(t) = super::TRAY.get() {
            let label = match version {
                Some(v) => format!("Update available ({v})…"),
                None => "Check for updates…".to_string(),
            };
            let _ = t.update.set_text(label);
        }
    }

    fn build_editor(app: &AppHandle, id: u64) -> bool {
        let mut b = WebviewWindowBuilder::new(app, "editor", WebviewUrl::App(format!("editor.html#{id}").into()))
            .title("ScreenCut")
            .inner_size(1040.0, 720.0)
            // The header's tools, actions and window buttons need 880 px in compact form.
            .min_inner_size(880.0, 480.0)
            .decorations(false)
            .shadow(true)
            .theme(Some(tauri::Theme::Dark))
            .background_color(tauri::window::Color(10, 10, 11, 255))
            .additional_browser_args(BROWSER_ARGS)
            .disable_drag_drop_handler()
            .visible(false);
        if let Some(dir) = util::webview_data_dir() {
            b = b.data_directory(dir);
        }
        match b.build() {
            Ok(w) => {
                super::configure_webview(&w);
                true
            }
            Err(e) => {
                log::error!("editor window: {e}");
                false
            }
        }
    }

    /// The pointer reached a thumbnail's Edit button: start the editor's webview hidden so a click
    /// shows it straight away. Unused, it is destroyed again after 15 seconds.
    pub fn prewarm_editor(id: u64) {
        let Some(app) = APP.get().cloned() else { return };
        std::thread::spawn(move || {
            let my_gen = {
                let mut st = EDITOR.lock();
                if st.building || app.get_webview_window("editor").is_some() {
                    return;
                }
                st.gen += 1;
                st.loaded = None;
                st.want = None;
                st.shown = false;
                st.building = true;
                st.gen
            };
            let ok = build_editor(&app, id);
            {
                let mut st = EDITOR.lock();
                st.building = false;
                if !ok {
                    return;
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(15));
            let should_destroy = {
                let st = EDITOR.lock();
                st.gen == my_gen && !st.shown && st.want.is_none()
            };
            if should_destroy {
                if let Some(w) = app.get_webview_window("editor") {
                    let _ = w.destroy();
                }
            }
        });
    }

    pub fn open_editor(id: u64) {
        let Some(app) = APP.get().cloned() else { return };
        // Free the capture D3D11 device immediately so it does not overlap with the editor.
        native::post(native::release_gpu_if_idle);
        std::thread::spawn(move || {
            let (loaded, prev, need_build) = {
                let mut st = EDITOR.lock();
                // The capture the editor shows, or was about to show if it has not loaded yet.
                let prev = st.want.or(st.loaded);
                st.want = Some(id);
                let has_win = app.get_webview_window("editor").is_some();
                let need_build = !st.building && !has_win;
                if need_build {
                    st.gen += 1;
                    st.loaded = None;
                    st.shown = false;
                    st.building = true;
                }
                (st.loaded, prev, need_build)
            };
            // The editor moves to another capture: that card is no longer being edited.
            if let Some(prev) = prev.filter(|&p| p != id) {
                native::editor_closed(prev);
            }
            if need_build {
                build_editor(&app, id);
                EDITOR.lock().building = false;
                return;
            }
            if let Some(w) = app.get_webview_window("editor") {
                if loaded == Some(id) {
                    show_editor(&app, &w, id);
                } else if loaded.is_some() {
                    let _ = w.emit("screencut://load", id);
                }
                // Otherwise the page is still booting; `editor_ready` will show or redirect to `want`.
            }
        });
    }

    /// Sizes the editor to the capture (within 90% of the monitor it was taken on), centres it
    /// there and shows it.
    pub(crate) fn show_editor(_app: &AppHandle, w: &tauri::WebviewWindow, id: u64) {
        let (rect, iw, ih) = store::with(id, |c| (c.rect, c.w, c.h)).unwrap_or_default();
        let mons = capture::monitors();
        let (cx, cy) = rect.center();
        if let Some(m) = capture::monitor_at(&mons, cx, cy) {
            let s = m.scale as f64;
            // The 88px left tool rail plus the stage's margin round the image.
            let chrome_w = (88.0 + 2.0 * 32.0) * s;
            // The 44px top bar and the 40px context strip, plus the stage's margin round the image.
            let chrome_h = (44.0 + 40.0 + 2.0 * 32.0) * s;
            // The thumbnail column (card plus its margins) stays uncovered, so the card can still
            // be dragged out while the editor is open.
            let column = crate::thumb::column_width() * s;
            let left = settings::get().corner == "left";
            let (area_l, area_w) = if left { (m.work.l as f64 + column, m.work.w() as f64 - column) } else { (m.work.l as f64, m.work.w() as f64 - column) };
            let max_w = (area_w - 32.0 * s).max(960.0 * s);
            let max_h = m.work.h() as f64 * 0.9;
            let ww = (iw as f64 + chrome_w).clamp(960.0 * s, max_w);
            let wh = (ih as f64 + chrome_h).clamp(540.0 * s, max_h);
            let x = (area_l + (area_w - ww) / 2.0).max(m.work.l as f64);
            let y = m.work.t as f64 + (m.work.h() as f64 - wh) / 2.0;
            if !EDITOR.lock().shown {
                let _ = w.set_size(PhysicalSize::new(ww.round() as u32, wh.round() as u32));
                let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
            }
        }
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        EDITOR.lock().shown = true;
    }
}

// ---------------------------------------------------------------------------------------------
// Commands

#[tauri::command]
fn get_settings() -> settings::Settings {
    settings::get()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HotkeyReport {
    hotkeys: BTreeMap<String, native::HotkeyState>,
    print_screen_taken: bool,
}

fn report() -> HotkeyReport {
    HotkeyReport { hotkeys: native::hotkey_state(), print_screen_taken: native::print_screen_taken() }
}

#[tauri::command]
fn set_settings(s: settings::Settings) -> HotkeyReport {
    let old = settings::get();
    settings::set(s.clone());
    if s.capture_sound && !old.capture_sound {
        // Turning it on plays it once, so you hear what you chose.
        sound::shutter();
    }
    if old.hotkeys != s.hotkeys {
        let (tx, rx) = std::sync::mpsc::channel();
        native::post(move || {
            native::register_hotkeys(&s);
            let _ = tx.send(());
        });
        let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
        refresh_tray();
    }
    if old.history_days != settings::get().history_days {
        std::thread::spawn(store::sweep);
    }
    report()
}

/// Every setting at its default, for Settings' Reset buttons.
#[tauri::command]
fn default_settings() -> settings::Settings {
    settings::Settings::default()
}

/// The words in a capture's original image, with their boxes, for the editor's Copy text and
/// auto-redact.
#[tauri::command]
async fn ocr_lines(id: u64, second: Option<bool>) -> Result<Vec<ocr::Line>, String> {
    let second = second.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || {
        let p = store::with(id, |c| {
            c.wait_ready();
            c.original()
        })
        .ok_or_else(|| "That capture is no longer open.".to_string())?;
        let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
        let img = capture::decode_png(&bytes).ok_or_else(|| "The capture could not be read.".to_string())?;
        if second {
            ocr::recognize_second(img)
        } else {
            ocr::recognize(img)
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn copy_text(text: String) -> bool {
    let (tx, rx) = std::sync::mpsc::channel();
    native::post(move || {
        let _ = tx.send(native::copy_text(text));
    });
    rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or(false)
}

/// Pins a capture's current image (from the editor or History).
#[tauri::command]
fn pin_capture(id: u64) {
    native::post(move || {
        if let Some(img) = store::load_current(id) {
            pin::show(Some(id), img, None);
        }
    });
}

#[tauri::command]
async fn history_list() -> Vec<store::Entry> {
    tauri::async_runtime::spawn_blocking(store::list).await.unwrap_or_default()
}

#[tauri::command]
async fn history_thumb(id: u64) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || store::thumb_png(id))
        .await
        .map_err(|e| e.to_string())?
        .map(tauri::ipc::Response::new)
        .ok_or_else(|| "missing".into())
}

/// What History's buttons do with a capture.
#[tauri::command]
fn history_act(id: u64, what: String) {
    match what.as_str() {
        "show" => native::post(move || native::show_card(id)),
        "edit" => {
            if store::with(id, |c| c.video.clone()).flatten().is_some() {
                native::post(move || native::show_card(id));
            } else {
                app::open_editor(id);
            }
        }
        "play" => {
            if let Some(Some(v)) = store::with(id, |c| c.video.clone()) {
                native::open_url(&v.to_string_lossy());
            }
        }
        "copy" => native::copy_capture(id),
        "pin" => pin_capture(id),
        "text" => native::post(move || {
            if let Some(img) = store::load_current(id) {
                native::copy_text_of(img);
            }
        }),
        "reveal" => native::reveal(id),
        "delete" => {
            native::post(move || thumb::close(id));
            store::delete(id);
        }
        _ => {}
    }
}

#[tauri::command]
fn history_clear() {
    let (tx, rx) = std::sync::mpsc::channel();
    native::post(move || {
        let _ = tx.send(thumb::ids());
    });
    let mut keep = rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or_default();
    if let Some(id) = { let e = app::EDITOR.lock(); e.want.or(e.loaded) } {
        keep.push(id);
    }
    store::clear(&keep);
}

/// Async on purpose: a synchronous command that builds a webview window waits on the main thread
/// the window needs, and the window never loads (Tauri on Windows).
#[tauri::command]
async fn open_history() {
    app::open_history();
}

#[tauri::command]
async fn choose_folder(window: tauri::WebviewWindow, current: String) -> Option<String> {
    let owner = window.hwnd().ok().map(|h| h.0 as isize);
    // The dialog runs on a thread of its own (it needs a single-threaded apartment), so the
    // webviews keep drawing while it is open.
    std::thread::spawn(move || native::pick_folder(owner, &current)).join().ok().flatten()
}

#[tauri::command]
fn hotkey_report() -> HotkeyReport {
    report()
}

#[tauri::command]
fn record_hotkey(window: tauri::WebviewWindow) {
    native::record_hotkey(move |keys| {
        let _ = window.emit("screencut://recorded", keys);
    });
}

#[tauri::command]
fn cancel_record() {
    native::cancel_recording();
}

/// The Settings page saw a key the recorder's hook did not swallow, so it completes the
/// recording with the combination it saw (`vk` is the Windows virtual-key code).
#[tauri::command]
fn finish_record(ctrl: bool, alt: bool, shift: bool, win: bool, vk: u32) {
    hotkey::finish_with(Some(hotkey::Hotkey { ctrl, alt, shift, win, vk }));
}

#[tauri::command]
fn start_capture() {
    // From Settings' "Try it": give its click a moment to finish first.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(120));
        native::post(|| native::run(Action::Capture, util::now_ms()));
    });
}

#[tauri::command]
fn open_keyboard_settings() {
    native::open_url("ms-settings:easeofaccess-keyboard");
}

#[tauri::command]
fn open_releases() {
    native::open_url("https://github.com/UnifiedOblivion/ScreenCut/releases/latest");
}

#[tauri::command]
fn open_folder(path: String) {
    let _ = std::fs::create_dir_all(&path);
    native::open_url(&path);
}

#[tauri::command]
fn default_folder() -> String {
    settings::default_folder().to_string_lossy().into_owned()
}

#[tauri::command]
fn capture_info(id: u64) -> Result<store::Info, String> {
    store::with(id, |c| c.info()).ok_or_else(|| "That capture is no longer open.".into())
}

/// The capture's pixels for the editor, as PNG bytes. `which` is "original" (what edits are
/// drawn over) or "current".
#[tauri::command]
async fn capture_png(id: u64, which: String) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = store::with(id, |c| {
            c.wait_ready();
            if which == "current" {
                c.current()
            } else {
                c.original()
            }
        })
        .ok_or_else(|| "That capture is no longer open.".to_string())?;
        std::fs::read(p).map(tauri::ipc::Response::new).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The editor applies its result: the PNG arrives as the raw request body, the capture id and
/// the annotation document in headers-free JSON sent just before (`set_doc`).
#[tauri::command]
async fn apply_edit(request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let id: u64 = request.headers().get("x-capture").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).ok_or("missing capture id")?;
    let tauri::ipc::InvokeBody::Raw(png) = request.body() else { return Err("expected PNG bytes".into()) };
    let png = png.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let doc = PENDING_DOC.lock().remove(&id);
        let t = util::now_ms();
        let img = store::apply_edit(id, doc, &png)?;
        log::info!("edit applied to {id}: {}x{} in {:.0} ms", img.w, img.h, util::now_ms() - t);
        native::edit_applied(id, img, png);
        // History shows the edited image.
        app::emit_captured(id);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

static PENDING_DOC: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());

#[tauri::command]
fn set_doc(id: u64, doc: String) {
    PENDING_DOC.lock().insert(id, doc);
}

#[tauri::command]
fn copy_capture(id: u64) {
    native::copy_capture(id);
}

/// Writes the current image to the settings folder (a no-op when it is already saved there).
#[tauri::command]
async fn save_capture(id: u64) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let folder = std::path::PathBuf::from(settings::get().folder);
        store::save_copy(id, &folder).map(|p| p.to_string_lossy().into_owned()).ok_or_else(|| "Could not write to the folder.".into())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn reveal_capture(id: u64) {
    native::reveal(id);
}

#[tauri::command]
fn editor_ready(app: AppHandle, window: tauri::WebviewWindow, id: u64) {
    let want = {
        let mut st = app::EDITOR.lock();
        st.loaded = Some(id);
        st.want
    };
    match want {
        Some(w_id) if w_id == id => app::show_editor(&app, &window, id),
        // The user clicked a different capture while the prewarmed editor was booting: redirect it
        // immediately so the window never stays stuck hidden.
        Some(w_id) => {
            let _ = window.emit("screencut://load", w_id);
        }
        None => {}
    }
}

#[tauri::command]
fn editor_close(window: tauri::WebviewWindow) {
    // Destroyed, not hidden: the webview's memory goes back as soon as the editor closes.
    let _ = window.destroy();
}

/// Async for the same reason as `open_history`. Optional `section` jumps straight to that tab
/// (e.g. `"general"` from an Update available button).
#[tauri::command]
async fn open_settings(app: AppHandle, section: Option<String>) {
    open_settings_window(&app, section.as_deref());
}

fn open_settings_window(app: &AppHandle, section: Option<&str>) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(sec) = section {
            let _ = w.emit("screencut://settings-section", sec);
        }
        return;
    }
    let url = match section {
        Some(sec) => format!("settings.html#{sec}"),
        None => "settings.html".to_string(),
    };
    let mut b = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title("ScreenCut Settings")
        .inner_size(920.0, 720.0)
        .min_inner_size(720.0, 520.0)
        .decorations(false)
        .shadow(true)
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::window::Color(10, 10, 11, 255))
        .additional_browser_args(BROWSER_ARGS)
        .disable_drag_drop_handler()
        .center()
        .visible(false);
    if let Some(dir) = util::webview_data_dir() {
        b = b.data_directory(dir);
    }
    match b.build() {
        Ok(w) => configure_webview(&w),
        Err(e) => log::error!("settings window: {e}"),
    }
}

#[tauri::command]
fn window_ready(window: tauri::WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Stats {
    working_set_mb: f64,
    private_mb: f64,
}

#[tauri::command]
fn app_stats() -> Stats {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS_EX { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    unsafe {
        let _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as _, c.cb);
    }
    Stats { working_set_mb: c.WorkingSetSize as f64 / 1048576.0, private_mb: c.PrivateUsage as f64 / 1048576.0 }
}

/// The tray menu's items whose text or state changes.
struct Tray {
    items: Vec<(Action, &'static str, MenuItem<tauri::Wry>)>,
    record: MenuItem<tauri::Wry>,
    unlock: MenuItem<tauri::Wry>,
    update: MenuItem<tauri::Wry>,
}

static TRAY: OnceLock<Tray> = OnceLock::new();

/// "Capture screen\tCtrl+Shift+3": a menu label with its shortcut, right-aligned by Windows.
fn tray_label(a: Action, text: &str) -> String {
    let k = settings::get().hotkeys.get(settings::action_key(a)).cloned().unwrap_or_default();
    if k.is_empty() {
        text.to_string()
    } else {
        format!("{text}\t{}", k.replace("PrintScreen", "PrtScn"))
    }
}

/// Shortcuts changed in Settings: the menu shows the new keys.
fn refresh_tray() {
    if let Some(t) = TRAY.get() {
        for (a, text, item) in &t.items {
            let _ = item.set_text(tray_label(*a, text));
        }
        let _ = t.record.set_text(tray_label(Action::Record, if record::active() { "Stop recording" } else { "Record screen" }));
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, a: Action, text: &'static str| -> tauri::Result<(Action, &'static str, MenuItem<tauri::Wry>)> { Ok((a, text, MenuItem::with_id(app, id, tray_label(a, text), true, None::<&str>)?)) };
    let items = vec![
        item("capture", Action::Capture, "Capture area or window")?,
        item("screen", Action::Screen, "Capture screen")?,
        item("allScreens", Action::AllScreens, "Capture all screens")?,
        item("repeat", Action::Repeat, "Capture last area again")?,
        item("text", Action::Text, "Copy text from screen")?,
        item("timer", Action::Timer, "Capture with self-timer")?,
        item("last", Action::Last, "Show last capture")?,
        item("history", Action::History, "History…")?,
    ];
    let record_i = MenuItem::with_id(app, "record", tray_label(Action::Record, "Record screen"), true, None::<&str>)?;
    let unlock = MenuItem::with_id(app, "unlock", "Unlock pinned images", false, None::<&str>)?;
    let update_i = MenuItem::with_id(app, "update", "Check for updates…", true, None::<&str>)?;
    let settings_i = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit ScreenCut", true, None::<&str>)?;
    let seps: Vec<_> = (0..4).map(|_| PredefinedMenuItem::separator(app)).collect::<tauri::Result<_>>()?;
    let it = |i: usize| &items[i].2;
    let menu = Menu::with_items(
        app,
        &[it(0), it(1), it(2), it(3), &seps[0], it(4), it(5), &record_i, &seps[1], it(6), it(7), &unlock, &seps[2], &update_i, &settings_i, &quit],
    )?;
    let _ = &seps[3];
    TrayIconBuilder::with_id("tray")
        .icon(app.default_window_icon().cloned().expect("icon"))
        .tooltip("ScreenCut")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| {
            let run_after = |a: Action| {
                // Let the menu close before the screen is frozen.
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    native::post(move || native::run(a, util::now_ms()));
                });
            };
            match e.id.as_ref() {
                "capture" => run_after(Action::Capture),
                "screen" => run_after(Action::Screen),
                "allScreens" => run_after(Action::AllScreens),
                "repeat" => run_after(Action::Repeat),
                "text" => run_after(Action::Text),
                "timer" => run_after(Action::Timer),
                "record" => run_after(Action::Record),
                "last" => native::post(native::show_last),
                "history" => open_history_window(app),
                "unlock" => native::post(pin::unlock_all),
                "update" => open_settings_window(app, Some("general")),
                "settings" => open_settings_window(app, None),
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|_, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                std::thread::spawn(|| {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    // While recording, a click on the tray stops it.
                    native::post(|| native::run(if record::active() { Action::Record } else { Action::Capture }, util::now_ms()));
                });
            }
        })
        .build(app)?;
    let _ = TRAY.set(Tray { items, record: record_i, unlock, update: update_i });
    Ok(())
}

fn open_history_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("history") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        let _ = w.emit("screencut://history-refresh", ());
        return;
    }
    let mut b = WebviewWindowBuilder::new(app, "history", WebviewUrl::App("history.html".into()))
        .title("ScreenCut History")
        .inner_size(980.0, 700.0)
        .min_inner_size(640.0, 440.0)
        .decorations(false)
        .shadow(true)
        .theme(Some(tauri::Theme::Dark))
        .background_color(tauri::window::Color(10, 10, 11, 255))
        .additional_browser_args(BROWSER_ARGS)
        .disable_drag_drop_handler()
        .center()
        .visible(false);
    if let Some(dir) = util::webview_data_dir() {
        b = b.data_directory(dir);
    }
    match b.build() {
        Ok(w) => configure_webview(&w),
        Err(e) => log::error!("history window: {e}"),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    util::init_log();
    settings::load();
    std::thread::spawn(store::sweep);
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| open_settings_window(app, None)))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            hotkey_report,
            record_hotkey,
            cancel_record,
            finish_record,
            start_capture,
            open_keyboard_settings,
            open_releases,
            open_folder,
            default_folder,
            capture_info,
            capture_png,
            apply_edit,
            set_doc,
            copy_capture,
            save_capture,
            reveal_capture,
            editor_ready,
            editor_close,
            open_settings,
            window_ready,
            app_stats,
            default_settings,
            ocr_lines,
            copy_text,
            pin_capture,
            history_list,
            history_thumb,
            history_act,
            history_clear,
            open_history,
            choose_folder,
            update::update_status,
            update::update_check,
            update::update_download,
            update::update_apply,
        ])
        .setup(|app| {
            let _ = APP.set(app.handle().clone());
            native::start();
            tray(app.handle())?;
            update::start(app.handle());
            if std::env::args().any(|a| a == "--settings") || !util::config_dir().join("settings.json").exists() {
                // First run: show Settings once so the shortcuts are discoverable.
                settings::set(settings::get());
                open_settings_window(app.handle(), None);
            }
            log::info!("ScreenCut started{}", if util::is_portable() { " (portable)" } else { "" });
            Ok(())
        })
        .on_window_event(|w, e| {
            if w.label() == "editor" {
                if let WindowEvent::Destroyed = e {
                    let id = {
                        let mut st = app::EDITOR.lock();
                        let id = st.want.or(st.loaded);
                        let next_gen = st.gen + 1;
                        *st = app::Editor { gen: next_gen, ..Default::default() };
                        id
                    };
                    if let Some(id) = id {
                        PENDING_DOC.lock().remove(&id);
                        native::editor_closed(id);
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("ScreenCut failed to start");
    app.run(|_, e| {
        // No windows is the normal state: keep running in the tray.
        if let RunEvent::ExitRequested { code: None, api, .. } = e {
            api.prevent_exit();
        }
    });
}
