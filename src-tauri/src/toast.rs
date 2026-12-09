//! A small native toast, bottom-centre of the monitor under the pointer: what the colour picker
//! copied, how much text was read, the self-timer's countdown. Vellum's toast (radius 10 on
//! `bg-menu`, a bare glyph, the line, a life hairline) drawn as a layered window that never takes
//! focus and never appears in a capture. One at a time; a new one replaces it.
//!
//! Like the thumbnail it redraws only while it moves, and its render target is dropped with it.

use crate::capture::{self, Rect};
use crate::gfx::{self, hex, rectf, rrect};
use crate::util::{ease_in, ease_out, now_ms};
use std::cell::RefCell;
use windows::core::{w, Interface};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::IDWriteTextLayout;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Glyph {
    Check,
    Alert,
    /// A colour sample, 0xRRGGBB.
    Swatch(u32),
    /// The self-timer's seconds left, as a figure.
    Count(u32),
}

const IN_MS: f64 = 160.0;
const OUT_MS: f64 = 170.0;
const MARGIN: f32 = 24.0;

struct Toast {
    hwnd: HWND,
    text: String,
    glyph: Glyph,
    s: f32,
    mon: Rect,
    born: f64,
    /// When it starts to leave (None: it stays until replaced or hidden).
    until: Option<f64>,
    life_ms: f64,
    /// Clicking it runs this (the countdown's cancel).
    on_click: Option<Box<dyn FnOnce()>>,
    calm: bool,
    w: f32,
    h: f32,
    text_lay: Option<(IDWriteTextLayout, f32)>,
    timer_ms: u32,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    dw: i32,
    dh: i32,
    rt: ID2D1DCRenderTarget,
}

thread_local! {
    static T: RefCell<Option<Toast>> = const { RefCell::new(None) };
    static COUNT: RefCell<Option<Countdown>> = const { RefCell::new(None) };
}

struct Countdown {
    left: u32,
    next: f64,
    done: Option<Box<dyn FnOnce()>>,
}

/// Shows a toast for `ms` milliseconds.
pub fn show(text: impl Into<String>, glyph: Glyph, ms: u32) {
    open(text.into(), glyph, Some(ms as f64), None);
}

/// The self-timer: counts `secs` down on a toast (click it to cancel), then runs `done`.
pub fn countdown(secs: u32, done: Box<dyn FnOnce()>) {
    COUNT.with(|c| *c.borrow_mut() = Some(Countdown { left: secs, next: now_ms() + 1000.0, done: Some(done) }));
    count_toast(secs);
}

pub fn counting() -> bool {
    COUNT.with(|c| c.borrow().is_some())
}

/// Stops a countdown without running it.
pub fn cancel_countdown() {
    if COUNT.with(|c| c.borrow_mut().take()).is_some() {
        hide_now();
    }
}

fn count_toast(left: u32) {
    open(
        // The glyph carries the count; the line says what it is and how to stop it.
        "Capturing soon, click to cancel".to_string(),
        Glyph::Count(left),
        None,
        Some(Box::new(|| {
            COUNT.with(|c| *c.borrow_mut() = None);
            show("Timer cancelled", Glyph::Check, 1200);
        })),
    );
}

fn hide_now() {
    T.with(|t| *t.borrow_mut() = None);
}

fn open(text: String, glyph: Glyph, ms: Option<f64>, mut on_click: Option<Box<dyn FnOnce()>>) {
    let mons = capture::monitors();
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let Some(mon) = capture::monitor_at(&mons, p.x, p.y).cloned() else { return };
    let s = mon.scale;
    let calm = crate::settings::get().calm();
    // Same text and glyph kind: update in place (the countdown ticking), no re-entry.
    let same = T.with(|t| {
        let mut t = t.borrow_mut();
        let Some(k) = t.as_mut() else { return false };
        if k.mon != mon.rect || std::mem::discriminant(&k.glyph) != std::mem::discriminant(&glyph) || k.until.is_some_and(|u| now_ms() > u) {
            return false;
        }
        k.text = text.clone();
        k.glyph = glyph;
        k.on_click = on_click.take();
        k.until = ms.map(|m| now_ms() + m);
        k.life_ms = ms.unwrap_or(0.0);
        k.timer_ms = 0;
        k.resize();
        k.render();
        true
    });
    if same {
        wake();
        return;
    }
    hide_now();
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        static mut REGISTERED: bool = false;
        if !REGISTERED {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: w!("ScreenCutToast"),
                ..Default::default()
            };
            RegisterClassExW(&wc);
            REGISTERED = true;
        }
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            w!("ScreenCutToast"),
            w!("ScreenCut"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(hinst.into()),
            None,
        ) else {
            return;
        };
        // Never in a capture: the countdown must not land in the screenshot it is counting to.
        // (SCREENCUT_SHOW_IN_CAPTURE=1 turns this off, so tests can photograph it.)
        if std::env::var_os("SCREENCUT_SHOW_IN_CAPTURE").is_none() {
            let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        }
        let rt = gfx::with(|g| {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            g.d2d.CreateDCRenderTarget(&props)
        });
        let Ok(rt) = rt else {
            let _ = DestroyWindow(hwnd);
            return;
        };
        let mut k = Toast {
            hwnd,
            text,
            glyph,
            s,
            mon: mon.rect,
            born: now_ms(),
            until: ms.map(|m| now_ms() + m),
            life_ms: ms.unwrap_or(0.0),
            on_click,
            calm,
            w: 0.0,
            h: 0.0,
            text_lay: None,
            timer_ms: 0,
            dc: HDC::default(),
            dib: HBITMAP::default(),
            old: HGDIOBJ::default(),
            dw: 0,
            dh: 0,
            rt,
        };
        k.resize();
        k.render();
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        T.with(|t| *t.borrow_mut() = Some(k));
        wake();
    }
}

fn wake() {
    T.with(|t| {
        if let Some(k) = t.borrow_mut().as_mut() {
            k.sync_timer();
        }
    });
}

impl Toast {
    /// Lays out the text once, caches its size and layout, and sizes the DIB to match.
    fn resize(&mut self) {
        let s = self.s;
        let fmt = gfx::with(|g| g.text(12.5 * s, 550));
        let (lay, lw, lh) = gfx::with(|g| g.layout(&self.text, &fmt));
        let (w, h) = (12.0 * s + 16.0 * s + 9.0 * s + lw + 14.0 * s, 36.0 * s);
        self.w = w;
        self.h = h;
        self.text_lay = Some((lay, lh));
        let m = (MARGIN * s).round();
        let (dw, dh) = ((w + 2.0 * m).ceil() as i32, (h + 2.0 * m).ceil() as i32);
        if (dw, dh) != (self.dw, self.dh) {
            unsafe {
                if !self.dc.is_invalid() {
                    SelectObject(self.dc, self.old);
                    let _ = DeleteObject(self.dib.into());
                    let _ = DeleteDC(self.dc);
                }
                let dc = CreateCompatibleDC(None);
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: dw, biHeight: -dh, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                    ..Default::default()
                };
                let mut bits = std::ptr::null_mut();
                let dib = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
                let old = SelectObject(dc, dib.into());
                (self.dc, self.dib, self.old) = (dc, dib, old);
            }
            self.dw = dw;
            self.dh = dh;
        }
    }

    fn desired_timer_ms(&self) -> u32 {
        let now = now_ms();
        if !self.calm && now - self.born < IN_MS {
            return 16;
        }
        if let Some(u) = self.until {
            if self.calm {
                // Static in Reduced motion: one timer wakeup when the toast expires.
                return (u - now).ceil().clamp(16.0, 60_000.0) as u32;
            }
            if now >= u {
                return 16;
            }
            // Steady life hairline ticks smoothly at 30 fps, transitioning to 60 fps on fade-out.
            return (u - now).ceil().clamp(16.0, 33.0) as u32;
        }
        if counting() {
            return 100;
        }
        0
    }

    fn sync_timer(&mut self) {
        let want = self.desired_timer_ms();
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

    fn alpha(&self) -> (f32, f32) {
        let now = now_ms();
        if self.calm {
            return (if self.until.is_some_and(|u| now > u) { 0.0 } else { 1.0 }, 0.0);
        }
        let a_in = ease_out(((now - self.born) / IN_MS).clamp(0.0, 1.0));
        let a_out = self.until.map(|u| 1.0 - ease_in(((now - u) / OUT_MS).clamp(0.0, 1.0))).unwrap_or(1.0);
        let a = (a_in * a_out) as f32;
        // Rises 6px as it arrives, Vellum's arrival.
        (a, ((1.0 - a_in) * 6.0) as f32)
    }

    fn done(&self) -> bool {
        self.until.is_some_and(|u| now_ms() > u + if self.calm { 0.0 } else { OUT_MS })
    }

    fn render(&mut self) {
        let s = self.s;
        let (a, rise) = self.alpha();
        let m = (MARGIN * s).round();
        let (w, h) = (self.w, self.h);
        unsafe {
            let r = RECT { left: 0, top: 0, right: self.dw, bottom: self.dh };
            if self.rt.BindDC(self.dc, &r).is_err() {
                return;
            }
            let rt: ID2D1RenderTarget = self.rt.cast().unwrap();
            rt.BeginDraw();
            rt.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            let (x, y) = (m, m);
            let rad = 10.0 * s;
            let br = gfx::brush(&rt, hex(0, 0.0));
            gfx::soft_shadow_with(&rt, &br, rectf(x, y, x + w, y + h), rad, 12.0 * s, 5.0 * s, 0.85);
            br.SetColor(&hex(gfx::BG_MENU, 1.0));
            rt.FillRoundedRectangle(&rrect(x, y, x + w, y + h, rad), &br);
            br.SetColor(&hex(0xffffff, 0.11));
            rt.DrawRoundedRectangle(&rrect(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5, rad), &br, 1.0, None);
            br.SetColor(&hex(0xffffff, 0.06));
            rt.DrawLine(gfx::pt(x + rad, y + 1.5), gfx::pt(x + w - rad, y + 1.5), &br, 1.0, None);

            let gx = x + 12.0 * s;
            let gsz = 16.0 * s;
            let gy = y + (h - gsz) / 2.0;
            match self.glyph {
                Glyph::Check | Glyph::Alert => {
                    let (d, c) = if self.glyph == Glyph::Check { ("m4.5 10.5 3.5 3.5 7.5-8", gfx::OK) } else { ("M10 6.5v4.25M10 13.6v.01M10 3.5 17 16H3Z", gfx::DANGER) };
                    let geo = gfx::svg(d, gsz / 20.0, gx, gy, false);
                    br.SetColor(&hex(c, 1.0));
                    rt.DrawGeometry(&geo, &br, 1.8 * gsz / 20.0, &gfx::stroke_style());
                }
                Glyph::Swatch(c) => {
                    br.SetColor(&hex(c, 1.0));
                    rt.FillRoundedRectangle(&rrect(gx, gy, gx + gsz, gy + gsz, 4.0 * s), &br);
                    br.SetColor(&hex(0xffffff, 0.3));
                    rt.DrawRoundedRectangle(&rrect(gx + 0.5, gy + 0.5, gx + gsz - 0.5, gy + gsz - 0.5, 4.0 * s), &br, 1.0, None);
                }
                Glyph::Count(n) => {
                    // The seconds as a sculpted keycap figure, so it reads at a glance.
                    br.SetColor(&hex(0x25252a, 1.0));
                    rt.FillRoundedRectangle(&rrect(gx - 2.0 * s, gy - 2.0 * s, gx + gsz + 2.0 * s, gy + gsz + 2.0 * s, 5.0 * s), &br);
                    br.SetColor(&hex(0xffffff, 0.13));
                    rt.DrawRoundedRectangle(&rrect(gx - 1.5 * s, gy - 1.5 * s, gx + gsz + 1.5 * s, gy + gsz + 1.5 * s, 5.0 * s), &br, 1.0, None);
                    let fmt = gfx::with(|g| g.text(12.0 * s, 650));
                    let (lay, lw, lh) = gfx::with(|g| g.layout(&n.to_string(), &fmt));
                    br.SetColor(&hex(gfx::TEXT, 1.0));
                    rt.DrawTextLayout(gfx::pt(gx + (gsz - lw) / 2.0, gy + (gsz - lh) / 2.0), &lay, &br, D2D1_DRAW_TEXT_OPTIONS_NONE);
                }
            }
            if let Some((lay, lh)) = &self.text_lay {
                br.SetColor(&hex(gfx::TEXT, 1.0));
                rt.DrawTextLayout(gfx::pt(gx + gsz + 9.0 * s, y + (h - *lh) / 2.0), lay, &br, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }

            // Vellum's life hairline: runs out over the toast's stay (hidden in Reduced motion).
            if let (Some(u), false) = (self.until, self.calm) {
                let left = ((u - now_ms()) / self.life_ms.max(1.0)).clamp(0.0, 1.0) as f32;
                br.SetColor(&hex(0xffffff, 0.22));
                rt.FillRectangle(&rectf(x + 10.0 * s, y + h - 1.0, x + 10.0 * s + (w - 20.0 * s) * left, y + h), &br);
            }
            let _ = rt.EndDraw(None, None);

            let px = self.mon.l as f32 + (self.mon.w() as f32 - w) / 2.0 - m;
            let py = self.mon.b as f32 - 72.0 * s - h - m + rise * s;
            let size = SIZE { cx: self.dw, cy: self.dh };
            let pos = POINT { x: px.round() as i32, y: py.round() as i32 };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (a.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.hwnd, None, Some(&pos), Some(&size), Some(self.dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
        }
    }

    fn hit(&self, x: i32, y: i32) -> bool {
        let m = (MARGIN * self.s).round();
        (x as f32) >= m && (y as f32) >= m && (x as f32) <= m + self.w && (y as f32) <= m + self.h
    }
}

impl Drop for Toast {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.is_invalid() {
                SelectObject(self.dc, self.old);
                let _ = DeleteObject(self.dib.into());
                let _ = DeleteDC(self.dc);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// The countdown's second tick, run from the toast's timer.
fn tick_countdown() {
    enum Next {
        Wait,
        Show(u32),
        Fire(Box<dyn FnOnce()>),
    }
    let next = COUNT.with(|c| {
        let mut c = c.borrow_mut();
        let Some(cd) = c.as_mut() else { return Next::Wait };
        if now_ms() < cd.next {
            return Next::Wait;
        }
        if cd.left <= 1 {
            return match c.take().and_then(|mut cd| cd.done.take()) {
                Some(f) => Next::Fire(f),
                None => Next::Wait,
            };
        }
        cd.left -= 1;
        cd.next += 1000.0;
        Next::Show(cd.left)
    });
    match next {
        Next::Wait => {}
        Next::Show(left) => count_toast(left),
        Next::Fire(f) => {
            // Gone before the screen freezes, so it is not in the overlay's frozen frame either.
            hide_now();
            f();
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER => {
            tick_countdown();
            let gone = T.with(|t| {
                let mut t = t.borrow_mut();
                let Some(k) = t.as_mut() else { return false };
                if k.hwnd != hwnd {
                    return false;
                }
                if k.done() {
                    *t = None;
                    return true;
                }
                if !k.calm {
                    k.render();
                }
                k.sync_timer();
                false
            });
            let _ = gone;
            LRESULT(0)
        }
        WM_NCHITTEST => {
            let inside = T.with(|t| {
                let t = t.borrow();
                let Some(k) = t.as_ref() else { return false };
                let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
                let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut p);
                k.on_click.is_some() && k.hit(p.x, p.y)
            });
            LRESULT(if inside { HTCLIENT as isize } else { HTTRANSPARENT as isize })
        }
        WM_LBUTTONUP => {
            let f = T.with(|t| t.borrow_mut().as_mut().and_then(|k| k.on_click.take()));
            if let Some(f) = f {
                f();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
