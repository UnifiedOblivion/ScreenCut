//! Grabbing pixels: the whole virtual desktop in one BitBlt, the monitors and their DPI, and the
//! top-level windows the overlay can snap to. Everything is in physical pixels: the process is
//! per-monitor-v2 DPI aware, so a 150% display is captured at its real resolution and lines up
//! with window rectangles without any scaling.

use crate::util::wide;
use std::ffi::c_void;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;

/// A BGRA image. Alpha is meaningful (255 unless window corners were cut).
#[derive(Clone)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Image {
    pub fn opaque(&self) -> bool {
        self.px.chunks_exact(4).all(|p| p[3] == 255)
    }
}

/// The frozen desktop the overlay shows, top-down BGRA. Alpha is undefined (BitBlt leaves it
/// alone) and is ignored until a crop.
pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    store: Store,
}

enum Store {
    /// Read back from Windows.Graphics.Capture.
    Owned(Vec<u8>),
    /// The BitBlt fallback writes straight into a DIB section, with no copy.
    Dib { bits: *mut u8, dc: HDC, bmp: HBITMAP, old: HGDIOBJ },
}

impl Frame {
    pub fn from_pixels(x: i32, y: i32, w: i32, h: i32, px: Vec<u8>) -> Frame {
        Frame { x, y, w, h, store: Store::Owned(px) }
    }
    pub fn bytes(&self) -> &[u8] {
        match &self.store {
            Store::Owned(v) => v,
            Store::Dib { bits, .. } => unsafe { std::slice::from_raw_parts(*bits, (self.w * self.h * 4) as usize) },
        }
    }
    pub fn rect(&self) -> Rect {
        Rect { l: self.x, t: self.y, r: self.x + self.w, b: self.y + self.h }
    }
    pub fn pixel(&self, sx: i32, sy: i32) -> Option<[u8; 3]> {
        let (x, y) = (sx - self.x, sy - self.y);
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let i = ((y * self.w + x) * 4) as usize;
        let b = self.bytes();
        Some([b[i + 2], b[i + 1], b[i]])
    }

    /// Copies a screen-space rectangle out of the frame. `corner` > 0 cuts rounded corners to
    /// transparent, the way Windows 11 draws an unmaximised window.
    pub fn crop(&self, r: Rect, corner: f32) -> Option<Image> {
        let r = r.intersect(&self.rect())?;
        let (w, h) = (r.w() as u32, r.h() as u32);
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        let src = self.bytes();
        let stride = (self.w * 4) as usize;
        let row_bytes = (w * 4) as usize;
        let sx_off = ((r.l - self.x) as usize) * 4;
        for row in 0..h as usize {
            let sy = (r.t - self.y) as usize + row;
            let s = sy * stride + sx_off;
            let d0 = px.len();
            px.extend_from_slice(&src[s..s + row_bytes]);
            for p in px[d0..].chunks_exact_mut(4) {
                p[3] = 255;
            }
        }
        let mut img = Image { w, h, px };
        if corner > 0.5 {
            round_corners(&mut img, corner);
        }
        Some(img)
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        if let Store::Dib { dc, bmp, old, .. } = self.store {
            unsafe {
                SelectObject(dc, old);
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(dc);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub fn w(&self) -> i32 {
        self.r - self.l
    }
    pub fn h(&self) -> i32 {
        self.b - self.t
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let r = Rect { l: self.l.max(o.l), t: self.t.max(o.t), r: self.r.min(o.r), b: self.b.min(o.b) };
        (r.w() > 0 && r.h() > 0).then_some(r)
    }
    pub fn from_points(x0: i32, y0: i32, x1: i32, y1: i32) -> Rect {
        Rect { l: x0.min(x1), t: y0.min(y1), r: x0.max(x1), b: y0.max(y1) }
    }
    pub fn center(&self) -> (i32, i32) {
        ((self.l + self.r) / 2, (self.t + self.b) / 2)
    }
    fn from_win(r: RECT) -> Rect {
        Rect { l: r.left, t: r.top, r: r.right, b: r.bottom }
    }
}

/// The virtual desktop's bounds in physical pixels.
pub fn virtual_rect() -> Rect {
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        Rect { l: x, t: y, r: x + GetSystemMetrics(SM_CXVIRTUALSCREEN), b: y + GetSystemMetrics(SM_CYVIRTUALSCREEN) }
    }
}

/// Grabs every monitor at once with Windows.Graphics.Capture, which sees the desktop before the
/// display's colour transform (BitBlt and Desktop Duplication return the pixels after Night light
/// and colour profiles have tinted them). Falls back to one BitBlt if the GPU path fails.
pub fn grab_frame(mons: &[Monitor]) -> Option<Frame> {
    // The frame spans only the monitors asked for.
    let virt = mons.iter().skip(1).fold(mons.first()?.rect, |a, m| Rect { l: a.l.min(m.rect.l), t: a.t.min(m.rect.t), r: a.r.max(m.rect.r), b: a.b.max(m.rect.b) });
    match crate::gpu::get().and_then(|g| crate::gpu::grab(&g, mons, virt)) {
        Ok(grab) => Some(grab.frame),
        Err(e) => {
            log::warn!("grab: Windows.Graphics.Capture failed ({e}), using BitBlt");
            grab()
        }
    }
}

/// Grabs every monitor at once with one BitBlt from the screen DC (the fallback path).
pub fn grab() -> Option<Frame> {
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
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
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = match CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(b) => b,
            Err(e) => {
                log::error!("grab: DIB {w}x{h}: {e}");
                ReleaseDC(None, screen);
                let _ = DeleteDC(dc);
                return None;
            }
        };
        let old = SelectObject(dc, bmp.into());
        let ok = BitBlt(dc, 0, 0, w, h, Some(screen), x, y, SRCCOPY);
        ReleaseDC(None, screen);
        let f = Frame { x, y, w, h, store: Store::Dib { bits: bits as *mut u8, dc, bmp, old } };
        if let Err(e) = ok {
            log::error!("grab: BitBlt: {e}");
            return None;
        }
        Some(f)
    }
}

#[derive(Clone, Debug)]
pub struct Monitor {
    pub rect: Rect,
    pub work: Rect,
    /// 1.0 at 100% scaling, 1.5 at 150%.
    pub scale: f32,
    /// The HMONITOR, as an integer so the list can cross threads.
    pub hmon: isize,
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let out = &mut *(data.0 as *mut Vec<Monitor>);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(m, &mut mi).as_bool() {
            let (mut dx, mut dy) = (96u32, 96u32);
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            out.push(Monitor { rect: Rect::from_win(mi.rcMonitor), work: Rect::from_win(mi.rcWork), scale: dx as f32 / 96.0, hmon: m.0 as isize });
        }
        true.into()
    }
    let mut v: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

pub fn monitor_at(mons: &[Monitor], x: i32, y: i32) -> Option<&Monitor> {
    mons.iter().find(|m| m.rect.contains(x, y)).or_else(|| {
        // Off every monitor (a gap in an L-shaped layout): the nearest one.
        mons.iter().min_by_key(|m| {
            let (cx, cy) = m.rect.center();
            ((cx - x) as i64).pow(2) + ((cy - y) as i64).pow(2)
        })
    })
}

#[derive(Clone, Debug)]
pub struct Win {
    pub rect: Rect,
    pub title: String,
    /// Rounded-corner radius in physical pixels (0 for maximised windows and the desktop).
    pub corner: f32,
}

/// Visible top-level windows front to back, with their visible bounds (DWM's extended frame
/// bounds, without the invisible resize border Windows 11 adds around every window).
pub fn windows(mons: &[Monitor]) -> Vec<Win> {
    struct Ctx<'a> {
        out: Vec<Win>,
        mons: &'a [Monitor],
    }
    unsafe extern "system" fn each(h: HWND, data: LPARAM) -> BOOL {
        let ctx = &mut *(data.0 as *mut Ctx);
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return true.into();
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(h, &mut class);
        let class = String::from_utf16_lossy(&class[..n.max(0) as usize]);
        // The desktop is handled as "the monitor under the pointer"; ScreenCut's own overlay and
        // thumbnails are never targets (its editor and Settings windows are).
        if class == "Progman" || class == "WorkerW" || class.starts_with("ScreenCut") {
            return true.into();
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut c_void, 4);
        if cloaked != 0 {
            return true.into();
        }
        let ex = WINDOW_EX_STYLE(GetWindowLongW(h, GWL_EXSTYLE) as u32);
        // Fully transparent input-only overlays (some games and screen tools) are not targets.
        if ex.contains(WS_EX_TRANSPARENT) && ex.contains(WS_EX_LAYERED) {
            return true.into();
        }
        let mut r = RECT::default();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut c_void, std::mem::size_of::<RECT>() as u32).is_err() {
            let _ = GetWindowRect(h, &mut r);
        }
        let rect = Rect::from_win(r);
        if rect.w() < 8 || rect.h() < 8 {
            return true.into();
        }
        let mut t = [0u16; 256];
        let n = GetWindowTextW(h, &mut t);
        let title = String::from_utf16_lossy(&t[..n.max(0) as usize]);
        let zoomed = IsZoomed(h).as_bool();
        let fills_monitor = ctx.mons.iter().any(|m| m.rect == rect);
        let style = WINDOW_STYLE(GetWindowLongW(h, GWL_STYLE) as u32);
        let framed = style.contains(WS_THICKFRAME) || style.contains(WS_CAPTION);
        let scale = monitor_at(ctx.mons, rect.center().0, rect.center().1).map(|m| m.scale).unwrap_or(1.0);
        let corner = if zoomed || fills_monitor || !framed || class == "Shell_TrayWnd" { 0.0 } else { 8.0 * scale };
        ctx.out.push(Win { rect, title, corner });
        true.into()
    }
    let mut ctx = Ctx { out: Vec::new(), mons };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.out
}

/// Cuts the four corners to an anti-aliased quarter circle of radius `r` (physical px).
pub fn round_corners(img: &mut Image, r: f32) {
    let (w, h) = (img.w as i32, img.h as i32);
    let ri = r.ceil() as i32;
    if w < ri * 2 || h < ri * 2 {
        return;
    }
    for cy in 0..ri {
        for cx in 0..ri {
            // Distance from the pixel centre to the corner circle's centre.
            let dx = r - (cx as f32 + 0.5);
            let dy = r - (cy as f32 + 0.5);
            let d = (dx * dx + dy * dy).sqrt();
            let cover = (r - d + 0.5).clamp(0.0, 1.0);
            if cover >= 1.0 {
                continue;
            }
            for (x, y) in [(cx, cy), (w - 1 - cx, cy), (cx, h - 1 - cy), (w - 1 - cx, h - 1 - cy)] {
                let i = ((y * w + x) * 4) as usize;
                let a = (cover * 255.0).round() as u8;
                // Premultiply into the transparent edge so no dark fringe shows when composited.
                for c in 0..3 {
                    img.px[i + c] = ((img.px[i + c] as u32 * a as u32) / 255) as u8;
                }
                img.px[i + 3] = a;
            }
        }
    }
}

/// PNG bytes, RGB when the image is opaque (a quarter smaller before compression).
pub fn encode_png(img: &Image) -> Vec<u8> {
    let opaque = img.opaque();
    let mut out = Vec::with_capacity((img.w * img.h) as usize);
    {
        let mut enc = png::Encoder::new(&mut out, img.w, img.h);
        enc.set_color(if opaque { png::ColorType::Rgb } else { png::ColorType::Rgba });
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut wr = match enc.write_header() {
            Ok(w) => w,
            Err(e) => {
                log::error!("png header: {e}");
                return Vec::new();
            }
        };
        let pixels = (img.w * img.h) as usize;
        let data: Vec<u8> = if opaque {
            let mut buf = Vec::with_capacity(pixels * 3);
            for p in img.px.chunks_exact(4) {
                buf.push(p[2]);
                buf.push(p[1]);
                buf.push(p[0]);
            }
            buf
        } else {
            let mut buf = Vec::with_capacity(pixels * 4);
            for p in img.px.chunks_exact(4) {
                let a = p[3] as u32;
                if a == 255 || a == 0 {
                    buf.push(p[2]);
                    buf.push(p[1]);
                    buf.push(p[0]);
                    buf.push(p[3]);
                } else {
                    let half = a / 2;
                    buf.push(((p[2] as u32 * 255 + half) / a).min(255) as u8);
                    buf.push(((p[1] as u32 * 255 + half) / a).min(255) as u8);
                    buf.push(((p[0] as u32 * 255 + half) / a).min(255) as u8);
                    buf.push(p[3]);
                }
            }
            buf
        };
        if let Err(e) = wr.write_image_data(&data) {
            log::error!("png data: {e}");
        }
    }
    out
}

/// JPEG bytes at `quality` (50–100). Transparent window corners are composited over white, as
/// JPEG has no alpha.
pub fn encode_jpg(img: &Image, quality: u8) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((img.w * img.h * 3) as usize);
    if img.opaque() {
        for p in img.px.chunks_exact(4) {
            rgb.push(p[2]);
            rgb.push(p[1]);
            rgb.push(p[0]);
        }
    } else {
        for p in img.px.chunks_exact(4) {
            let a = p[3] as u32;
            if a == 255 {
                rgb.push(p[2]);
                rgb.push(p[1]);
                rgb.push(p[0]);
            } else {
                let inv = 255 - a;
                rgb.push((p[2] as u32 + inv).min(255) as u8);
                rgb.push((p[1] as u32 + inv).min(255) as u8);
                rgb.push((p[0] as u32 + inv).min(255) as u8);
            }
        }
    }
    let mut out = Vec::new();
    let enc = jpeg_encoder::Encoder::new(&mut out, quality.clamp(50, 100));
    if let Err(e) = enc.encode(&rgb, img.w.min(65535) as u16, img.h.min(65535) as u16, jpeg_encoder::ColorType::Rgb) {
        log::error!("jpeg: {e}");
    }
    out
}

/// Decodes PNG bytes (the editor's export) into premultiplied BGRA.
pub fn decode_png(bytes: &[u8]) -> Option<Image> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    match info.color_type {
        png::ColorType::Rgba => {
            for p in buf[..info.buffer_size()].chunks_exact(4) {
                let a = p[3] as u32;
                if a == 255 {
                    px.push(p[2]);
                    px.push(p[1]);
                    px.push(p[0]);
                    px.push(255);
                } else if a == 0 {
                    px.extend_from_slice(&[0, 0, 0, 0]);
                } else {
                    px.push((p[2] as u32 * a / 255) as u8);
                    px.push((p[1] as u32 * a / 255) as u8);
                    px.push((p[0] as u32 * a / 255) as u8);
                    px.push(p[3]);
                }
            }
        }
        png::ColorType::Rgb => {
            for p in buf[..info.buffer_size()].chunks_exact(3) {
                px.push(p[2]);
                px.push(p[1]);
                px.push(p[0]);
                px.push(255);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for p in buf[..info.buffer_size()].chunks_exact(2) {
                let g = (p[0] as u32 * p[1] as u32 / 255) as u8;
                px.push(g);
                px.push(g);
                px.push(g);
                px.push(p[1]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in &buf[..info.buffer_size()] {
                px.push(g);
                px.push(g);
                px.push(g);
                px.push(255);
            }
        }
        _ => return None,
    }
    Some(Image { w, h, px })
}

/// Area-average downscale to fit inside (max_w, max_h), for thumbnails. Premultiplied in and out.
pub fn downscale(img: &Image, max_w: u32, max_h: u32) -> Image {
    downscale_slice(&img.px, img.w, img.h, max_w, max_h)
}

/// Area-average downscale of a BGRA pixel slice to fit inside (max_w, max_h). Premultiplied in
/// and out. Uses a streaming two-pass separable box filter (keeping only two output rows in L1
/// cache and touching each source row once) for exact area-averaging at a fraction of the cost.
pub fn downscale_slice(src: &[u8], sw: u32, sh: u32, max_w: u32, max_h: u32) -> Image {
    let s = (max_w as f64 / sw as f64).min(max_h as f64 / sh as f64).min(1.0);
    let (dw, dh) = (((sw as f64 * s).round() as u32).max(1), ((sh as f64 * s).round() as u32).max(1));
    if dw == sw && dh == sh {
        return Image { w: sw, h: sh, px: src.to_vec() };
    }
    let (sw_u, sh_u, dw_u, dh_u) = (sw as usize, sh as usize, dw as usize, dh as usize);
    let (fx, fy) = (sw as f64 / dw as f64, sh as f64 / dh as f64);

    // Precompute horizontal spans once: each output column sums interior pixels in integer math
    // and weights only the fractional first and last source pixels.
    struct HSpan {
        start: usize,
        end: usize,
        w_first: f32,
        w_last: f32,
        inv_sum: f32,
    }
    let mut spans = Vec::with_capacity(dw_u);
    for dx in 0..dw_u {
        let x0 = dx as f64 * fx;
        let x1 = (x0 + fx).min(sw as f64);
        let start = (x0.floor() as usize).min(sw_u - 1);
        let end = (x1.ceil() as usize).clamp(start + 1, sw_u);
        if end == start + 1 {
            spans.push(HSpan { start, end, w_first: 1.0, w_last: 0.0, inv_sum: 1.0 });
        } else {
            let w_first = ((start + 1) as f64 - x0).max(0.0);
            let w_last = (x1 - (end - 1) as f64).max(0.0);
            let mid = (end - start - 2) as f64;
            let wsum = (w_first + mid + w_last).max(1e-9);
            spans.push(HSpan { start, end, w_first: w_first as f32, w_last: w_last as f32, inv_sum: (1.0 / wsum) as f32 });
        }
    }

    let row_stride = sw_u * 4;
    let mut hrow = vec![[0f32; 4]; dw_u];
    let mut vrow = vec![[0f32; 4]; dw_u];
    let mut cached_sy = usize::MAX;
    let mut px = vec![0u8; dw_u * dh_u * 4];

    for dy in 0..dh_u {
        let y0 = dy as f64 * fy;
        let y1 = (y0 + fy).min(sh as f64);
        let sy0 = (y0.floor() as usize).min(sh_u - 1);
        let sy1 = (y1.ceil() as usize).clamp(sy0 + 1, sh_u);
        for v in &mut vrow {
            *v = [0.0; 4];
        }
        let mut wy_sum = 0.0f32;
        for sy in sy0..sy1 {
            let wy = (((sy + 1) as f64).min(y1) - (sy as f64).max(y0)) as f32;
            if wy <= 0.0 {
                continue;
            }
            wy_sum += wy;
            if sy != cached_sy {
                let srow = &src[sy * row_stride..(sy + 1) * row_stride];
                for (dst, sp) in hrow.iter_mut().zip(&spans) {
                    let i0 = sp.start * 4;
                    if sp.end == sp.start + 1 {
                        *dst = [srow[i0] as f32, srow[i0 + 1] as f32, srow[i0 + 2] as f32, srow[i0 + 3] as f32];
                    } else {
                        let mut mid = [0u32; 4];
                        let m_start = (sp.start + 1) * 4;
                        let m_end = (sp.end - 1) * 4;
                        for p in srow[m_start..m_end].chunks_exact(4) {
                            mid[0] += p[0] as u32;
                            mid[1] += p[1] as u32;
                            mid[2] += p[2] as u32;
                            mid[3] += p[3] as u32;
                        }
                        let i1 = (sp.end - 1) * 4;
                        let wf = sp.w_first;
                        let wl = sp.w_last;
                        let inv = sp.inv_sum;
                        dst[0] = (mid[0] as f32 + srow[i0] as f32 * wf + srow[i1] as f32 * wl) * inv;
                        dst[1] = (mid[1] as f32 + srow[i0 + 1] as f32 * wf + srow[i1 + 1] as f32 * wl) * inv;
                        dst[2] = (mid[2] as f32 + srow[i0 + 2] as f32 * wf + srow[i1 + 2] as f32 * wl) * inv;
                        dst[3] = (mid[3] as f32 + srow[i0 + 3] as f32 * wf + srow[i1 + 3] as f32 * wl) * inv;
                    }
                }
                cached_sy = sy;
            }
            for (v, h) in vrow.iter_mut().zip(&hrow) {
                v[0] += h[0] * wy;
                v[1] += h[1] * wy;
                v[2] += h[2] * wy;
                v[3] += h[3] * wy;
            }
        }
        let inv_wy = 1.0 / wy_sum.max(1e-9);
        let out_row = &mut px[dy * dw_u * 4..(dy + 1) * dw_u * 4];
        for (dst, v) in out_row.chunks_exact_mut(4).zip(&vrow) {
            dst[0] = (v[0] * inv_wy).round().clamp(0.0, 255.0) as u8;
            dst[1] = (v[1] * inv_wy).round().clamp(0.0, 255.0) as u8;
            dst[2] = (v[2] * inv_wy).round().clamp(0.0, 255.0) as u8;
            dst[3] = (v[3] * inv_wy).round().clamp(0.0, 255.0) as u8;
        }
    }
    Image { w: dw, h: dh, px }
}

/// Window title for the overlay badge, falling back to the class-less "Window".
pub fn short_title(t: &str) -> String {
    let t = t.trim();
    if t.is_empty() {
        return "Window".into();
    }
    // Most apps put the app name last ("file.rs - Visual Studio Code"); keep it short.
    let mut s: String = t.chars().take(48).collect();
    if t.chars().count() > 48 {
        s.push('…');
    }
    s
}

#[allow(dead_code)]
pub fn class_name(h: HWND) -> String {
    let mut class = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut class) };
    String::from_utf16_lossy(&class[..n.max(0) as usize])
}

#[allow(dead_code)]
fn _w(s: &str) -> Vec<u16> {
    wide(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_round_trip_keeps_pixels() {
        let mut img = Image { w: 3, h: 2, px: vec![255; 24] };
        img.px[0] = 10; // B
        img.px[1] = 20; // G
        img.px[2] = 30; // R
        let back = decode_png(&encode_png(&img)).unwrap();
        assert_eq!((back.w, back.h), (3, 2));
        assert_eq!(&back.px[..4], &[10, 20, 30, 255]);
    }
    #[test]
    fn corners_become_transparent() {
        let mut img = Image { w: 40, h: 30, px: vec![200; 40 * 30 * 4] };
        round_corners(&mut img, 8.0);
        assert_eq!(img.px[3], 0, "the very corner is cut");
        assert_eq!(img.px[((15 * 40 + 20) * 4 + 3) as usize], 200, "the middle keeps its alpha");
    }
    #[test]
    fn downscale_averages() {
        let img = Image { w: 4, h: 4, px: (0..64).map(|i| if (i / 4) % 2 == 0 { 0 } else { 255 }).collect() };
        let d = downscale(&img, 2, 2);
        assert_eq!((d.w, d.h), (2, 2));
        assert!((d.px[0] as i32 - 128).abs() <= 1);
    }

    fn downscale_reference(img: &Image, max_w: u32, max_h: u32) -> Image {
        let s = (max_w as f64 / img.w as f64).min(max_h as f64 / img.h as f64).min(1.0);
        let (dw, dh) = (((img.w as f64 * s).round() as u32).max(1), ((img.h as f64 * s).round() as u32).max(1));
        if dw == img.w && dh == img.h {
            return img.clone();
        }
        let (fx, fy) = (img.w as f64 / dw as f64, img.h as f64 / dh as f64);
        let mut px = vec![0u8; (dw * dh * 4) as usize];
        for y in 0..dh {
            let y0 = y as f64 * fy;
            let y1 = y0 + fy;
            for x in 0..dw {
                let x0 = x as f64 * fx;
                let x1 = x0 + fx;
                let mut acc = [0f64; 4];
                let mut wsum = 0f64;
                let mut sy = y0.floor() as u32;
                while (sy as f64) < y1 && sy < img.h {
                    let wy = ((sy + 1) as f64).min(y1) - (sy as f64).max(y0);
                    let mut sx = x0.floor() as u32;
                    while (sx as f64) < x1 && sx < img.w {
                        let wx = ((sx + 1) as f64).min(x1) - (sx as f64).max(x0);
                        let wgt = wx * wy;
                        let i = ((sy * img.w + sx) * 4) as usize;
                        for c in 0..4 {
                            acc[c] += img.px[i + c] as f64 * wgt;
                        }
                        wsum += wgt;
                        sx += 1;
                    }
                    sy += 1;
                }
                let o = ((y * dw + x) * 4) as usize;
                for c in 0..4 {
                    px[o + c] = (acc[c] / wsum).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        Image { w: dw, h: dh, px }
    }

    #[test]
    fn downscale_matches_reference() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        };
        for (sw, sh, mw, mh) in [
            (4u32, 4u32, 2u32, 2u32),
            (137, 99, 137, 50),
            (137, 99, 50, 99),
            (320, 180, 123, 71),
            (1240, 634, 960, u32::MAX),
            (1920, 1080, 368, 208),
        ] {
            let px: Vec<u8> = (0..(sw * sh * 4) as usize).map(|_| next()).collect();
            let img = Image { w: sw, h: sh, px };
            let fast = downscale(&img, mw, mh);
            let slow = downscale_reference(&img, mw, mh);
            assert_eq!((fast.w, fast.h), (slow.w, slow.h), "{sw}x{sh} -> {mw}x{mh}");
            for (i, (&a, &b)) in fast.px.iter().zip(&slow.px).enumerate() {
                assert!((a as i32 - b as i32).abs() <= 1, "{sw}x{sh} -> {mw}x{mh} byte {i}: fast={a} slow={b}");
            }
        }
    }

    #[test]
    fn png_round_trip_with_alpha_and_crop() {
        // Premultiplied BGRA with opaque, semi-transparent, and fully transparent pixels.
        let img = Image {
            w: 3,
            h: 1,
            px: vec![
                10, 20, 30, 255, // opaque
                64, 32, 16, 128, // premultiplied ~50% alpha
                0, 0, 0, 0, // transparent
            ],
        };
        let back = decode_png(&encode_png(&img)).unwrap();
        assert_eq!(&back.px[0..4], &[10, 20, 30, 255]);
        assert_eq!(back.px[7], 128);
        assert!((back.px[4] as i32 - 64).abs() <= 1);
        assert!((back.px[5] as i32 - 32).abs() <= 1);
        assert!((back.px[6] as i32 - 16).abs() <= 1);
        assert_eq!(&back.px[8..12], &[0, 0, 0, 0]);

        let frame = Frame::from_pixels(10, 20, 4, 3, vec![42; 4 * 3 * 4]);
        let cropped = frame.crop(Rect { l: 11, t: 21, r: 13, b: 23 }, 0.0).unwrap();
        assert_eq!((cropped.w, cropped.h), (2, 2));
        assert!(cropped.opaque());
        assert_eq!(&cropped.px[..4], &[42, 42, 42, 255]);
    }

    #[test]
    #[ignore]
    fn bench_imaging() {
        let (w, h) = (2560u32, 1440u32);
        let px: Vec<u8> = (0..(w * h * 4) as usize).map(|i| if i % 4 == 3 { 255 } else { (i * 2654435761usize >> 13) as u8 }).collect();
        let img = Image { w, h, px };
        let time = |name: &str, iters: u32, f: &mut dyn FnMut()| {
            f();
            let t = std::time::Instant::now();
            for _ in 0..iters {
                f();
            }
            println!("{name}: {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / iters as f64);
        };
        time("downscale 2560x1440 -> 368x208 (new separable)", 15, &mut || {
            std::hint::black_box(downscale(std::hint::black_box(&img), 368, 208));
        });
        time("downscale 2560x1440 -> 368x208 (old 2D box)", 5, &mut || {
            std::hint::black_box(downscale_reference(std::hint::black_box(&img), 368, 208));
        });
        time("downscale 1240x634 -> 960x491 GIF (new separable)", 20, &mut || {
            std::hint::black_box(downscale_slice(std::hint::black_box(&img.px[..1240 * 634 * 4]), 1240, 634, 960, u32::MAX));
        });
        time("encode_png 2560x1440 opaque", 5, &mut || {
            std::hint::black_box(encode_png(std::hint::black_box(&img)));
        });
        let png = encode_png(&img);
        time("decode_png 2560x1440 opaque", 5, &mut || {
            std::hint::black_box(decode_png(std::hint::black_box(&png)));
        });
    }
}
