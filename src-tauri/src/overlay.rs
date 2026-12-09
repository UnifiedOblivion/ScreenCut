//! The capture overlay: the frozen desktop under a dim, a highlight that glides to the window
//! under the pointer, and a precise region drawn by dragging. One topmost window covers every
//! monitor in physical pixels; Direct2D draws it on the GPU and presents on vsync, and nothing
//! redraws unless the pointer moves or an animation is running.
//!
//! Click a window to capture it; drag past 6 px to draw a region instead. While dragging, edges
//! snap to window and monitor edges (hold Alt to draw freely), Shift makes a square and holding
//! Space moves the whole selection. Arrow keys move the pointer by one pixel (Shift: ten).
//! Space or Enter with nothing drawn captures the monitor or the highlighted window; Esc or a
//! right click cancels.

use crate::capture::{self, Frame, Image, Monitor, Rect, Win};
use crate::gfx::{self, hex, rectf, rrect};
use crate::gpu;
use crate::hotkey::Hotkey;
use crate::util::{ease_in, ease_out, now_ms};
use std::cell::RefCell;
use windows::core::{w, Interface, BOOL};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// What the overlay hands back.
pub struct Shot {
    pub img: Image,
    /// Where it was on screen, in physical pixels (for "repeat last region" and the thumbnail's
    /// monitor).
    pub rect: Rect,
    pub kind: &'static str,
    pub intent: Intent,
}

/// What a selection is for. The capture shortcut starts in Capture; T and P switch to Text and
/// Pin while the overlay is up (press again to switch back).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Intent {
    Capture,
    /// The text in the selection goes to the clipboard.
    Text,
    /// The selection floats on screen.
    Pin,
    /// The selection is the area to record.
    Record,
}

/// The keys the overlay answers to, from Settings → Shortcuts.
#[derive(Clone, Default)]
pub struct Keys {
    pub screen: Option<Hotkey>,
    pub window: Option<Hotkey>,
    pub magnifier: Option<Hotkey>,
    pub colour: Option<Hotkey>,
    pub text: Option<Hotkey>,
    pub pin: Option<Hotkey>,
}

impl Keys {
    pub fn from_settings(s: &crate::settings::Settings) -> Keys {
        Keys {
            screen: s.key("capture.screen"),
            window: s.key("capture.window"),
            magnifier: s.key("capture.magnifier"),
            colour: s.key("capture.colour"),
            text: s.key("capture.text"),
            pin: s.key("capture.pin"),
        }
    }
}

pub struct Opts {
    pub magnifier: bool,
    pub calm: bool,
    pub intent: Intent,
    pub keys: Keys,
}

/// How the overlay ended.
pub enum Outcome {
    Shot(Shot),
    /// The colour picker: the pixel under the pointer, RGB.
    Colour([u8; 3]),
    Cancelled,
}

type Done = Box<dyn FnOnce(Outcome)>;

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Window(usize),
    Monitor(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Hover,
    /// Mouse is down but has not moved past the drag threshold yet.
    Pressed { x: i32, y: i32 },
    Drag { ax: i32, ay: i32 },
}

struct Overlay {
    hwnd: HWND,
    /// The shared GPU's device context, targeting `swap`'s back buffer while the overlay is up.
    dc: ID2D1DeviceContext,
    swap: IDXGISwapChain1,
    bmp: ID2D1Bitmap,
    frame: Frame,
    mons: Vec<Monitor>,
    wins: Vec<Win>,
    mode: Mode,
    /// Pointer, in screen pixels.
    cx: i32,
    cy: i32,
    target: Option<Target>,
    /// The highlight glides between targets: from, to, start time.
    hl_from: Rect,
    hl_to: Rect,
    hl_t0: f64,
    /// Space held while dragging: the anchor moves with the pointer.
    moving: Option<(i32, i32)>,
    snapped_x: bool,
    snapped_y: bool,
    magnifier: bool,
    calm: bool,
    intent: Intent,
    /// The intent the overlay opened with: T and P switch away from it and back.
    base_intent: Intent,
    keys: Keys,
    opened: f64,
    first_move: Option<f64>,
    prev_fg: HWND,
    done: Option<Done>,
    // cached per-scale resources
    scale: f32,
    fmt_label: IDWriteTextFormat,
    fmt_dim: IDWriteTextFormat,
    brush: ID2D1SolidColorBrush,
}

thread_local! {
    static OV: RefCell<Option<Overlay>> = const { RefCell::new(None) };
}

pub fn is_open() -> bool {
    OV.with(|o| o.borrow().is_some())
}

const DRAG_PX: i32 = 6;
const GLIDE_MS: f64 = 90.0;
const HINT_MS: f64 = 2600.0;

/// Freezes the screen and opens the overlay over it. The window list is gathered on a second
/// thread while the pixels are grabbed. `t_key` is when the shortcut arrived, for the latency log.
pub fn open(o: Opts, t_key: f64, done: Done) {
    let Opts { magnifier, calm, intent, keys } = o;
    if is_open() {
        done(Outcome::Cancelled);
        return;
    }
    let mons = capture::monitors();
    if mons.is_empty() {
        done(Outcome::Cancelled);
        return;
    }
    let listing = {
        let mons = mons.clone();
        std::thread::spawn(move || {
            let wins = capture::windows(&mons);
            (wins, now_ms())
        })
    };
    let gpu = match gpu::get() {
        Ok(g) => g,
        Err(e) => {
            log::error!("overlay: no GPU device: {e}");
            done(Outcome::Cancelled);
            return;
        }
    };
    let t_dev = now_ms();
    // The captured texture stays on the GPU and is drawn as is; only the CPU copy (for crops and
    // the loupe's colour readout) is read back.
    let (frame, tex) = match gpu::grab(&gpu, &mons, capture::virtual_rect()) {
        Ok(g) => (g.frame, Some(g.tex)),
        Err(e) => {
            log::warn!("overlay: Windows.Graphics.Capture failed ({e}), using BitBlt");
            match capture::grab() {
                Some(f) => (f, None),
                None => {
                    crate::native::gpu_cool_later();
                    done(Outcome::Cancelled);
                    return;
                }
            }
        }
    };
    let t_grab = now_ms();
    let (wins, t_list) = listing.join().unwrap_or_default();
    let t_enum = now_ms();
    log::info!("overlay: device {:.1} ms, grab {:.1} ms", t_dev - t_key, t_grab - t_dev);
    log::info!("overlay: grab {:.1} ms, window list {:.1} ms ({} windows)", t_grab - t_key, t_list - t_key, wins.len());
    if std::env::var_os("SCREENCUT_DEBUG").is_some() {
        for w in &wins {
            log::info!("  window {:?} corner {} {:?}", w.rect, w.corner, w.title);
        }
    }
    unsafe {
        let prev_fg = GetForegroundWindow();
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        static mut REGISTERED: bool = false;
        if !REGISTERED {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
                lpszClassName: w!("ScreenCutOverlay"),
                ..Default::default()
            };
            RegisterClassExW(&wc);
            REGISTERED = true;
        }
        let hwnd = match CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("ScreenCutOverlay"),
            w!("ScreenCut capture"),
            WS_POPUP,
            frame.x,
            frame.y,
            frame.w,
            frame.h,
            None,
            None,
            Some(hinst.into()),
            None,
        ) {
            Ok(h) => h,
            Err(e) => {
                log::error!("overlay window: {e}");
                done(Outcome::Cancelled);
                return;
            }
        };
        // Cloaked until the first frame is drawn, so it never flashes empty; no open animation
        // from DWM, the frozen desktop must appear in place.
        let on: BOOL = true.into();
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, &on as *const _ as _, 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, &on as *const _ as _, 4);

        let (swap, bmp) = match surface(&gpu, hwnd, &frame, tex.as_ref()) {
            Ok(v) => v,
            Err(e) => {
                log::error!("overlay render target: {e}");
                gpu.dc.SetTarget(None);
                crate::native::gpu_cool_later();
                let _ = DestroyWindow(hwnd);
                done(Outcome::Cancelled);
                return;
            }
        };
        let t_gpu = now_ms();

        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let scale = capture::monitor_at(&mons, p.x, p.y).map(|m| m.scale).unwrap_or(1.0);
        let (fmt_label, fmt_dim) = formats(scale);
        let rt0: ID2D1RenderTarget = gpu.dc.cast().unwrap();
        let brush = gfx::brush(&rt0, hex(0, 0.0));
        let ov = Overlay {
            hwnd,
            dc: gpu.dc.clone(),
            swap,
            bmp,
            frame,
            mons,
            wins,
            mode: Mode::Hover,
            cx: p.x,
            cy: p.y,
            target: None,
            hl_from: Rect::default(),
            hl_to: Rect::default(),
            hl_t0: 0.0,
            moving: None,
            snapped_x: false,
            snapped_y: false,
            magnifier,
            calm,
            intent,
            base_intent: intent,
            keys,
            opened: now_ms(),
            first_move: None,
            prev_fg,
            done: Some(done),
            scale,
            fmt_label,
            fmt_dim,
            brush,
        };
        OV.with(|o| *o.borrow_mut() = Some(ov));
        // Shown while still cloaked, then drawn, then uncloaked: the first frame the user sees
        // is the finished one.
        let _ = ShowWindow(hwnd, SW_SHOW);
        OV.with(|o| {
            if let Some(ov) = o.borrow_mut().as_mut() {
                ov.retarget(true);
                ov.paint();
            }
        });
        let off: BOOL = false.into();
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, &off as *const _ as _, 4);
        force_foreground(hwnd);
        let t_shown = now_ms();
        log::info!(
            "overlay: shortcut to visible {:.1} ms (grab+enumerate {:.1}, gpu upload {:.1}, first frame {:.1})",
            t_shown - t_key,
            t_enum - t_key,
            t_gpu - t_enum,
            t_shown - t_gpu
        );
        OV.with(|o| {
            if let Some(ov) = o.borrow_mut().as_mut() {
                ov.opened = t_shown;
            }
        });
        // The hint fades on its own; keep frames coming until it has.
        let _ = SetTimer(Some(hwnd), 1, 16, None);
    }
}

/// A flip-model swap chain over the whole overlay window, bound as the device context's target,
/// and the frozen desktop as a bitmap: the captured texture itself, or the BitBlt pixels uploaded.
unsafe fn surface(gpu: &gpu::Gpu, hwnd: HWND, frame: &Frame, tex: Option<&ID3D11Texture2D>) -> windows::core::Result<(IDXGISwapChain1, ID2D1Bitmap)> {
    let desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: frame.w as u32,
        Height: frame.h as u32,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_NONE,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        AlphaMode: DXGI_ALPHA_MODE_IGNORE,
        ..Default::default()
    };
    let swap = gpu.factory.CreateSwapChainForHwnd(&gpu.d3d, hwnd, &desc, None, None)?;
    let _ = gpu.factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER | DXGI_MWA_NO_WINDOW_CHANGES);
    let pf = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE };
    let props = |opts| D2D1_BITMAP_PROPERTIES1 { pixelFormat: pf, dpiX: 96.0, dpiY: 96.0, bitmapOptions: opts, colorContext: std::mem::ManuallyDrop::new(None) };
    let back: IDXGISurface = swap.GetBuffer(0)?;
    let target = gpu.dc.CreateBitmapFromDxgiSurface(&back, Some(&props(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)))?;
    gpu.dc.SetTarget(&target);
    gpu.dc.SetDpi(96.0, 96.0);
    let bmp: ID2D1Bitmap1 = match tex {
        Some(t) => gpu.dc.CreateBitmapFromDxgiSurface(&t.cast::<IDXGISurface>()?, Some(&props(D2D1_BITMAP_OPTIONS_NONE)))?,
        None => gpu.dc.CreateBitmap(
            D2D_SIZE_U { width: frame.w as u32, height: frame.h as u32 },
            Some(frame.bytes().as_ptr() as _),
            (frame.w * 4) as u32,
            &props(D2D1_BITMAP_OPTIONS_NONE),
        )?,
    };
    Ok((swap, bmp.cast()?))
}

fn formats(scale: f32) -> (IDWriteTextFormat, IDWriteTextFormat) {
    gfx::with(|g| (g.text(12.5 * scale, 500), g.text(12.5 * scale, 600)))
}

/// SetForegroundWindow can be refused when the request does not come straight from input; the
/// shortcut gives this process the right, and a no-op Alt tap covers the tray path.
unsafe fn force_foreground(hwnd: HWND) {
    if !SetForegroundWindow(hwnd).as_bool() {
        let inputs = [
            INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_MENU, ..Default::default() } } },
            INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_MENU, dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } },
        ];
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(hwnd);
    }
    let _ = SetFocus(Some(hwnd));
}

enum After {
    Nothing,
    Finish(Option<Shot>),
    Colour([u8; 3]),
}

impl Overlay {
    fn mon(&self) -> &Monitor {
        capture::monitor_at(&self.mons, self.cx, self.cy).unwrap_or(&self.mons[0])
    }

    fn target_rect(&self, t: Target) -> Rect {
        let r = match t {
            Target::Window(i) => self.wins[i].rect,
            Target::Monitor(i) => self.mons[i].rect,
        };
        r.intersect(&self.frame.rect()).unwrap_or(r)
    }

    /// Picks the window under the pointer (front-most first) or, over the desktop, the monitor.
    fn retarget(&mut self, instant: bool) {
        let t = self
            .wins
            .iter()
            .position(|w| w.rect.contains(self.cx, self.cy))
            .map(Target::Window)
            .or_else(|| self.mons.iter().position(|m| m.rect.contains(self.cx, self.cy)).map(Target::Monitor));
        if t == self.target {
            return;
        }
        let new = t.map(|t| self.target_rect(t)).unwrap_or_default();
        let cur = self.highlight();
        let same_monitor = |a: &Rect, b: &Rect| {
            let ma = capture::monitor_at(&self.mons, a.center().0, a.center().1).map(|m| m.rect);
            let mb = capture::monitor_at(&self.mons, b.center().0, b.center().1).map(|m| m.rect);
            ma == mb
        };
        // Glide between targets on one monitor; jump across a bezel so the frame never streaks.
        self.hl_from = if instant || self.calm || self.target.is_none() || !same_monitor(&cur, &new) { new } else { cur };
        self.hl_to = new;
        self.hl_t0 = now_ms();
        self.target = t;
    }

    fn highlight(&self) -> Rect {
        let t = ((now_ms() - self.hl_t0) / GLIDE_MS).clamp(0.0, 1.0);
        let e = ease_out(t);
        let lerp = |a: i32, b: i32| (a as f64 + (b - a) as f64 * e).round() as i32;
        Rect { l: lerp(self.hl_from.l, self.hl_to.l), t: lerp(self.hl_from.t, self.hl_to.t), r: lerp(self.hl_from.r, self.hl_to.r), b: lerp(self.hl_from.b, self.hl_to.b) }
    }

    fn gliding(&self) -> bool {
        now_ms() - self.hl_t0 < GLIDE_MS
    }

    fn hint_alpha(&self) -> f32 {
        if self.calm {
            return if now_ms() - self.opened < HINT_MS && self.first_drag().is_none() { 1.0 } else { 0.0 };
        }
        let age = now_ms() - self.opened;
        let fade_in = ease_out((age / 220.0).clamp(0.0, 1.0));
        let end = self.first_drag().map(|t| t - self.opened).unwrap_or(HINT_MS).min(HINT_MS);
        let fade_out = 1.0 - ease_in(((age - end) / 180.0).clamp(0.0, 1.0));
        (fade_in * fade_out) as f32
    }

    fn first_drag(&self) -> Option<f64> {
        self.first_move
    }

    /// The selection while dragging, with Shift making it square.
    fn selection(&self) -> Option<Rect> {
        let Mode::Drag { ax, ay } = self.mode else { return None };
        let (mut x, mut y) = (self.cx, self.cy);
        if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 {
            let side = (x - ax).abs().max((y - ay).abs());
            x = ax + side * (x - ax).signum();
            y = ay + side * (y - ay).signum();
        }
        let r = Rect::from_points(ax, ay, x, y);
        r.intersect(&self.frame.rect())
    }

    /// Edges near the pointer that a dragged corner should stick to: window edges whose span
    /// covers the pointer, and monitor edges.
    fn snap(&mut self, x: i32, y: i32) -> (i32, i32) {
        self.snapped_x = false;
        self.snapped_y = false;
        if unsafe { GetKeyState(VK_MENU.0 as i32) } < 0 {
            return (x, y);
        }
        let reach = (6.0 * self.scale).round() as i32;
        let mut best_x = (reach + 1, x);
        let mut best_y = (reach + 1, y);
        let mut consider = |r: &Rect| {
            if y >= r.t - reach && y <= r.b + reach {
                for e in [r.l, r.r] {
                    let d = (e - x).abs();
                    if d < best_x.0 {
                        best_x = (d, e);
                    }
                }
            }
            if x >= r.l - reach && x <= r.r + reach {
                for e in [r.t, r.b] {
                    let d = (e - y).abs();
                    if d < best_y.0 {
                        best_y = (d, e);
                    }
                }
            }
        };
        for w in &self.wins {
            consider(&w.rect);
        }
        for m in &self.mons {
            consider(&m.rect);
        }
        if best_x.0 <= reach {
            self.snapped_x = best_x.1 != x || best_x.0 == 0;
        }
        if best_y.0 <= reach {
            self.snapped_y = best_y.1 != y || best_y.0 == 0;
        }
        (if best_x.0 <= reach { best_x.1 } else { x }, if best_y.0 <= reach { best_y.1 } else { y })
    }

    fn on_move(&mut self, sx: i32, sy: i32) {
        let (px, py) = (self.cx, self.cy);
        match self.mode {
            Mode::Hover => {
                self.cx = sx;
                self.cy = sy;
                self.retarget(false);
            }
            Mode::Pressed { x, y } => {
                self.cx = sx;
                self.cy = sy;
                if (sx - x).abs() > DRAG_PX || (sy - y).abs() > DRAG_PX {
                    self.mode = Mode::Drag { ax: x, ay: y };
                    self.first_move.get_or_insert(now_ms());
                }
            }
            Mode::Drag { ax, ay } => {
                if let Some((ox, oy)) = self.moving {
                    // Space held: the whole selection follows the pointer.
                    self.cx = sx;
                    self.cy = sy;
                    self.mode = Mode::Drag { ax: sx - ox, ay: sy - oy };
                    let _ = (ax, ay);
                } else {
                    let (x, y) = self.snap(sx, sy);
                    self.cx = x;
                    self.cy = y;
                }
            }
        }
        let s = self.mon().scale;
        if (s - self.scale).abs() > 0.01 {
            self.scale = s;
            (self.fmt_label, self.fmt_dim) = formats(s);
        }
        if (px, py) != (self.cx, self.cy) {
            self.invalidate();
        }
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    fn shot_of(&self, r: Rect, corner: f32, kind: &'static str) -> Option<Shot> {
        // A recording needs only the area; the crop is the first frame, for its thumbnail.
        self.frame.crop(r, corner).map(|img| Shot { img, rect: r, kind, intent: self.intent })
    }

    /// T and P: switch to that intent, or back to the one the overlay opened with.
    fn toggle_intent(&mut self, i: Intent) {
        if self.base_intent == Intent::Record {
            return;
        }
        self.intent = if self.intent == i { self.base_intent } else { i };
        self.invalidate();
    }

    fn capture_target(&self) -> Option<Shot> {
        match self.target? {
            Target::Window(i) => {
                let w = &self.wins[i];
                let r = self.target_rect(Target::Window(i));
                // Corners are only cut when the whole window is on screen.
                let corner = if r == w.rect { w.corner } else { 0.0 };
                self.shot_of(r, corner, "window")
            }
            Target::Monitor(i) => self.shot_of(self.mons[i].rect, 0.0, "screen"),
        }
    }

    fn key(&mut self, vk: u32, down: bool) -> After {
        let step = if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 { 10 } else { 1 };
        if !down {
            if vk == VK_SPACE.0 as u32 {
                self.moving = None;
            }
            if vk == VK_SHIFT.0 as u32 || vk == VK_MENU.0 as u32 {
                self.invalidate();
            }
            return After::Nothing;
        }
        let is = |k: &Option<Hotkey>| k.as_ref().is_some_and(|k| k.pressed(vk));
        // Space held while dragging moves the selection, whatever "full screen" is bound to.
        if vk == VK_SPACE.0 as u32 {
            if let Mode::Drag { ax, ay } = self.mode {
                if self.moving.is_none() {
                    self.moving = Some((self.cx - ax, self.cy - ay));
                }
                return After::Nothing;
            }
        }
        if is(&self.keys.screen) && !matches!(self.mode, Mode::Drag { .. }) {
            let i = self.mons.iter().position(|m| m.rect.contains(self.cx, self.cy)).unwrap_or(0);
            return After::Finish(self.shot_of(self.mons[i].rect, 0.0, "screen"));
        }
        if is(&self.keys.window) {
            return After::Finish(match self.selection() {
                Some(r) => self.shot_of(r, 0.0, "region"),
                None => self.capture_target(),
            });
        }
        if is(&self.keys.magnifier) {
            self.magnifier = !self.magnifier;
            self.invalidate();
            return After::Nothing;
        }
        if is(&self.keys.colour) {
            if let Some(rgb) = self.frame.pixel(self.cx, self.cy) {
                return After::Colour(rgb);
            }
        }
        if is(&self.keys.text) {
            self.toggle_intent(Intent::Text);
            return After::Nothing;
        }
        if is(&self.keys.pin) {
            self.toggle_intent(Intent::Pin);
            return After::Nothing;
        }
        match vk {
            v if v == VK_ESCAPE.0 as u32 => return After::Finish(None),
            v if v == VK_LEFT.0 as u32 || v == VK_RIGHT.0 as u32 || v == VK_UP.0 as u32 || v == VK_DOWN.0 as u32 => {
                let (dx, dy) = match v {
                    v if v == VK_LEFT.0 as u32 => (-step, 0),
                    v if v == VK_RIGHT.0 as u32 => (step, 0),
                    v if v == VK_UP.0 as u32 => (0, -step),
                    _ => (0, step),
                };
                // Moving the real pointer keeps mouse and keyboard in agreement.
                unsafe {
                    let _ = SetCursorPos(self.cx + dx, self.cy + dy);
                }
            }
            v if v == VK_SHIFT.0 as u32 || v == VK_MENU.0 as u32 => self.invalidate(),
            _ => {}
        }
        After::Nothing
    }

    // ------------------------------------------------------------------------------------------
    // Drawing

    fn paint(&mut self) {
        let rt: ID2D1RenderTarget = self.dc.cast().unwrap();
        let (ox, oy) = (self.frame.x as f32, self.frame.y as f32);
        let s = self.scale;
        let mon = self.mon().clone();
        unsafe {
            rt.BeginDraw();
            rt.SetTransform(&gfx::identity());
            let full = rectf(0.0, 0.0, self.frame.w as f32, self.frame.h as f32);
            rt.DrawBitmap(&self.bmp, Some(&full), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);

            let sel = self.selection();
            let focus = match sel {
                Some(r) => r,
                None if matches!(self.mode, Mode::Drag { .. }) => Rect { l: self.cx, t: self.cy, r: self.cx, b: self.cy },
                None => self.highlight(),
            };
            let (fl, ft, fr, fb) = (focus.l as f32 - ox, focus.t as f32 - oy, focus.r as f32 - ox, focus.b as f32 - oy);

            // Dim everything outside the focus rectangle: four bands, no geometry ops.
            let b = &self.brush;
            b.SetColor(&hex(gfx::BG_WELL, 0.46));
            let (w, h) = (self.frame.w as f32, self.frame.h as f32);
            rt.FillRectangle(&rectf(0.0, 0.0, w, ft.max(0.0)), b);
            rt.FillRectangle(&rectf(0.0, fb.min(h), w, h), b);
            rt.FillRectangle(&rectf(0.0, ft, fl.max(0.0), fb), b);
            rt.FillRectangle(&rectf(fr.min(w), ft, w, fb), b);

            let (px, py) = (self.cx as f32 - ox, self.cy as f32 - oy);
            let (ml, mt, mr, mb) = (mon.rect.l as f32 - ox, mon.rect.t as f32 - oy, mon.rect.r as f32 - ox, mon.rect.b as f32 - oy);

            match sel {
                Some(r) => self.draw_selection(&rt, r, ox, oy, s),
                None if matches!(self.mode, Mode::Drag { .. }) => {}
                None => self.draw_highlight(&rt, focus, ox, oy, s),
            }

            // Guides: a hairline pair (light over dark) across the pointer's monitor, so they
            // read on white pages and black terminals alike.
            let guide_a = if sel.is_some() { 0.16 } else { 0.30 };
            let gx = px.floor() + 0.5;
            let gy = py.floor() + 0.5;
            b.SetColor(&hex(0xffffff, guide_a));
            rt.DrawLine(gfx::pt(gx, mt), gfx::pt(gx, mb), b, 1.0, None);
            rt.DrawLine(gfx::pt(ml, gy), gfx::pt(mr, gy), b, 1.0, None);
            b.SetColor(&hex(0x000000, guide_a * 0.7));
            rt.DrawLine(gfx::pt(gx + 1.0, mt), gfx::pt(gx + 1.0, mb), b, 1.0, None);
            rt.DrawLine(gfx::pt(ml, gy + 1.0), gfx::pt(mr, gy + 1.0), b, 1.0, None);

            if self.magnifier {
                // The size pill hangs under the selection's bottom edge; the loupe keeps below it.
                let pill_bottom = sel.map(|r| r.b as f32 - oy + 8.0 * s + 30.0 * s);
                self.draw_loupe(&rt, px, py, (ml, mt, mr, mb), s, pill_bottom);
            }
            let ha = self.hint_alpha();
            if ha > 0.01 {
                self.draw_hint(&rt, (ml, mt, mr, mb), s, ha);
            }
            self.draw_intent(&rt, (ml, mt, mr, mb), s);
            let _ = rt.EndDraw(None, None);
            let _ = self.swap.Present(1, DXGI_PRESENT(0));
        }
    }

    unsafe fn draw_highlight(&self, rt: &ID2D1RenderTarget, r: Rect, ox: f32, oy: f32, s: f32) {
        if r.w() <= 0 {
            return;
        }
        let (l, t, rr, b) = (r.l as f32 - ox, r.t as f32 - oy, r.r as f32 - ox, r.b as f32 - oy);
        let corner = match self.target {
            Some(Target::Window(i)) if self.wins[i].rect == r => self.wins[i].corner,
            _ => 0.0,
        };
        // Targeting is live, so it takes the main colour: a faint wash, a 2px rim inside the edge
        // and a ring line outside it.
        let br = &self.brush;
        br.SetColor(&hex(gfx::LIVE, 0.07));
        rt.FillRoundedRectangle(&rrect(l, t, rr, b, corner), br);
        br.SetColor(&hex(gfx::LIVE, 0.28));
        rt.DrawRoundedRectangle(&rrect(l - 2.0, t - 2.0, rr + 2.0, b + 2.0, corner + 2.0), br, 2.0, None);
        br.SetColor(&hex(gfx::LIVE_2, 1.0));
        rt.DrawRoundedRectangle(&rrect(l + 1.0, t + 1.0, rr - 1.0, b - 1.0, (corner - 1.0).max(0.0)), br, 2.0, None);

        if self.gliding() {
            return;
        }
        // The badge: what you will get, name and size.
        let name = match self.target {
            Some(Target::Window(i)) => capture::short_title(&self.wins[i].title),
            Some(Target::Monitor(i)) => format!("Display {}", i + 1),
            None => return,
        };
        let size = format!("{} × {}", r.w(), r.h());
        self.badge(rt, &[(name, gfx::TEXT, false), (size, gfx::TEXT_2, true)], l + 12.0 * s, t + 12.0 * s, (l, t, rr, b), s);
    }

    unsafe fn draw_selection(&self, rt: &ID2D1RenderTarget, r: Rect, ox: f32, oy: f32, s: f32) {
        let (l, t, rr, b) = (r.l as f32 - ox, r.t as f32 - oy, r.r as f32 - ox, r.b as f32 - oy);
        // The border sits just outside the selection so it never covers a captured pixel.
        let br = &self.brush;
        br.SetColor(&hex(gfx::LIVE_PALE, 0.9));
        rt.DrawRectangle(&rectf(l - 0.5, t - 0.5, rr + 0.5, b + 0.5), br, 1.0, None);
        // Snapped edges light up for as long as they hold.
        if self.snapped_x || self.snapped_y {
            br.SetColor(&hex(gfx::LIVE_2, 1.0));
            let (sx, sy) = (self.cx as f32 - ox, self.cy as f32 - oy);
            if self.snapped_x {
                rt.DrawLine(gfx::pt(sx - 0.5, t - 0.5), gfx::pt(sx - 0.5, b + 0.5), br, 2.0, None);
            }
            if self.snapped_y {
                rt.DrawLine(gfx::pt(l - 0.5, sy - 0.5), gfx::pt(rr + 0.5, sy - 0.5), br, 2.0, None);
            }
        }
        // Crop brackets on the corners, the mark's language: ivory L's outside the frame.
        br.SetColor(&hex(0xffffff, 0.95));
        let k = (10.0 * s).min((rr - l) / 2.0).min((b - t) / 2.0).max(3.0);
        let th = (2.0 * s).round().max(2.0);
        for (cx, cy, dx, dy) in [(l, t, 1.0, 1.0), (rr, t, -1.0, 1.0), (l, b, 1.0, -1.0), (rr, b, -1.0, -1.0)] {
            let x0 = cx - dx * th;
            let y0 = cy - dy * th;
            rt.FillRectangle(&norm(x0, y0, cx + dx * k, cy), br);
            rt.FillRectangle(&norm(x0, y0, cx, cy + dy * k), br);
        }
        // Size pill under the bottom-right corner (inside when it would leave the monitor).
        let label = format!("{} × {}", r.w(), r.h());
        let (lay, lw, lh) = gfx::with(|g| g.layout(&label, &self.fmt_dim));
        let pad = 8.0 * s;
        let (bw, bh) = (lw + pad * 2.0, lh + 8.0 * s);
        let mon = self.mon();
        let mb = mon.rect.b as f32 - oy;
        let mut bx = rr - bw;
        let mut by = b + 8.0 * s;
        if by + bh > mb - 4.0 {
            by = b - bh - 8.0 * s;
        }
        bx = bx.max(mon.rect.l as f32 - ox + 4.0);
        self.pill(rt, bx, by, bw, bh, s);
        br.SetColor(&hex(gfx::TEXT, 1.0));
        rt.DrawTextLayout(gfx::pt(bx + pad, by + 4.0 * s), &lay, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
    }

    unsafe fn pill(&self, rt: &ID2D1RenderTarget, x: f32, y: f32, w: f32, h: f32, s: f32) {
        // A tooltip's soft rectangle (radius 7), not a capsule: Vellum keeps the capsule for its
        // own overlay pill only (the Shape Rule).
        let r = 7.0 * s;
        let br = &self.brush;
        gfx::soft_shadow_with(rt, br, rectf(x, y, x + w, y + h), r, 6.0 * s, 2.0 * s, 0.6);
        // Opaque with a brighter rim: it sits on dark title bars and must not read as their text.
        br.SetColor(&hex(gfx::BG_MENU, 1.0));
        rt.FillRoundedRectangle(&rrect(x, y, x + w, y + h, r), br);
        br.SetColor(&hex(0xffffff, 0.22));
        rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5, r), br, 1.0, None);
    }

    /// A chip of text runs, placed at (x, y) and kept inside `bounds` and the monitor.
    unsafe fn badge(&self, rt: &ID2D1RenderTarget, runs: &[(String, u32, bool)], x: f32, y: f32, bounds: (f32, f32, f32, f32), s: f32) {
        let pad = 13.0 * s;
        let gap = 8.0 * s;
        let laid: Vec<_> = runs
            .iter()
            .map(|(t, c, dim)| {
                let (l, w, h) = gfx::with(|g| g.layout(t, if *dim { &self.fmt_label } else { &self.fmt_dim }));
                (l, w, h, *c)
            })
            .collect();
        let tw: f32 = laid.iter().map(|l| l.1).sum::<f32>() + gap * (laid.len() as f32 - 1.0);
        let th = laid.iter().map(|l| l.2).fold(0.0, f32::max);
        let (bw, bh) = (tw + pad * 2.0, th + 9.0 * s);
        if bw > bounds.2 - bounds.0 - 16.0 * s || bh > bounds.3 - bounds.1 - 16.0 * s {
            return;
        }
        self.pill(rt, x, y, bw, bh, s);
        let br = &self.brush;
        let mut cx = x + pad;
        for (l, w, _, c) in laid {
            br.SetColor(&hex(c, 1.0));
            rt.DrawTextLayout(gfx::pt(cx, y + 4.5 * s), &l, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
            cx += w + gap;
        }
    }

    unsafe fn draw_loupe(&self, rt: &ID2D1RenderTarget, px: f32, py: f32, mon: (f32, f32, f32, f32), s: f32, below: Option<f32>) {
        const CELLS: i32 = 15;
        let cell = (9.0 * s).round();
        let size = cell * CELLS as f32;
        let info_h = 46.0 * s;
        let off = 24.0 * s;
        // Down-right of the pointer, flipping away from monitor edges.
        let mut x = px + off;
        let mut y = py + off;
        if x + size > mon.2 - 8.0 {
            x = px - off - size;
            // Flipped left, it would sit on the size pill: drop it below the pill instead.
            if let Some(pb) = below {
                if y < pb + 6.0 * s {
                    y = pb + 6.0 * s;
                }
            }
        }
        if y + size + info_h > mon.3 - 8.0 {
            y = py - off - size - info_h;
        }
        let rad = 12.0 * s;
        let br = &self.brush;
        gfx::soft_shadow_with(rt, br, rectf(x, y, x + size, y + size + info_h), rad, 14.0 * s, 6.0 * s, 0.85);
        br.SetColor(&hex(gfx::BG_MENU, 1.0));
        rt.FillRoundedRectangle(&rrect(x, y, x + size, y + size + info_h, rad), br);

        // Magnified pixels, clipped to the rounded top.
        let layer = rt.CreateLayer(None).ok();
        let clip = gfx::with(|g| g.d2d.CreateRoundedRectangleGeometry(&rrect(x, y, x + size, y + size + info_h, rad)).ok());
        if let (Some(layer), Some(clip)) = (&layer, &clip) {
            let params = D2D1_LAYER_PARAMETERS {
                contentBounds: rectf(-1e6, -1e6, 1e6, 1e6),
                geometricMask: std::mem::ManuallyDrop::new(Some(clip.cast().unwrap())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: gfx::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS_NONE,
            };
            rt.PushLayer(&params, layer);
            let half = CELLS / 2;
            let (fx, fy) = (px.floor() - half as f32, py.floor() - half as f32);
            let src = rectf(fx, fy, fx + CELLS as f32, fy + CELLS as f32);
            rt.DrawBitmap(&self.bmp, Some(&rectf(x, y, x + size, y + size)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, Some(&src));
            // Pixel grid in mid grey, visible over dark and light pixels alike.
            br.SetColor(&hex(0x808080, 0.22));
            for i in 1..CELLS {
                let o = (i as f32 * cell).round() + 0.5;
                rt.DrawLine(gfx::pt(x + o, y), gfx::pt(x + o, y + size), br, 1.0, None);
                rt.DrawLine(gfx::pt(x, y + o), gfx::pt(x + size, y + o), br, 1.0, None);
            }
            // The pixel under the pointer: a white square in a dark one.
            let c0 = half as f32 * cell;
            br.SetColor(&hex(0x000000, 0.9));
            rt.DrawRectangle(&rectf(x + c0 - 0.5, y + c0 - 0.5, x + c0 + cell + 0.5, y + c0 + cell + 0.5), br, 1.0, None);
            br.SetColor(&hex(0xffffff, 1.0));
            rt.DrawRectangle(&rectf(x + c0 + 0.5, y + c0 + 0.5, x + c0 + cell - 0.5, y + c0 + cell - 0.5), br, 1.0, None);
            // Info strip: position and colour.
            br.SetColor(&hex(gfx::BG_MENU, 1.0));
            rt.FillRectangle(&rectf(x, y + size, x + size, y + size + info_h), br);
            rt.PopLayer();
        }
        br.SetColor(&hex(gfx::TEXT, 0.08));
        rt.DrawLine(gfx::pt(x, y + size + 0.5), gfx::pt(x + size, y + size + 0.5), br, 1.0, None);
        br.SetColor(&hex(0xffffff, 0.13));
        rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + size - 0.5, y + size + info_h - 0.5, rad), br, 1.0, None);

        // Info strip, two lines: the colour (swatch and hex) and the position on this monitor.
        let rgb = self.frame.pixel(self.cx, self.cy).unwrap_or([0, 0, 0]);
        let hexs = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
        let pos = format!("{}, {}", self.cx - self.mon().rect.l, self.cy - self.mon().rect.t);
        let (lc, _, lh) = gfx::with(|g| g.layout(&hexs, &self.fmt_dim));
        let (lp, pw, _) = gfx::with(|g| g.layout(&pos, &self.fmt_label));
        let row1 = y + size + 6.0 * s;
        let row2 = row1 + lh + 1.0 * s;
        let sw = 11.0 * s;
        let swy = row1 + (lh - sw) / 2.0;
        br.SetColor(&D2D1_COLOR_F { r: rgb[0] as f32 / 255.0, g: rgb[1] as f32 / 255.0, b: rgb[2] as f32 / 255.0, a: 1.0 });
        rt.FillRoundedRectangle(&rrect(x + 10.0 * s, swy, x + 10.0 * s + sw, swy + sw, 3.0 * s), br);
        br.SetColor(&hex(gfx::TEXT, 0.3));
        rt.DrawRoundedRectangle(&rrect(x + 10.5 * s, swy + 0.5, x + 10.0 * s + sw - 0.5, swy + sw - 0.5, 3.0 * s), br, 1.0, None);
        br.SetColor(&hex(gfx::TEXT, 1.0));
        rt.DrawTextLayout(gfx::pt(x + 10.0 * s + sw + 7.0 * s, row1), &lc, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
        br.SetColor(&hex(gfx::TEXT_2, 1.0));
        rt.DrawTextLayout(gfx::pt(x + 10.0 * s, row2), &lp, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
        // The colour picker's key, under the value it copies (the hex fills the first line).
        if let Some(k) = &self.keys.colour {
            let label = format!("{} copies", k.to_string());
            let (lk, kw, _) = gfx::with(|g| g.layout(&label, &self.fmt_label));
            // Only when it fits beside the position with room to spare.
            if 10.0 * s + pw + 12.0 * s + kw <= size - 10.0 * s {
                br.SetColor(&hex(gfx::TEXT_3, 1.0));
                rt.DrawTextLayout(gfx::pt(x + size - 10.0 * s - kw, row2), &lk, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
        }
    }

    /// While T or P has switched what a selection does: a tag top-centre of the pointer's monitor
    /// naming it, with the key that goes back to a screenshot.
    unsafe fn draw_intent(&self, rt: &ID2D1RenderTarget, mon: (f32, f32, f32, f32), s: f32) {
        let (label, key) = match self.intent {
            Intent::Text => ("Copy text: select the text", self.keys.text.as_ref()),
            Intent::Pin => ("Pin to screen: select what to pin", self.keys.pin.as_ref()),
            Intent::Record => ("Record: select an area, click a window, or press Space for the screen", None),
            Intent::Capture => return,
        };
        let back = if self.intent == Intent::Record { "Esc cancels".to_string() } else { key.map(|k| format!("{} back to a screenshot", k.to_string())).unwrap_or_default() };
        let runs = [(label.to_string(), gfx::TEXT, false), (back, gfx::TEXT_2, true)];
        let pad = 13.0 * s;
        let gap = 8.0 * s;
        let w: f32 = runs
            .iter()
            .map(|(t, _, dim)| gfx::with(|g| g.layout(t, if *dim { &self.fmt_label } else { &self.fmt_dim })).1)
            .sum::<f32>()
            + gap
            + pad * 2.0;
        let x = (mon.0 + mon.2 - w) / 2.0;
        self.badge(rt, &runs, x, mon.1 + 24.0 * s, (mon.0, mon.1, mon.2, mon.3), s);
    }

    /// The opening hint: three actions with their keys, bottom-centre of the pointer's monitor.
    unsafe fn draw_hint(&self, rt: &ID2D1RenderTarget, mon: (f32, f32, f32, f32), s: f32, a: f32) {
        // The keys as bound in Settings; an unbound one is left out.
        let cap = |k: &Option<Hotkey>| k.as_ref().map(|k| k.to_string().replace("PrintScreen", "PrtScn"));
        let mut items: Vec<(String, &str)> = Vec::new();
        match self.intent {
            Intent::Capture => {
                items.push(("Drag".into(), "to select"));
                items.push(("Click".into(), "a window"));
                if let Some(k) = cap(&self.keys.screen) {
                    items.push((k, "full screen"));
                }
                if let Some(k) = cap(&self.keys.text) {
                    items.push((k, "copy text"));
                }
                if let Some(k) = cap(&self.keys.pin) {
                    items.push((k, "pin"));
                }
            }
            Intent::Text => {
                items.push(("Drag".into(), "over text"));
                items.push(("Click".into(), "a window"));
            }
            Intent::Pin => {
                items.push(("Drag".into(), "to pin"));
                items.push(("Click".into(), "a window"));
            }
            Intent::Record => {
                items.push(("Drag".into(), "an area"));
                items.push(("Click".into(), "a window"));
                if let Some(k) = cap(&self.keys.screen) {
                    items.push((k, "full screen"));
                }
            }
        }
        items.push(("Esc".into(), "to cancel"));
        let pad = 14.0 * s;
        let gap = 18.0 * s;
        let keyp = 7.0 * s;
        let kh = 22.0 * s;
        let mut parts = Vec::new();
        let mut total = 0.0;
        for (k, t) in &items {
            let (lk, kw, _) = gfx::with(|g| g.layout(k, &self.fmt_dim));
            let (lt, tw, th) = gfx::with(|g| g.layout(t, &self.fmt_label));
            let w = kw + keyp * 2.0 + 6.0 * s + tw;
            parts.push((lk, kw, lt, tw, th, w));
            total += w;
        }
        total += gap * (parts.len() as f32 - 1.0) + pad * 2.0;
        let h = 40.0 * s;
        let x = (mon.0 + mon.2 - total) / 2.0;
        // Rise 6px as it fades in, Vellum's page-arrival motion.
        let y = mon.3 - 64.0 * s - h + (1.0 - a) * 6.0 * s;
        rt.SetTransform(&gfx::identity());
        let layer = rt.CreateLayer(None).ok();
        if let Some(layer) = &layer {
            let params = D2D1_LAYER_PARAMETERS {
                contentBounds: rectf(-1e6, -1e6, 1e6, 1e6),
                geometricMask: std::mem::ManuallyDrop::new(None),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: gfx::identity(),
                opacity: a,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS_NONE,
            };
            rt.PushLayer(&params, layer);
        }
        let br = &self.brush;
        gfx::soft_shadow_with(rt, br, rectf(x, y, x + total, y + h), 12.0 * s, 18.0 * s, 8.0 * s, 0.9);
        br.SetColor(&hex(gfx::BG_MENU, 0.97));
        rt.FillRoundedRectangle(&rrect(x, y, x + total, y + h, 12.0 * s), br);
        br.SetColor(&hex(0xffffff, 0.12));
        rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + total - 0.5, y + h - 0.5, 12.0 * s), br, 1.0, None);
        br.SetColor(&hex(0xffffff, 0.06));
        rt.DrawLine(gfx::pt(x + 12.0 * s, y + 1.5), gfx::pt(x + total - 12.0 * s, y + 1.5), br, 1.0, None);
        let mut cx = x + pad;
        let key_top = y + (h - kh) / 2.0;
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: hex(0x25252a, 1.0) },
            D2D1_GRADIENT_STOP { position: 1.0, color: hex(0x1a1a1e, 1.0) },
        ];
        let face: Option<ID2D1Brush> = rt
            .CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            .ok()
            .and_then(|coll| {
                let lp = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: gfx::pt(0.0, key_top), endPoint: gfx::pt(0.0, key_top + kh) };
                rt.CreateLinearGradientBrush(&lp, None, &coll).ok()
            })
            .and_then(|b| b.cast().ok());
        for (lk, kw, lt, tw, th, w) in parts {
            // Vellum's sculpted keycap: #25252a to #1a1a1e from the top, a white 13% rim, a 1px
            // top light and a dark lip.
            let kwid = kw + keyp * 2.0;
            br.SetColor(&hex(0x000000, 0.55));
            rt.FillRoundedRectangle(&rrect(cx, key_top, cx + kwid, key_top + kh, 6.0 * s), br);
            if let Some(f) = &face {
                rt.FillRoundedRectangle(&rrect(cx, key_top, cx + kwid, key_top + kh - 2.0 * s, 6.0 * s), f);
            } else {
                br.SetColor(&hex(0x202024, 1.0));
                rt.FillRoundedRectangle(&rrect(cx, key_top, cx + kwid, key_top + kh - 2.0 * s, 6.0 * s), br);
            }
            br.SetColor(&hex(0xffffff, 0.1));
            rt.DrawLine(gfx::pt(cx + 5.0 * s, key_top + 1.5), gfx::pt(cx + kwid - 5.0 * s, key_top + 1.5), br, 1.0, None);
            br.SetColor(&hex(0xffffff, 0.13));
            rt.DrawRoundedRectangle(&rrect(cx + 0.5, key_top + 0.5, cx + kwid - 0.5, key_top + kh - 0.5, 6.0 * s), br, 1.0, None);
            br.SetColor(&hex(gfx::TEXT, 1.0));
            rt.DrawTextLayout(gfx::pt(cx + keyp, key_top + (kh - 2.0 * s - th) / 2.0), &lk, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
            br.SetColor(&hex(gfx::TEXT_2, 1.0));
            rt.DrawTextLayout(gfx::pt(cx + kwid + 6.0 * s, y + (h - th) / 2.0), &lt, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
            cx += w + gap;
            let _ = tw;
        }
        if layer.is_some() {
            rt.PopLayer();
        }
    }
}

fn norm(x0: f32, y0: f32, x1: f32, y1: f32) -> D2D_RECT_F {
    rectf(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1))
}

fn finish(result: Outcome) {
    let Some(mut ov) = OV.with(|o| o.borrow_mut().take()) else { return };
    unsafe {
        let _ = KillTimer(Some(ov.hwnd), 1);
        let _ = ShowWindow(ov.hwnd, SW_HIDE);
        let _ = DestroyWindow(ov.hwnd);
        // Hand focus back to whatever the user was working in.
        if !ov.prev_fg.is_invalid() {
            let _ = SetForegroundWindow(ov.prev_fg);
        }
    }
    let done = ov.done.take();
    // Unbind the swap chain so the device can be released once it cools.
    unsafe {
        ov.dc.SetTarget(None);
    }
    drop(ov);
    crate::native::gpu_cool_later();
    if let Some(d) = done {
        d(result);
    }
}

fn lparam_pt(l: LPARAM) -> (i32, i32) {
    ((l.0 & 0xffff) as i16 as i32, ((l.0 >> 16) & 0xffff) as i16 as i32)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let after = OV.with(|o| {
        // Calls made while handling a message (ReleaseCapture, SetCursorPos, ShowWindow) can send
        // another message straight back; that nested one gets the default handling.
        let Ok(mut g) = o.try_borrow_mut() else { return None };
        let Some(ov) = g.as_mut() else { return None };
        if ov.hwnd != hwnd {
            return None;
        }
        let (fx, fy) = (ov.frame.x, ov.frame.y);
        Some(match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut ps);
                ov.paint();
                let _ = EndPaint(hwnd, &ps);
                if ov.gliding() {
                    ov.invalidate();
                }
                After::Nothing
            }
            WM_TIMER => {
                // Runs only while the hint is fading; then stops itself.
                if now_ms() - ov.opened > HINT_MS + 400.0 || (ov.first_move.is_some() && now_ms() - ov.first_move.unwrap() > 400.0) {
                    let _ = KillTimer(Some(hwnd), 1);
                }
                ov.invalidate();
                After::Nothing
            }
            WM_MOUSEMOVE => {
                let (x, y) = lparam_pt(lp);
                ov.on_move(x + fx, y + fy);
                After::Nothing
            }
            WM_LBUTTONDOWN => {
                let (x, y) = lparam_pt(lp);
                SetCapture(hwnd);
                ov.cx = x + fx;
                ov.cy = y + fy;
                ov.mode = Mode::Pressed { x: ov.cx, y: ov.cy };
                After::Nothing
            }
            WM_LBUTTONUP => {
                let _ = ReleaseCapture();
                match ov.mode {
                    Mode::Pressed { .. } => After::Finish(ov.capture_target()),
                    Mode::Drag { .. } => match ov.selection() {
                        Some(r) if r.w() >= 2 && r.h() >= 2 => After::Finish(ov.shot_of(r, 0.0, "region")),
                        _ => {
                            ov.mode = Mode::Hover;
                            ov.invalidate();
                            After::Nothing
                        }
                    },
                    Mode::Hover => After::Nothing,
                }
            }
            WM_RBUTTONDOWN => {
                if matches!(ov.mode, Mode::Hover) {
                    After::Finish(None)
                } else {
                    // A right click mid-drag drops the selection, not the whole capture.
                    let _ = ReleaseCapture();
                    ov.mode = Mode::Hover;
                    ov.moving = None;
                    ov.retarget(true);
                    ov.invalidate();
                    After::Nothing
                }
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => ov.key(wp.0 as u32, true),
            WM_KEYUP | WM_SYSKEYUP => ov.key(wp.0 as u32, false),
            WM_ACTIVATE if (wp.0 & 0xffff) as u32 == WA_INACTIVE => {
                // Alt+Tab or a click elsewhere (another monitor's taskbar) ends the capture.
                After::Finish(None)
            }
            WM_SETCURSOR => {
                SetCursor(LoadCursorW(None, IDC_CROSS).ok());
                After::Nothing
            }
            WM_ERASEBKGND => After::Nothing,
            _ => return None,
        })
    });
    match after {
        Some(After::Finish(r)) => {
            finish(r.map(Outcome::Shot).unwrap_or(Outcome::Cancelled));
            LRESULT(0)
        }
        Some(After::Colour(rgb)) => {
            finish(Outcome::Colour(rgb));
            LRESULT(0)
        }
        Some(After::Nothing) if msg == WM_SETCURSOR || msg == WM_ERASEBKGND => LRESULT(1),
        Some(After::Nothing) => LRESULT(0),
        None => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
