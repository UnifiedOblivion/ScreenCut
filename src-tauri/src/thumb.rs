//! The floating thumbnail: a small card in the bottom corner of the monitor you captured on. It
//! never takes focus. Click it to edit, drag it into any app, or leave it: it slips away after a
//! few seconds (hovering pauses that, and gives back at least three seconds when you leave).
//!
//! Each card is a per-pixel-alpha layered window drawn by Direct2D into a DIB and pushed with
//! UpdateLayeredWindow. A card redraws only while it animates or counts down; at rest it costs
//! nothing.

use crate::capture::{self, Image, Rect};
use crate::gfx::{self, hex, rectf, rrect};
use crate::util::{ease_in, ease_out, ease_tactile, now_ms};
use std::cell::RefCell;
use windows::core::{w, Interface};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// What a card asks the app to do.
pub enum Event {
    /// The pointer arrived: start the editor's webview now so a click opens it at once.
    Prewarm(u64),
    Edit(u64),
    Copy(u64),
    Save(u64),
    Reveal(u64),
    CopyText(u64),
    Pin(u64),
    /// A recording's card: open the video in the default player.
    Play(u64),
    /// Start a drag; the app runs it (it owns the files) and reports back with `dropped`.
    Drag { id: u64, hwnd: HWND, card: Image, gx: i32, gy: i32 },
    Closed(u64),
}

const CARD_W: f32 = 368.0;
const CARD_H: f32 = 208.0;
const MIN_W: f32 = 160.0;
const MIN_H: f32 = 104.0;
const RADIUS: f32 = 10.0;
const INSET: f32 = 16.0;
const GAP: f32 = 10.0;
const MARGIN: f32 = 30.0; // room for the shadow
const ENTER_MS: f64 = 240.0;
const LEAVE_MS: f64 = 170.0;
const HOVER_MS: f64 = 140.0;
const MAX_CARDS: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hot {
    None,
    Body,
    Close,
    Copy,
    Save,
    Edit,
}

#[derive(Clone, Copy, PartialEq)]
enum Leave {
    Closed,
    Dropped,
}

struct Card {
    id: u64,
    hwnd: HWND,
    img: Image,
    bmp: Option<ID2D1Bitmap>,
    s: f32,
    work: Rect,
    left: bool,
    cw: f32,
    ch: f32,
    // window position: where it is drawn now and where it is going
    x: f32,
    y: f32,
    from_y: f32,
    to_y: f32,
    move_t0: f64,
    born: f64,
    leaving: Option<(f64, Leave)>,
    hover: bool,
    hover_t0: f64,
    hot: Hot,
    down: Option<(i32, i32)>,
    pressed: bool,
    ghost: bool,
    ghost_t0: f64,
    /// Dismiss time, or the time left while paused.
    deadline: Option<f64>,
    paused_left: Option<f64>,
    dismiss_ms: f64,
    editing: bool,
    pulse_t0: Option<f64>,
    flash: Option<(f64, &'static str)>,
    calm: bool,
    /// A recording's length ("0:12"): its card plays rather than edits.
    video: Option<String>,
    /// Whether the editor webview has already been prewarmed for this card.
    prewarmed: bool,
    /// Active WM_TIMER interval in ms (0 when stopped).
    timer_ms: u32,
    // the DIB the card is drawn into
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    dw: i32,
    dh: i32,
}

thread_local! {
    static CARDS: RefCell<Vec<Card>> = const { RefCell::new(Vec::new()) };
    static RT: RefCell<Option<ID2D1DCRenderTarget>> = const { RefCell::new(None) };
    static SINK: RefCell<Option<Box<dyn Fn(Event)>>> = const { RefCell::new(None) };
}

pub fn set_sink(f: Box<dyn Fn(Event)>) {
    SINK.with(|s| *s.borrow_mut() = Some(f));
}

fn emit(e: Event) {
    SINK.with(|s| {
        if let Some(f) = s.borrow().as_ref() {
            f(e)
        }
    });
}

/// The cards' shared render target. It rasterises on the CPU: a card is a few hundred pixels
/// across, and a hardware target would keep a GPU device (tens of MB) resident for as long as a
/// card is up. It is dropped with the last card.
fn rt() -> ID2D1DCRenderTarget {
    RT.with(|r| {
        r.borrow_mut()
            .get_or_insert_with(|| {
            gfx::with(|g| unsafe {
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    ..Default::default()
                };
                g.d2d.CreateDCRenderTarget(&props).expect("DC render target")
            })
        })
        .clone()
    })
}

/// The strip a card can occupy at the monitor's edge (the widest card, its inset and a gap), in
/// pixels at 100%: the editor keeps clear of it so the card can still be dragged out.
pub fn column_width() -> f64 {
    (CARD_W + 2.0 * INSET) as f64
}

/// Card size for an image: fits the 368x208 box, never smaller than 160x104.
fn card_size(w: u32, h: u32, s: f32) -> (f32, f32) {
    let (bw, bh) = (CARD_W * s, CARD_H * s);
    let k = (bw / w as f32).min(bh / h as f32);
    let (cw, ch) = (w as f32 * k, h as f32 * k);
    (cw.max(MIN_W * s).round(), ch.max(MIN_H * s).round())
}

/// The content image for a card: the capture scaled to fit inside the card.
fn content(full: &Image, cw: f32, ch: f32) -> Image {
    capture::downscale(full, cw as u32, ch as u32)
}

pub struct Opts {
    pub dismiss_secs: u32,
    pub left: bool,
    pub calm: bool,
    /// A recording's length in milliseconds.
    pub video_ms: Option<u64>,
}

impl Opts {
    pub fn from_settings(s: &crate::settings::Settings) -> Opts {
        Opts { dismiss_secs: s.dismiss_secs, left: s.corner == "left", calm: s.calm(), video_ms: None }
    }
}

pub fn duration_label(ms: u64) -> String {
    let s = (ms + 500) / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Shows a new card for capture `id`. `rect` is where it was on screen (it picks the monitor).
pub fn show(id: u64, full: &Image, rect: Rect, o: Opts) {
    let mons = capture::monitors();
    let (cx, cy) = rect.center();
    let Some(mon) = capture::monitor_at(&mons, cx, cy).cloned() else { return };
    let s = mon.scale;
    let (cw, ch) = card_size(full.w, full.h, s);
    let img = content(full, cw, ch);
    let m = (MARGIN * s).round();
    let (dw, dh) = ((cw + 2.0 * m) as i32, (ch + 2.0 * m) as i32);
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        static mut REGISTERED: bool = false;
        if !REGISTERED {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                lpszClassName: w!("ScreenCutThumb"),
                ..Default::default()
            };
            RegisterClassExW(&wc);
            REGISTERED = true;
        }
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            w!("ScreenCutThumb"),
            w!("ScreenCut thumbnail"),
            WS_POPUP,
            0,
            0,
            dw,
            dh,
            None,
            None,
            Some(hinst.into()),
            None,
        ) else {
            return;
        };
        // Never in a capture of its own: the next screenshot sees what is behind the card.
        // (SCREENCUT_SHOW_IN_CAPTURE=1 turns this off, so tests can photograph the card.)
        if std::env::var_os("SCREENCUT_SHOW_IN_CAPTURE").is_none() {
            let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        }
        let (dc, dib, old) = make_dib(dw, dh);
        let now = now_ms();
        let card = Card {
            id,
            hwnd,
            img,
            bmp: None,
            s,
            work: mon.work,
            left: o.left,
            cw,
            ch,
            x: 0.0,
            y: 0.0,
            from_y: 0.0,
            to_y: 0.0,
            move_t0: 0.0,
            born: now,
            leaving: None,
            hover: false,
            hover_t0: 0.0,
            hot: Hot::None,
            down: None,
            pressed: false,
            ghost: false,
            ghost_t0: 0.0,
            deadline: (o.dismiss_secs > 0).then(|| now + ENTER_MS + o.dismiss_secs as f64 * 1000.0),
            paused_left: None,
            dismiss_ms: o.dismiss_secs as f64 * 1000.0,
            editing: false,
            pulse_t0: None,
            flash: None,
            calm: o.calm,
            video: o.video_ms.map(duration_label),
            prewarmed: false,
            timer_ms: 0,
            dc,
            dib,
            old,
            dw,
            dh,
        };
        CARDS.with(|c| {
            let mut cards = c.borrow_mut();
            // Keep three: the oldest on this monitor leaves when a fourth arrives.
            let same: Vec<usize> = cards.iter().enumerate().filter(|(_, k)| k.work == mon.work && k.leaving.is_none()).map(|(i, _)| i).collect();
            if same.len() >= MAX_CARDS {
                let i = same[0];
                cards[i].leaving = Some((now, Leave::Closed));
            }
            cards.push(card);
        });
        layout(true);
        CARDS.with(|c| {
            let mut cards = c.borrow_mut();
            if let Some(k) = cards.iter_mut().find(|k| k.id == id) {
                k.y = k.to_y;
                k.from_y = k.to_y;
                k.render();
                let _ = ShowWindow(k.hwnd, SW_SHOWNOACTIVATE);
                k.sync_timer(now);
            }
        });
    }
}

unsafe fn make_dib(w: i32, h: i32) -> (HDC, HBITMAP, HGDIOBJ) {
    let dc = CreateCompatibleDC(None);
    let bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let dib = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
    let old = SelectObject(dc, dib.into());
    (dc, dib, old)
}

/// Places every card: newest at the bottom of its monitor's corner, older ones above.
fn layout(new_card: bool) {
    CARDS.with(|c| {
        let mut cards = c.borrow_mut();
        let now = now_ms();
        let works: Vec<Rect> = cards.iter().map(|k| k.work).collect();
        for work in works.iter().copied().collect::<std::collections::BTreeSet<_>>() {
            let mut stack_h = 0.0;
            for k in cards.iter_mut().rev().filter(|k| k.work == work && k.leaving.is_none()) {
                let s = k.s;
                let m = (MARGIN * s).round();
                let to_y = work.b as f32 - INSET * s - k.ch - m - stack_h;
                stack_h += k.ch + GAP * s;
                let x = if k.left { work.l as f32 + INSET * s - m } else { work.r as f32 - INSET * s - k.cw - m };
                k.x = x;
                if (k.to_y - to_y).abs() > 0.5 {
                    k.from_y = if k.to_y == 0.0 { to_y } else { k.y };
                    k.to_y = to_y;
                    k.move_t0 = now;
                    if !new_card || k.born != now {
                        k.sync_timer(now);
                    }
                }
            }
        }
    });
}

impl std::cmp::PartialOrd for Rect {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl std::cmp::Ord for Rect {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        (self.l, self.t, self.r, self.b).cmp(&(o.l, o.t, o.r, o.b))
    }
}

fn icon(name: &str) -> &'static str {
    match name {
        "x" => "M5.5 5.5 14.5 14.5M14.5 5.5 5.5 14.5",
        "copy" => "M8.75 7h5.75A1.75 1.75 0 0 1 16.25 8.75v5.75A1.75 1.75 0 0 1 14.5 16.25H8.75A1.75 1.75 0 0 1 7 14.5V8.75A1.75 1.75 0 0 1 8.75 7ZM13 7V5.5a1.75 1.75 0 0 0-1.75-1.75H5.5A1.75 1.75 0 0 0 3.75 5.5v5.75A1.75 1.75 0 0 0 5.5 13H7",
        "save" => "M10 3.5v9M6.5 9 10 12.5 13.5 9M4 16.25h12",
        "edit" => "M12.6 4.4a1.9 1.9 0 0 1 2.7 2.7L7.6 14.8 4.25 15.75 5.2 12.4ZM11.25 5.75l2.95 2.95",
        "check" => "m4.5 10.5 3.5 3.5 7.5-8",
        "play" => "M6.5 4.75v10.5a.6.6 0 0 0 .9.52l8.6-5.25a.6.6 0 0 0 0-1.04L7.4 4.23a.6.6 0 0 0-.9.52Z",
        _ => "",
    }
}

impl Card {
    fn m(&self) -> f32 {
        (MARGIN * self.s).round()
    }

    /// Button rectangles in window coordinates (card at (m, m)). Stack-allocated to avoid heap
    /// allocations during WM_MOUSEMOVE / WM_NCHITTEST.
    fn zones(&self) -> ([Option<(Hot, D2D_RECT_F)>; 4], usize) {
        let (s, m) = (self.s, self.m());
        let (l, t, r, b) = (m, m, m + self.cw, m + self.ch);
        let close_d = 22.0 * s;
        let bs = 28.0 * s;
        let pad = 8.0 * s;
        let mut out = [None; 4];
        let mut n = 0;
        out[n] = Some((Hot::Close, rectf(r - 6.0 * s - close_d, t + 6.0 * s, r - 6.0 * s, t + 6.0 * s + close_d)));
        n += 1;
        out[n] = Some((Hot::Copy, rectf(l + pad, b - pad - bs, l + pad + bs, b - pad)));
        n += 1;
        // A recording is already in its folder: no Save.
        if self.video.is_none() {
            out[n] = Some((Hot::Save, rectf(l + pad + bs + 6.0 * s, b - pad - bs, l + pad + 2.0 * bs + 6.0 * s, b - pad)));
            n += 1;
        }
        let ew = if self.cw > 170.0 * s { 64.0 * s } else { bs };
        out[n] = Some((Hot::Edit, rectf(r - pad - ew, b - pad - bs, r - pad, b - pad)));
        n += 1;
        (out, n)
    }

    fn hit(&self, x: i32, y: i32) -> Hot {
        let (fx, fy) = (x as f32, y as f32);
        let m = self.m();
        if fx < m || fy < m || fx > m + self.cw || fy > m + self.ch {
            return Hot::None;
        }
        let (zones, n) = self.zones();
        for (h, r) in zones[..n].iter().flatten() {
            if fx >= r.left && fx <= r.right && fy >= r.top && fy <= r.bottom {
                return *h;
            }
        }
        Hot::Body
    }

    fn anim_t(&self, t0: f64, dur: f64) -> f64 {
        if self.calm {
            return 1.0;
        }
        ((now_ms() - t0) / dur).clamp(0.0, 1.0)
    }

    /// True while a smooth motion animation (enter, leave, hover fade, stack glide, ghost, pulse,
    /// flash) is active and wants ~60 fps.
    fn motion_active(&self, now: f64) -> bool {
        let pending = |t0: f64, d: f64| !self.calm && now - t0 < d;
        pending(self.born, ENTER_MS)
            || self.leaving.is_some()
            || pending(self.hover_t0, HOVER_MS)
            || pending(self.move_t0, 260.0)
            || pending(self.ghost_t0, 320.0)
            || self.pulse_t0.map(|t| now - t < 700.0).unwrap_or(false)
            || self.flash.map(|(t, _)| now - t < 1100.0).unwrap_or(false)
    }

    /// Desired WM_TIMER period in ms: 15 ms during motion, 33 ms when only the hairline countdown
    /// bar is ticking, 0 when completely at rest.
    fn desired_timer_ms(&self, now: f64) -> u32 {
        if self.motion_active(now) {
            15
        } else if self.deadline.is_some() && !self.hover && !self.editing {
            33
        } else {
            0
        }
    }

    fn sync_timer(&mut self, now: f64) {
        let want = self.desired_timer_ms(now);
        if want != self.timer_ms {
            unsafe {
                if want == 0 {
                    let _ = KillTimer(Some(self.hwnd), 1);
                } else {
                    let _ = SetTimer(Some(self.hwnd), 1, want, None);
                }
            }
            self.timer_ms = want;
        }
    }

    fn render(&mut self) {
        let rt = rt();
        let now = now_ms();
        let s = self.s;
        let m = self.m();
        unsafe {
            let r = RECT { left: 0, top: 0, right: self.dw, bottom: self.dh };
            if rt.BindDC(self.dc, &r).is_err() {
                return;
            }
            let rt0: ID2D1RenderTarget = rt.cast().unwrap();
            if self.bmp.is_none() {
                let bp = D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                };
                self.bmp = rt0.CreateBitmap(D2D_SIZE_U { width: self.img.w, height: self.img.h }, Some(self.img.px.as_ptr() as _), self.img.w * 4, &bp).ok();
            }
            rt0.BeginDraw();
            rt0.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));

            // Motion: enter (slide in from the edge, grow, fade), leave (slide out, fade), hover
            // (a 1.5% lift), press (Vellum's 0.97 give), drag ghost (sinks and fades).
            let enter = ease_out(self.anim_t(self.born, ENTER_MS));
            let mut opacity = enter;
            let dir = if self.left { -1.0 } else { 1.0 };
            let mut dx = (1.0 - enter) * 24.0 * s as f64 * dir;
            let mut scale = 0.94 + 0.06 * enter;
            if let Some((t0, _)) = self.leaving {
                // t0 can lie in the future: a dropped card holds its "Dropped" badge first.
                let l = ease_in(self.anim_t(t0, LEAVE_MS));
                opacity *= 1.0 - l;
                dx += l * 28.0 * s as f64 * dir;
                scale *= 1.0 - 0.04 * l;
            }
            let h = {
                let t = ease_out(self.anim_t(self.hover_t0, HOVER_MS));
                if self.hover {
                    t
                } else {
                    1.0 - t
                }
            };
            scale *= 1.0 + 0.015 * h;
            if self.pressed {
                scale *= 0.97;
            }
            let g = {
                let t = self.anim_t(self.ghost_t0, 320.0);
                if self.ghost {
                    ease_out(t)
                } else {
                    1.0 - ease_tactile(t)
                }
            };
            scale *= 1.0 - 0.06 * g;
            opacity *= 1.0 - 0.55 * g;

            let (l, t, rr, b) = (m, m, m + self.cw, m + self.ch);
            let (cx, cy) = ((l + rr) / 2.0, (t + b) / 2.0);
            rt0.SetTransform(&gfx::scale_at(scale as f32, cx, cy, dx as f32, 0.0));

            let rad = RADIUS * s;
            let br = gfx::brush(&rt0, hex(0, 0.0));
            gfx::soft_shadow_with(&rt0, &br, rectf(l, t, rr, b), rad, 18.0 * s, 8.0 * s, 0.95);
            br.SetColor(&hex(gfx::BG_SURFACE, 1.0));
            rt0.FillRoundedRectangle(&rrect(l, t, rr, b, rad), &br);

            // The image, clipped to the card's rounded corners.
            let clip = gfx::with(|gg| gg.d2d.CreateRoundedRectangleGeometry(&rrect(l, t, rr, b, rad)).ok());
            let layer = rt0.CreateLayer(None).ok();
            if let (Some(clip), Some(layer)) = (clip, layer) {
                let params = D2D1_LAYER_PARAMETERS {
                    contentBounds: rectf(-1e6, -1e6, 1e6, 1e6),
                    geometricMask: std::mem::ManuallyDrop::new(Some(clip.cast().unwrap())),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: gfx::identity(),
                    opacity: 1.0,
                    opacityBrush: std::mem::ManuallyDrop::new(None),
                    layerOptions: D2D1_LAYER_OPTIONS_NONE,
                };
                rt0.PushLayer(&params, &layer);
                if let Some(bmp) = &self.bmp {
                    let (iw, ih) = (self.img.w as f32, self.img.h as f32);
                    let ix = l + ((self.cw - iw) / 2.0).round();
                    let iy = t + ((self.ch - ih) / 2.0).round();
                    rt0.DrawBitmap(bmp, Some(&rectf(ix, iy, ix + iw, iy + ih)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                }
                // Hover scrim: the image darkens toward the bottom so the buttons read.
                if h > 0.0 {
                    let stops = [
                        D2D1_GRADIENT_STOP { position: 0.0, color: hex(0x000000, 0.0) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: hex(gfx::BG_WELL, 0.78 * h as f32) },
                    ];
                    if let Ok(coll) = rt0.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
                        let lp = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: gfx::pt(0.0, b - 58.0 * s), endPoint: gfx::pt(0.0, b) };
                        if let Ok(gb) = rt0.CreateLinearGradientBrush(&lp, None, &coll) {
                            rt0.FillRectangle(&rectf(l, b - 58.0 * s, rr, b), &gb);
                        }
                    }
                    br.SetColor(&hex(gfx::BG_WELL, 0.18 * h as f32));
                    rt0.FillRectangle(&rectf(l, t, rr, b - 58.0 * s), &br);
                }
                // Countdown: a hairline along the foot that runs down, as on Vellum's toasts.
                if let (Some(dl), false, false) = (self.deadline, self.hover, self.editing) {
                    let left = ((dl - now) / self.dismiss_ms.max(1.0)).clamp(0.0, 1.0) as f32;
                    let w = (rr - l - 24.0 * s) * left;
                    let fade = 1.0 - h as f32;
                    // A dark track under the bar, so it reads over white and dark captures alike.
                    let (y0, y1) = (b - 4.5 * s, b - 2.0 * s);
                    br.SetColor(&hex(gfx::BG_WELL, 0.55 * fade));
                    rt0.FillRoundedRectangle(&rrect(l + 12.0 * s, y0, rr - 12.0 * s, y1, (y1 - y0) / 2.0), &br);
                    // Vellum's toast life line: a neutral hairline, not violet.
                    br.SetColor(&hex(gfx::TEXT, 0.62 * fade));
                    rt0.FillRoundedRectangle(&rrect(l + 12.0 * s, y0, l + 12.0 * s + w, y1, (y1 - y0) / 2.0), &br);
                }
                rt0.PopLayer();
            }

            // Rim: hairline at rest, a brighter white rim under the pointer (Vellum keeps hover
            // neutral), the main colour only for the moment an edit lands, which is live.
            let pulse = self.pulse_t0.map(|t0| 1.0 - ((now - t0) / 700.0).clamp(0.0, 1.0)).unwrap_or(0.0) as f32;
            let rim_a = (0.13 + 0.2 * h as f32).max(pulse);
            let rim_c = if pulse > 0.0 { gfx::LIVE_2 } else { gfx::TEXT };
            br.SetColor(&hex(rim_c, rim_a));
            rt0.DrawRoundedRectangle(&rrect(l + 0.5, t + 0.5, rr - 0.5, b - 0.5, rad - 0.5), &br, 1.0, None);
            if pulse > 0.0 {
                // A crisp ring, no haze, as Vellum's live states ring rather than glow.
                br.SetColor(&hex(gfx::LIVE, 0.5 * pulse));
                rt0.DrawRoundedRectangle(&rrect(l - 2.0, t - 2.0, rr + 2.0, b + 2.0, rad + 2.0), &br, 2.0, None);
            }
            br.SetColor(&hex(0xffffff, 0.07));
            rt0.DrawLine(gfx::pt(l + rad, t + 1.0), gfx::pt(rr - rad, t + 1.0), &br, 1.0, None);

            if self.editing {
                self.chip(&rt0, &br, l + 8.0 * s, t + 8.0 * s, "edit", Some("Editing"), gfx::LIVE_PALE, 1.0);
            } else if let Some(d) = &self.video {
                // A recording's length on a neutral tag: it is a fact, not something live.
                self.tag(&rt0, &br, l + 8.0 * s, t + 8.0 * s, "play", d);
            }
            if h > 0.01 {
                let (zones, n) = self.zones();
                for (hot, z) in zones[..n].iter().copied().flatten() {
                    let on = self.hot == hot;
                    match hot {
                        Hot::Close => self.round_button(&rt0, &br, z, "x", on, h as f32, true),
                        Hot::Copy => self.round_button(&rt0, &br, z, "copy", on, h as f32, false),
                        Hot::Save => self.round_button(&rt0, &br, z, "save", on, h as f32, false),
                        Hot::Edit => {
                            let (ic, word) = if self.video.is_some() { ("play", "Play") } else { ("edit", "Edit") };
                            let label = (z.right - z.left > 40.0 * s).then_some(word);
                            self.button_label(&rt0, &br, z, ic, label, on, h as f32);
                        }
                        _ => {}
                    }
                }
            }
            if let Some((t0, what)) = self.flash {
                let age = now - t0;
                let a = if age < 140.0 { ease_out(age / 140.0) } else { 1.0 - ease_in(((age - 800.0) / 300.0).clamp(0.0, 1.0)) } as f32;
                if a > 0.0 {
                    self.flash_badge(&rt0, &br, (l + rr) / 2.0, (t + b) / 2.0, what, a, ((age / 380.0).clamp(0.0, 1.0)) as f32);
                }
            }
            let _ = rt0.EndDraw(None, None);

            let size = SIZE { cx: self.dw, cy: self.dh };
            let pos = POINT { x: self.x.round() as i32, y: self.y.round() as i32 };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (opacity.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.hwnd, None, Some(&pos), Some(&size), Some(self.dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
        }
    }

    unsafe fn round_button(&self, rt: &ID2D1RenderTarget, br: &ID2D1SolidColorBrush, z: D2D_RECT_F, ic: &str, on: bool, a: f32, small: bool) {
        let s = self.s;
        // Soft rectangles, never circles (Vellum's Shape Rule): the 22px close mark takes --r-soft,
        // the 32px buttons a button's radius.
        let rad = if small { 5.0 * s } else { 8.0 * s };
        // Opaque menu panels over the capture (a translucent fill would vanish on a white page),
        // with Vellum's control rim and top lip.
        br.SetColor(&hex(if on { gfx::BG_PRESSED } else { gfx::BG_MENU }, a));
        rt.FillRoundedRectangle(&rrect(z.left, z.top, z.right, z.bottom, rad), br);
        br.SetColor(&hex(0xffffff, if on { 0.24 } else { 0.14 } * a));
        rt.DrawRoundedRectangle(&rrect(z.left + 0.5, z.top + 0.5, z.right - 0.5, z.bottom - 0.5, rad), br, 1.0, None);
        br.SetColor(&hex(0xffffff, 0.06 * a));
        rt.DrawLine(gfx::pt(z.left + rad, z.top + 1.5), gfx::pt(z.right - rad, z.top + 1.5), br, 1.0, None);
        let isz = if small { 12.0 * s } else { 16.0 * s };
        let k = isz / 20.0;
        let (ix, iy) = ((z.left + z.right - isz) / 2.0, (z.top + z.bottom - isz) / 2.0);
        let geo = gfx::svg(icon(ic), k, ix, iy, false);
        br.SetColor(&hex(if on { 0xffffff } else { gfx::TEXT }, a));
        rt.DrawGeometry(&geo, br, 1.5 * k.max(0.8) * (20.0 / 20.0), &gfx::stroke_style());
    }

    unsafe fn button_label(&self, rt: &ID2D1RenderTarget, br: &ID2D1SolidColorBrush, z: D2D_RECT_F, ic: &str, label: Option<&str>, on: bool, a: f32) {
        let s = self.s;
        let Some(label) = label else {
            self.round_button(rt, br, z, ic, on, a, false);
            return;
        };
        // The primary action: Vellum's pearl cap with ink text (a white top edge and a shaded
        // foot; solid lines rather than a gradient brush, which cost the process ~4 MB), white
        // under the pointer, with a dark keyline so it holds its edge over a white capture.
        let rad = 8.0 * s;
        br.SetColor(&hex(if on { 0xffffff } else { gfx::PRIMARY }, a));
        rt.FillRoundedRectangle(&rrect(z.left, z.top, z.right, z.bottom, rad), br);
        br.SetColor(&hex(0xffffff, a));
        rt.DrawLine(gfx::pt(z.left + rad, z.top + 0.5), gfx::pt(z.right - rad, z.top + 0.5), br, 1.0, None);
        br.SetColor(&hex(0x000000, 0.16 * a));
        rt.DrawLine(gfx::pt(z.left + rad, z.bottom - 0.5), gfx::pt(z.right - rad, z.bottom - 0.5), br, 1.0, None);
        br.SetColor(&hex(0x000000, 0.35 * a));
        rt.DrawRoundedRectangle(&rrect(z.left - 0.5, z.top - 0.5, z.right + 0.5, z.bottom + 0.5, 8.0 * s + 0.5), br, 1.0, None);
        let isz = 15.0 * s;
        let k = isz / 20.0;
        let fmt = gfx::with(|g| g.text(12.5 * s, 600));
        let (lay, lw, lh) = gfx::with(|g| g.layout(label, &fmt));
        let total = isz + 5.0 * s + lw;
        let x0 = (z.left + z.right - total) / 2.0;
        let geo = gfx::svg(icon(ic), k, x0, (z.top + z.bottom - isz) / 2.0, false);
        br.SetColor(&hex(gfx::TEXT_INV, a));
        rt.DrawGeometry(&geo, br, 1.5 * k, &gfx::stroke_style());
        rt.DrawTextLayout(gfx::pt(x0 + isz + 5.0 * s, (z.top + z.bottom - lh) / 2.0), &lay, br, windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE);
    }

    unsafe fn chip(&self, rt: &ID2D1RenderTarget, br: &ID2D1SolidColorBrush, x: f32, y: f32, ic: &str, label: Option<&str>, color: u32, a: f32) {
        let s = self.s;
        let fmt = gfx::with(|g| g.text(11.5 * s, 600));
        let (lay, lw, lh) = gfx::with(|g| g.layout(label.unwrap_or(""), &fmt));
        let h = 22.0 * s;
        let isz = 12.0 * s;
        let w = 8.0 * s + isz + 5.0 * s + lw + 9.0 * s;
        // Opaque, so the label holds its contrast over a white capture.
        // An open editor is live, so the chip carries the main colour's wash and rim.
        // A tag's soft rectangle (radius 6), not a capsule: Vellum's Shape Rule.
        let rad = 6.0 * s;
        br.SetColor(&hex(gfx::BG_MENU, a));
        rt.FillRoundedRectangle(&rrect(x, y, x + w, y + h, rad), br);
        br.SetColor(&hex(gfx::LIVE, 0.14 * a));
        rt.FillRoundedRectangle(&rrect(x, y, x + w, y + h, rad), br);
        br.SetColor(&hex(gfx::LIVE, 0.38 * a));
        rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5, rad), br, 1.0, None);
        br.SetColor(&hex(color, a));
        let geo = gfx::svg(icon(ic), isz / 20.0, x + 8.0 * s, y + (h - isz) / 2.0, false);
        rt.DrawGeometry(&geo, br, 1.6 * isz / 20.0, &gfx::stroke_style());
        rt.DrawTextLayout(gfx::pt(x + 8.0 * s + isz + 5.0 * s, y + (h - lh) / 2.0), &lay, br, windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE);
    }

    /// A neutral tag: an opaque menu panel with a white rim, the radius-6 tag shape.
    unsafe fn tag(&self, rt: &ID2D1RenderTarget, br: &ID2D1SolidColorBrush, x: f32, y: f32, ic: &str, label: &str) {
        let s = self.s;
        let fmt = gfx::with(|g| g.text(11.5 * s, 600));
        let (lay, lw, lh) = gfx::with(|g| g.layout(label, &fmt));
        let h = 22.0 * s;
        let isz = 11.0 * s;
        let w = 8.0 * s + isz + 5.0 * s + lw + 9.0 * s;
        let rad = 6.0 * s;
        br.SetColor(&hex(gfx::BG_MENU, 1.0));
        rt.FillRoundedRectangle(&rrect(x, y, x + w, y + h, rad), br);
        br.SetColor(&hex(0xffffff, 0.18));
        rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5, rad), br, 1.0, None);
        br.SetColor(&hex(gfx::TEXT, 1.0));
        let geo = gfx::svg(icon(ic), isz / 20.0, x + 8.0 * s, y + (h - isz) / 2.0, true);
        rt.FillGeometry(&geo, br, None);
        rt.DrawTextLayout(gfx::pt(x + 8.0 * s + isz + 5.0 * s, y + (h - lh) / 2.0), &lay, br, windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE);
    }

    /// "Copied" / "Saved" / "Dropped": a white check drawn in, centred on the card (success is
    /// white with a drawn check in Vellum).
    unsafe fn flash_badge(&self, rt: &ID2D1RenderTarget, br: &ID2D1SolidColorBrush, cx: f32, cy: f32, what: &str, a: f32, draw: f32) {
        let s = self.s;
        let fmt = gfx::with(|g| g.text(12.5 * s, 600));
        let (lay, lw, lh) = gfx::with(|g| g.layout(what, &fmt));
        let h = 32.0 * s;
        let isz = 16.0 * s;
        let w = 10.0 * s + isz + 6.0 * s + lw + 14.0 * s;
        let (x, y) = (cx - w / 2.0, cy - h / 2.0);
        // Vellum's toast shape (radius 10), not a capsule: the Shape Rule.
        let rad = 10.0 * s;
        gfx::soft_shadow_with(rt, br, rectf(x, y, x + w, y + h), rad, 10.0 * s, 4.0 * s, 0.8 * a);
        br.SetColor(&hex(gfx::BG_MENU, 0.97 * a));
        rt.FillRoundedRectangle(&rrect(x, y, x + w, y + h, rad), br);
        br.SetColor(&hex(gfx::OK, 0.18 * a));
        rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5, rad), br, 1.0, None);
        br.SetColor(&hex(gfx::OK, a));
        let geo = gfx::svg(icon("check"), isz / 20.0, x + 10.0 * s, y + (h - isz) / 2.0, false);
        // The check is drawn on, not switched on (a dash that shortens).
        let props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 10.0,
            dashStyle: D2D1_DASH_STYLE_CUSTOM,
            dashOffset: 0.0,
        };
        let len = 18.0; // path length in stroke widths
        let dashes = [len * draw.max(0.001), len * 2.0];
        let st = gfx::with(|g| g.base().CreateStrokeStyle(&props, Some(&dashes)).ok());
        if let Some(st) = st {
            rt.DrawGeometry(&geo, br, 2.0 * isz / 20.0, &st);
        }
        br.SetColor(&hex(gfx::TEXT, a));
        rt.DrawTextLayout(gfx::pt(x + 10.0 * s + isz + 6.0 * s, y + (h - lh) / 2.0), &lay, br, windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE);
    }

    /// Advances motion and timers; returns false once the card has left and can be destroyed.
    fn tick(&mut self) -> bool {
        let now = now_ms();
        // glide to the stack slot
        let mt = ease_out(self.anim_t(self.move_t0, 260.0));
        self.y = self.from_y + (self.to_y - self.from_y) * mt as f32;
        if let Some((t0, _)) = self.leaving {
            if (self.calm && now >= t0) || now - t0 > LEAVE_MS {
                return false;
            }
        } else if let Some(dl) = self.deadline {
            if !self.hover && !self.editing && !self.ghost && now >= dl {
                self.leaving = Some((now, Leave::Closed));
            }
        }
        true
    }

    fn set_hover(&mut self, on: bool) {
        if self.hover == on {
            return;
        }
        let now = now_ms();
        // Reverse from wherever the current fade is, so quick in-and-out never jumps.
        let t = ((now - self.hover_t0) / HOVER_MS).clamp(0.0, 1.0);
        self.hover_t0 = now - (1.0 - t) * HOVER_MS;
        self.hover = on;
        if on {
            if let Some(dl) = self.deadline {
                self.paused_left = Some((dl - now).max(0.0));
            }
        } else if let Some(left) = self.paused_left.take() {
            self.deadline = Some(now + left.max(3000.0));
        }
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.dib.into());
            let _ = DeleteDC(self.dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn with_card<R>(hwnd: HWND, f: impl FnOnce(&mut Card) -> R) -> Option<R> {
    // A message sent back while a card is being handled (SetCapture, ReleaseCapture) finds the
    // list borrowed and gets the default handling instead.
    CARDS.with(|c| c.try_borrow_mut().ok()?.iter_mut().find(|k| k.hwnd == hwnd).map(f))
}

fn with_id<R>(id: u64, f: impl FnOnce(&mut Card) -> R) -> Option<R> {
    CARDS.with(|c| c.try_borrow_mut().ok()?.iter_mut().find(|k| k.id == id).map(f))
}

// ---------------------------------------------------------------------------------------------
// Calls from the app

pub fn has(id: u64) -> bool {
    with_id(id, |_| ()).is_some()
}

/// The captures that have a card on screen.
pub fn ids() -> Vec<u64> {
    CARDS.with(|c| c.borrow().iter().map(|k| k.id).collect())
}

pub fn set_editing(id: u64, on: bool) {
    with_id(id, |k| {
        k.editing = on;
        if !on {
            // A fresh count once the editor closes, so the edited card is there to drag.
            if k.dismiss_ms > 0.0 {
                k.deadline = Some(now_ms() + k.dismiss_ms);
                k.paused_left = None;
            }
        }
        k.render();
        k.sync_timer(now_ms());
    });
}

/// Swaps in the edited image: the card takes the new shape and pulses violet once.
pub fn update(id: u64, full: &Image) {
    let changed = with_id(id, |k| {
        let (cw, ch) = card_size(full.w, full.h, k.s);
        k.img = content(full, cw, ch);
        k.bmp = None;
        let resized = (cw, ch) != (k.cw, k.ch);
        if resized {
            k.cw = cw;
            k.ch = ch;
            let m = k.m();
            let (dw, dh) = ((cw + 2.0 * m) as i32, (ch + 2.0 * m) as i32);
            unsafe {
                SelectObject(k.dc, k.old);
                let _ = DeleteObject(k.dib.into());
                let _ = DeleteDC(k.dc);
                (k.dc, k.dib, k.old) = make_dib(dw, dh);
            }
            k.dw = dw;
            k.dh = dh;
        }
        k.pulse_t0 = Some(now_ms());
        resized
    });
    if changed == Some(true) {
        layout(false);
    }
    with_id(id, |k| {
        k.render();
        k.sync_timer(now_ms());
    });
}

pub fn flash(id: u64, what: &'static str) {
    with_id(id, |k| {
        let now = now_ms();
        k.flash = Some((now, what));
        k.render();
        k.sync_timer(now);
    });
}

/// The drag finished: leave on a drop (unless Alt was held to keep it), spring back otherwise.
pub fn dropped(id: u64, ok: bool, close_after: bool) {
    let keep = unsafe { GetKeyState(VK_MENU.0 as i32) } < 0;
    with_id(id, |k| {
        let now = now_ms();
        k.ghost = false;
        k.ghost_t0 = now;
        k.down = None;
        k.pressed = false;
        if ok {
            k.flash = Some((now, "Dropped"));
            if close_after && !keep {
                k.leaving = Some((now + 380.0, Leave::Dropped));
            }
        }
        k.render();
        k.sync_timer(now);
    });
}

pub fn close(id: u64) {
    with_id(id, |k| {
        let now = now_ms();
        if k.leaving.is_none() {
            k.leaving = Some((now, Leave::Closed));
        }
        k.sync_timer(now);
    });
}

pub fn close_all() {
    CARDS.with(|c| {
        let now = now_ms();
        for k in c.borrow_mut().iter_mut() {
            if k.leaving.is_none() {
                k.leaving = Some((now, Leave::Closed));
            }
            k.sync_timer(now);
        }
    });
}

/// The card as a drag image: the content with rounded corners and a hairline rim.
fn drag_image(k: &Card) -> Image {
    let mut img = k.img.clone();
    capture::round_corners(&mut img, RADIUS * k.s);
    img
}

// ---------------------------------------------------------------------------------------------

fn client_pt(lp: LPARAM) -> (i32, i32) {
    ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32)
}

enum After {
    None,
    Emit(Event),
    Destroy(u64),
    Menu(u64, bool),
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let after = match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER => with_card(hwnd, |k| {
            if !k.tick() {
                return After::Destroy(k.id);
            }
            k.render();
            k.sync_timer(now_ms());
            After::None
        }),
        WM_MOUSEMOVE => with_card(hwnd, |k| {
            if k.leaving.is_some() {
                return After::None;
            }
            let (x, y) = client_pt(lp);
            let mut ev = After::None;
            let mut dirty = false;
            if !k.hover {
                let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut tme);
                k.set_hover(true);
                dirty = true;
            }
            let hot = k.hit(x, y);
            if hot != k.hot {
                k.hot = hot;
                dirty = true;
            }
            // Only prewarm the editor WebView2 when the pointer reaches the Edit button of a
            // screenshot card — never for recordings or when copying/saving/dragging/closing.
            if !k.prewarmed && k.video.is_none() && hot == Hot::Edit {
                k.prewarmed = true;
                ev = After::Emit(Event::Prewarm(k.id));
            }
            if let Some((dx, dy)) = k.down {
                let (tx, ty) = (GetSystemMetrics(SM_CXDRAG), GetSystemMetrics(SM_CYDRAG));
                // Only the picture starts a drag: a press on Copy, Save, Edit or close that slips a
                // few pixels stays a click.
                if ((x - dx).abs() > tx || (y - dy).abs() > ty) && k.hit(dx, dy) == Hot::Body {
                    // Picked up: the card sinks back as a ghost while a copy rides the pointer.
                    let now = now_ms();
                    k.ghost = true;
                    k.ghost_t0 = now;
                    k.pressed = false;
                    let m = k.m() as i32;
                    let (gx, gy) = (dx - m - ((k.cw - k.img.w as f32) / 2.0) as i32, dy - m - ((k.ch - k.img.h as f32) / 2.0) as i32);
                    let card = drag_image(k);
                    k.down = None;
                    k.render();
                    k.sync_timer(now);
                    return After::Emit(Event::Drag { id: k.id, hwnd, card, gx: gx.clamp(0, k.img.w as i32 - 1), gy: gy.clamp(0, k.img.h as i32 - 1) });
                }
            }
            if dirty {
                k.sync_timer(now_ms());
                if k.timer_ms == 0 {
                    k.render();
                }
            }
            ev
        }),
        windows::Win32::UI::Controls::WM_MOUSELEAVE => with_card(hwnd, |k| {
            k.set_hover(false);
            k.hot = Hot::None;
            k.pressed = false;
            k.sync_timer(now_ms());
            if k.timer_ms == 0 {
                k.render();
            }
            After::None
        }),
        WM_LBUTTONDOWN => with_card(hwnd, |k| {
            let (x, y) = client_pt(lp);
            if k.hit(x, y) == Hot::None {
                return After::None;
            }
            k.down = Some((x, y));
            k.pressed = true;
            SetCapture(hwnd);
            if k.timer_ms == 0 {
                k.render();
            }
            After::None
        }),
        WM_LBUTTONUP => with_card(hwnd, |k| {
            let _ = ReleaseCapture();
            k.pressed = false;
            let Some(_) = k.down.take() else {
                if k.timer_ms == 0 {
                    k.render();
                }
                return After::None;
            };
            let (x, y) = client_pt(lp);
            let res = match k.hit(x, y) {
                Hot::Close => {
                    k.leaving = Some((now_ms(), Leave::Closed));
                    After::None
                }
                Hot::Copy => After::Emit(Event::Copy(k.id)),
                Hot::Save => After::Emit(Event::Save(k.id)),
                Hot::Edit | Hot::Body if k.video.is_some() => After::Emit(Event::Play(k.id)),
                Hot::Edit | Hot::Body => After::Emit(Event::Edit(k.id)),
                Hot::None => After::None,
            };
            k.sync_timer(now_ms());
            if k.timer_ms == 0 {
                k.render();
            }
            res
        }),
        WM_MBUTTONUP => with_card(hwnd, |k| {
            let now = now_ms();
            k.leaving = Some((now, Leave::Closed));
            k.sync_timer(now);
            After::None
        }),
        WM_RBUTTONUP => with_card(hwnd, |k| After::Menu(k.id, k.video.is_some())),
        WM_NCHITTEST => {
            // Only the card is solid; the shadow around it lets clicks through to what is behind.
            let inside = with_card(hwnd, |k| {
                let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
                let _ = ScreenToClient(hwnd, &mut p);
                k.hit(p.x, p.y) != Hot::None
            });
            return LRESULT(if inside == Some(true) { HTCLIENT as isize } else { HTTRANSPARENT as isize });
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    };
    match after {
        Some(After::Emit(e)) => emit(e),
        Some(After::Destroy(id)) => {
            let none_left = CARDS.with(|c| {
                let mut c = c.borrow_mut();
                c.retain(|k| k.id != id);
                c.is_empty()
            });
            if none_left {
                RT.with(|r| *r.borrow_mut() = None);
            }
            layout(false);
            emit(Event::Closed(id));
        }
        Some(After::Menu(id, video)) => menu(hwnd, id, video),
        _ => {}
    }
    LRESULT(0)
}

fn menu(hwnd: HWND, id: u64, video: bool) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let items: &[(u32, &str)] = if video {
            &[(9, "Play"), (2, "Copy"), (4, "Show in folder"), (0, ""), (5, "Close"), (6, "Close all")]
        } else {
            &[(1, "Edit"), (2, "Copy"), (7, "Copy text"), (8, "Pin to screen"), (3, "Save to folder"), (4, "Show in folder"), (0, ""), (5, "Close"), (6, "Close all")]
        };
        for &(cmd, label) in items {
            if cmd == 0 {
                let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
                continue;
            }
            let w = crate::util::wide(label);
            let _ = AppendMenuW(m, MF_STRING, cmd as usize, windows::core::PCWSTR(w.as_ptr()));
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // A non-activating window still needs to be foreground for the menu to close on a click
        // elsewhere; it gives focus back as soon as the menu ends.
        let prev = GetForegroundWindow();
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, p.x, p.y, None, hwnd, None).0 as u32;
        let _ = DestroyMenu(m);
        if !prev.is_invalid() {
            let _ = SetForegroundWindow(prev);
        }
        match cmd {
            1 => emit(Event::Edit(id)),
            2 => emit(Event::Copy(id)),
            3 => emit(Event::Save(id)),
            4 => emit(Event::Reveal(id)),
            5 => close(id),
            6 => close_all(),
            7 => emit(Event::CopyText(id)),
            8 => emit(Event::Pin(id)),
            9 => emit(Event::Play(id)),
            _ => {}
        }
    }
}
