//! Pinned captures: an image that floats above every window, for reference while you work.
//! Pinned from the overlay it appears exactly where it was taken, so the screen looks frozen in
//! that spot; from a thumbnail or the editor it lands centred on the monitor under the pointer.
//!
//! Drag it anywhere; the wheel resizes it, Ctrl+wheel fades it; Esc or the close mark removes it.
//! Lock makes it click-through, so you can work in the app underneath (the tray unlocks).
//! Each pin is a layered window drawn on the CPU and redrawn only when it changes.

use crate::capture::{self, Image, Rect};
use crate::gfx::{self, hex, rectf, rrect};
use crate::util::now_ms;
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

const MARGIN: f32 = 18.0;
const RADIUS: f32 = 10.0;
const CLOSE: f32 = 22.0;

struct Pin {
    hwnd: HWND,
    /// The capture it shows, when it has one (Copy, Save and Edit use it).
    id: Option<u64>,
    img: Image,
    bmp: Option<ID2D1Bitmap>,
    /// Display size over image size.
    k: f32,
    /// k at 100% on its monitor: one image pixel per screen pixel.
    k1: f32,
    opacity: f32,
    locked: bool,
    hover: bool,
    hot_close: bool,
    /// The zoom or opacity readout, shown briefly after a change.
    readout: Option<(f64, String)>,
    s: f32,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    dw: i32,
    dh: i32,
}

thread_local! {
    static PINS: RefCell<Vec<Pin>> = const { RefCell::new(Vec::new()) };
    static RT: RefCell<Option<ID2D1DCRenderTarget>> = const { RefCell::new(None) };
}

/// The pins' shared render target, dropped with the last pin.
fn rt() -> Option<ID2D1DCRenderTarget> {
    RT.with(|r| {
        let mut r = r.borrow_mut();
        if r.is_none() {
            *r = gfx::with(|g| unsafe {
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    ..Default::default()
                };
                g.d2d.CreateDCRenderTarget(&props).ok()
            });
        }
        r.clone()
    })
}

/// Pins `img`. `at` is where it was on screen (from the overlay), else it is centred on the
/// monitor under the pointer and fitted to 60% of it.
pub fn show(id: Option<u64>, img: Image, at: Option<Rect>) {
    let mons = capture::monitors();
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let (cx, cy) = at.map(|r| r.center()).unwrap_or((p.x, p.y));
    let Some(mon) = capture::monitor_at(&mons, cx, cy).cloned() else { return };
    let s = mon.scale;
    // Captures are in physical pixels, so 1:1 on their own monitor.
    let k1 = 1.0;
    let k = match at {
        Some(_) => k1,
        None => (mon.work.w() as f32 * 0.6 / img.w as f32).min(mon.work.h() as f32 * 0.6 / img.h as f32).min(k1),
    };
    let m = (MARGIN * s).round();
    let (iw, ih) = (img.w as f32 * k, img.h as f32 * k);
    let (x, y) = match at {
        Some(r) => (r.l as f32 - m, r.t as f32 - m),
        None => (mon.work.l as f32 + (mon.work.w() as f32 - iw) / 2.0 - m, mon.work.t as f32 + (mon.work.h() as f32 - ih) / 2.0 - m),
    };
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        static mut REGISTERED: bool = false;
        if !REGISTERED {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_DBLCLKS,
                lpfnWndProc: Some(wndproc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_SIZEALL).unwrap_or_default(),
                lpszClassName: w!("ScreenCutPin"),
                ..Default::default()
            };
            RegisterClassExW(&wc);
            REGISTERED = true;
        }
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            w!("ScreenCutPin"),
            w!("ScreenCut pinned capture"),
            WS_POPUP,
            x.round() as i32,
            y.round() as i32,
            1,
            1,
            None,
            None,
            Some(hinst.into()),
            None,
        ) else {
            return;
        };
        let pin = Pin {
            hwnd,
            id,
            img,
            bmp: None,
            k,
            k1,
            opacity: 1.0,
            locked: false,
            hover: false,
            hot_close: false,
            readout: None,
            s,
            dc: HDC::default(),
            dib: HBITMAP::default(),
            old: HGDIOBJ::default(),
            dw: 0,
            dh: 0,
        };
        PINS.with(|ps| ps.borrow_mut().push(pin));
        with(hwnd, |p| p.render(None));
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    log::info!("pinned a capture ({} on screen)", count());
}

pub fn count() -> usize {
    PINS.with(|p| p.borrow().len())
}

pub fn any_locked() -> bool {
    PINS.with(|p| p.borrow().iter().any(|p| p.locked))
}

/// From the tray: every locked pin takes clicks again.
pub fn unlock_all() {
    let hwnds: Vec<HWND> = PINS.with(|p| p.borrow().iter().filter(|p| p.locked).map(|p| p.hwnd).collect());
    for h in hwnds {
        with(h, |p| p.set_locked(false));
    }
}

pub fn close_all() {
    PINS.with(|p| p.borrow_mut().clear());
    RT.with(|r| *r.borrow_mut() = None);
    crate::app::pins_changed();
}

fn close(hwnd: HWND) {
    let none_left = PINS.with(|p| {
        let mut p = p.borrow_mut();
        p.retain(|x| x.hwnd != hwnd);
        p.is_empty()
    });
    if none_left {
        RT.with(|r| *r.borrow_mut() = None);
    }
    crate::app::pins_changed();
}

fn with<R>(hwnd: HWND, f: impl FnOnce(&mut Pin) -> R) -> Option<R> {
    PINS.with(|p| p.try_borrow_mut().ok()?.iter_mut().find(|p| p.hwnd == hwnd).map(f))
}

impl Pin {
    fn m(&self) -> f32 {
        (MARGIN * self.s).round()
    }

    fn size(&self) -> (f32, f32) {
        ((self.img.w as f32 * self.k).round().max(24.0), (self.img.h as f32 * self.k).round().max(24.0))
    }

    fn close_zone(&self) -> D2D_RECT_F {
        let (w, _) = self.size();
        let (m, s) = (self.m(), self.s);
        let d = CLOSE * s;
        rectf(m + w - 6.0 * s - d, m + 6.0 * s, m + w - 6.0 * s, m + 6.0 * s + d)
    }

    /// Redraws; `anchor` keeps that screen point fixed when the size changes (the wheel).
    fn render(&mut self, anchor: Option<(i32, i32)>) {
        let Some(rt) = rt() else { return };
        let (w, h) = self.size();
        let m = self.m();
        let s = self.s;
        let (dw, dh) = ((w + 2.0 * m) as i32, (h + 2.0 * m) as i32);
        let mut wr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut wr);
        }
        let (mut px, mut py) = (wr.left, wr.top);
        if (dw, dh) != (self.dw, self.dh) {
            if let Some((ax, ay)) = anchor {
                if self.dw > 0 {
                    // The point under the pointer stays under it.
                    let fx = (ax - px) as f32 / self.dw as f32;
                    let fy = (ay - py) as f32 / self.dh as f32;
                    px = ax - (fx * dw as f32).round() as i32;
                    py = ay - (fy * dh as f32).round() as i32;
                }
            }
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
        unsafe {
            let r = RECT { left: 0, top: 0, right: dw, bottom: dh };
            if rt.BindDC(self.dc, &r).is_err() {
                return;
            }
            let rt0: ID2D1RenderTarget = rt.cast().unwrap();
            if self.bmp.is_none() {
                let bp = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
                self.bmp = rt0.CreateBitmap(D2D_SIZE_U { width: self.img.w, height: self.img.h }, Some(self.img.px.as_ptr() as _), self.img.w * 4, &bp).ok();
            }
            rt0.BeginDraw();
            rt0.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            let (l, t, rr, b) = (m, m, m + w, m + h);
            let rad = RADIUS * s;
            gfx::soft_shadow(&rt0, rectf(l, t, rr, b), rad, 14.0 * s, 6.0 * s, 0.75);
            let clip = gfx::with(|g| g.d2d.CreateRoundedRectangleGeometry(&rrect(l, t, rr, b, rad)).ok());
            let layer = rt0.CreateLayer(None).ok();
            if let (Some(clip), Some(layer), Some(bmp)) = (clip, layer, &self.bmp) {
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
                let mode = if (self.k - self.k1).abs() < 0.001 { D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
                rt0.DrawBitmap(bmp, Some(&rectf(l, t, rr, b)), 1.0, mode, None);
                rt0.PopLayer();
            }
            // A hairline rim; brighter under the pointer, as the thumbnail does. Locked pins take
            // the main colour's rim: they are live, letting clicks through.
            let (rim_c, rim_a) = if self.locked { (gfx::LIVE_2, 0.7) } else if self.hover { (gfx::TEXT, 0.33) } else { (gfx::TEXT, 0.13) };
            let rim = gfx::brush(&rt0, hex(rim_c, rim_a));
            rt0.DrawRoundedRectangle(&rrect(l + 0.5, t + 0.5, rr - 0.5, b - 0.5, rad - 0.5), &rim, 1.0, None);
            // A dark keyline just outside the light rim, so a pin keeps its edge over a white page
            // (the selection handles are keylined for the same reason).
            let key = gfx::brush(&rt0, hex(0x09090b, 0.6));
            rt0.DrawRoundedRectangle(&rrect(l - 0.5, t - 0.5, rr + 0.5, b + 0.5, rad + 0.5), &key, 1.0, None);
            if self.hover && !self.locked {
                let z = self.close_zone();
                let r5 = 5.0 * s;
                let bg = gfx::brush(&rt0, hex(if self.hot_close { gfx::BG_PRESSED } else { gfx::BG_MENU }, 1.0));
                rt0.FillRoundedRectangle(&rrect(z.left, z.top, z.right, z.bottom, r5), &bg);
                let zr = gfx::brush(&rt0, hex(0xffffff, if self.hot_close { 0.24 } else { 0.14 }));
                rt0.DrawRoundedRectangle(&rrect(z.left + 0.5, z.top + 0.5, z.right - 0.5, z.bottom - 0.5, r5), &zr, 1.0, None);
                let isz = 12.0 * s;
                let k = isz / 20.0;
                let geo = gfx::svg("M5.5 5.5 14.5 14.5M14.5 5.5 5.5 14.5", k, (z.left + z.right - isz) / 2.0, (z.top + z.bottom - isz) / 2.0, false);
                let fg = gfx::brush(&rt0, hex(gfx::TEXT, 1.0));
                rt0.DrawGeometry(&geo, &fg, 1.5 * k.max(0.8), &gfx::stroke_style());
            }
            if let Some((t0, text)) = &self.readout {
                if now_ms() - t0 < 900.0 {
                    let fmt = gfx::with(|g| g.text(12.0 * s, 600));
                    let (lay, lw, lh) = gfx::with(|g| g.layout(text, &fmt));
                    let (bw, bh) = (lw + 16.0 * s, lh + 8.0 * s);
                    let (bx, by) = (l + 8.0 * s, b - 8.0 * s - bh);
                    let bg = gfx::brush(&rt0, hex(gfx::BG_MENU, 1.0));
                    rt0.FillRoundedRectangle(&rrect(bx, by, bx + bw, by + bh, 7.0 * s), &bg);
                    let rim = gfx::brush(&rt0, hex(0xffffff, 0.22));
                    rt0.DrawRoundedRectangle(&rrect(bx + 0.5, by + 0.5, bx + bw - 0.5, by + bh - 0.5, 7.0 * s), &rim, 1.0, None);
                    let tx = gfx::brush(&rt0, hex(gfx::TEXT, 1.0));
                    rt0.DrawTextLayout(gfx::pt(bx + 8.0 * s, by + 4.0 * s), &lay, &tx, D2D1_DRAW_TEXT_OPTIONS_NONE);
                }
            }
            let _ = rt0.EndDraw(None, None);
            let size = SIZE { cx: dw, cy: dh };
            let pos = POINT { x: px, y: py };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (self.opacity.clamp(0.1, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.hwnd, None, Some(&pos), Some(&size), Some(self.dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
        }
    }

    fn zoom(&mut self, factor: f32, anchor: Option<(i32, i32)>) {
        let min = (48.0 / self.img.w.min(self.img.h) as f32).min(1.0);
        self.k = (self.k * factor).clamp(min, 4.0);
        // Snap to 100% when passing it, so the original pixels are easy to get back to.
        if (self.k - self.k1).abs() < 0.04 {
            self.k = self.k1;
        }
        self.readout = Some((now_ms(), format!("{}%", (self.k / self.k1 * 100.0).round())));
        self.render(anchor);
        self.fade_readout_later();
    }

    fn fade(&mut self, d: f32) {
        self.opacity = (self.opacity + d).clamp(0.2, 1.0);
        self.readout = Some((now_ms(), format!("Opacity {}%", (self.opacity * 100.0).round())));
        self.render(None);
        self.fade_readout_later();
    }

    fn fade_readout_later(&self) {
        unsafe {
            let _ = SetTimer(Some(self.hwnd), 1, 950, None);
        }
    }

    fn set_locked(&mut self, on: bool) {
        self.locked = on;
        unsafe {
            let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
            let ex = if on { ex | WS_EX_TRANSPARENT.0 } else { ex & !WS_EX_TRANSPARENT.0 };
            SetWindowLongW(self.hwnd, GWL_EXSTYLE, ex as i32);
        }
        self.hover = false;
        self.render(None);
        crate::app::pins_changed();
    }

    fn nudge(&self, dx: i32, dy: i32) {
        unsafe {
            let mut r = RECT::default();
            let _ = GetWindowRect(self.hwnd, &mut r);
            let _ = SetWindowPos(self.hwnd, None, r.left + dx, r.top + dy, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    fn in_close(&self, x: i32, y: i32) -> bool {
        let z = self.close_zone();
        let (x, y) = (x as f32, y as f32);
        self.hover && x >= z.left && x <= z.right && y >= z.top && y <= z.bottom
    }

    fn in_image(&self, x: i32, y: i32) -> bool {
        let (w, h) = self.size();
        let m = self.m();
        let (x, y) = (x as f32, y as f32);
        x >= m && y >= m && x <= m + w && y <= m + h
    }
}

impl Drop for Pin {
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

enum Cmd {
    Copy,
    Save,
    Edit,
    Lock,
    Reset,
    Opacity(f32),
    Close,
    CloseAll,
}

fn menu(hwnd: HWND) {
    let (has_id, opacity) = with(hwnd, |p| (p.id.is_some(), p.opacity)).unwrap_or((false, 1.0));
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let Ok(op) = CreatePopupMenu() else { return };
        let add = |menu: HMENU, id: usize, label: &str, flags: MENU_ITEM_FLAGS| {
            let w = crate::util::wide(label);
            let _ = AppendMenuW(menu, MF_STRING | flags, id, windows::core::PCWSTR(w.as_ptr()));
        };
        for (i, v) in [100, 75, 50, 25].iter().enumerate() {
            let on = ((opacity * 100.0).round() as i32) == *v;
            add(op, 20 + i, &format!("{v}%"), if on { MF_CHECKED } else { MF_UNCHECKED });
        }
        add(m, 1, "Copy\tCtrl+C", MENU_ITEM_FLAGS(0));
        if has_id {
            add(m, 2, "Save to folder\tCtrl+S", MENU_ITEM_FLAGS(0));
            add(m, 3, "Edit", MENU_ITEM_FLAGS(0));
        }
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        let w = crate::util::wide("Opacity");
        let _ = AppendMenuW(m, MF_POPUP, op.0 as usize, windows::core::PCWSTR(w.as_ptr()));
        add(m, 4, "Actual size\t0", MENU_ITEM_FLAGS(0));
        add(m, 5, "Lock (clicks pass through)", MENU_ITEM_FLAGS(0));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        add(m, 6, "Close\tEsc", MENU_ITEM_FLAGS(0));
        if count() > 1 {
            add(m, 7, "Close all pinned", MENU_ITEM_FLAGS(0));
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, p.x, p.y, None, hwnd, None).0 as usize;
        let _ = DestroyMenu(m);
        let c = match cmd {
            1 => Cmd::Copy,
            2 => Cmd::Save,
            3 => Cmd::Edit,
            4 => Cmd::Reset,
            5 => Cmd::Lock,
            6 => Cmd::Close,
            7 => Cmd::CloseAll,
            20..=23 => Cmd::Opacity([1.0, 0.75, 0.5, 0.25][cmd - 20]),
            _ => return,
        };
        run(hwnd, c);
    }
}

fn run(hwnd: HWND, c: Cmd) {
    match c {
        Cmd::Copy => {
            let img = with(hwnd, |p| p.img.clone());
            if let Some(img) = img {
                if crate::clip::set(hwnd, &img, None) {
                    crate::toast::show("Copied", crate::toast::Glyph::Check, 1400);
                }
            }
        }
        Cmd::Save => {
            if let Some(Some(id)) = with(hwnd, |p| p.id) {
                let folder = std::path::PathBuf::from(crate::settings::get().folder);
                if crate::store::save_copy(id, &folder).is_some() {
                    crate::toast::show("Saved", crate::toast::Glyph::Check, 1400);
                }
            }
        }
        Cmd::Edit => {
            if let Some(Some(id)) = with(hwnd, |p| p.id) {
                crate::app::open_editor(id);
            }
        }
        Cmd::Lock => {
            with(hwnd, |p| p.set_locked(true));
            crate::toast::show("Locked: clicks pass through. Unlock from the tray.", crate::toast::Glyph::Check, 2600);
        }
        Cmd::Reset => {
            with(hwnd, |p| {
                let k = p.k1 / p.k;
                p.zoom(k, None)
            });
        }
        Cmd::Opacity(o) => {
            with(hwnd, |p| {
                p.opacity = o;
                p.fade(0.0)
            });
        }
        Cmd::Close => close(hwnd),
        Cmd::CloseAll => close_all(),
    }
}

fn client_pt(lp: LPARAM) -> (i32, i32) {
    ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => {
            // The image is a caption: Windows moves the window, smoothly and without code here.
            // The close mark and the shadow around the card are not.
            let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
            let _ = ScreenToClient(hwnd, &mut p);
            let r = with(hwnd, |k| if k.in_close(p.x, p.y) { HTCLIENT as isize } else if k.in_image(p.x, p.y) { HTCAPTION as isize } else { HTTRANSPARENT as isize });
            LRESULT(r.unwrap_or(HTTRANSPARENT as isize))
        }
        WM_SETCURSOR => {
            let ht = (lp.0 & 0xffff) as u32;
            SetCursor(LoadCursorW(None, if ht == HTCAPTION { IDC_SIZEALL } else { IDC_HAND }).ok());
            LRESULT(1)
        }
        WM_NCMOUSEMOVE | WM_MOUSEMOVE => {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = ScreenToClient(hwnd, &mut p);
            with(hwnd, |k| {
                let hot = k.in_close(p.x, p.y);
                if !k.hover || hot != k.hot_close {
                    k.hover = true;
                    k.hot_close = hot;
                    k.render(None);
                }
            });
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: if msg == WM_NCMOUSEMOVE { TME_LEAVE | TME_NONCLIENT } else { TME_LEAVE },
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            LRESULT(0)
        }
        WM_NCMOUSELEAVE | windows::Win32::UI::Controls::WM_MOUSELEAVE => {
            // Moving between the caption and the close mark crosses client and non-client areas:
            // only a pointer really outside the window ends the hover.
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let mut r = RECT::default();
            let _ = GetWindowRect(hwnd, &mut r);
            let _ = ScreenToClient(hwnd, &mut p);
            let still = with(hwnd, |k| k.in_image(p.x, p.y)).unwrap_or(false);
            if !still {
                with(hwnd, |k| {
                    k.hover = false;
                    k.hot_close = false;
                    k.render(None);
                });
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (x, y) = client_pt(lp);
            if with(hwnd, |k| k.in_close(x, y)) == Some(true) {
                close(hwnd);
            }
            LRESULT(0)
        }
        WM_NCLBUTTONDBLCLK => {
            // Double-click: back to 100%, or fit when already there.
            with(hwnd, |k| {
                let target = if (k.k - k.k1).abs() < 0.001 { 0.5 * k.k1 } else { k.k1 };
                let f = target / k.k;
                k.zoom(f, None)
            });
            LRESULT(0)
        }
        WM_NCRBUTTONUP | WM_RBUTTONUP => {
            menu(hwnd);
            LRESULT(0)
        }
        WM_NCRBUTTONDOWN => LRESULT(0),
        WM_MOUSEWHEEL => {
            let delta = ((wp.0 >> 16) & 0xffff) as i16 as f32 / 120.0;
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
            let (x, y) = client_pt(lp);
            with(hwnd, |k| {
                if ctrl {
                    k.fade(0.1 * delta);
                } else {
                    k.zoom(1.1f32.powf(delta), Some((x, y)));
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wp.0 as u32;
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
            let step = if GetKeyState(VK_SHIFT.0 as i32) < 0 { 10 } else { 1 };
            match vk {
                v if v == VK_ESCAPE.0 as u32 => close(hwnd),
                v if ctrl && v == 'C' as u32 => run(hwnd, Cmd::Copy),
                v if ctrl && v == 'S' as u32 => run(hwnd, Cmd::Save),
                v if v == VK_OEM_PLUS.0 as u32 || v == VK_ADD.0 as u32 => {
                    with(hwnd, |k| k.zoom(1.1, None));
                }
                v if v == VK_OEM_MINUS.0 as u32 || v == VK_SUBTRACT.0 as u32 => {
                    with(hwnd, |k| k.zoom(1.0 / 1.1, None));
                }
                v if v == '0' as u32 || v == VK_NUMPAD0.0 as u32 => run(hwnd, Cmd::Reset),
                v if v == VK_LEFT.0 as u32 => {
                    with(hwnd, |k| k.nudge(-step, 0));
                }
                v if v == VK_RIGHT.0 as u32 => {
                    with(hwnd, |k| k.nudge(step, 0));
                }
                v if v == VK_UP.0 as u32 => {
                    with(hwnd, |k| k.nudge(0, -step));
                }
                v if v == VK_DOWN.0 as u32 => {
                    with(hwnd, |k| k.nudge(0, step));
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER => {
            let _ = KillTimer(Some(hwnd), 1);
            with(hwnd, |k| {
                k.readout = None;
                k.render(None);
            });
            LRESULT(0)
        }
        WM_SYSCOMMAND if (wp.0 & 0xfff0) as u32 == SC_KEYMENU => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
