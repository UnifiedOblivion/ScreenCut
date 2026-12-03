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
        let mut px = vec![0u8; (w * h * 4) as usize];
        let src = self.bytes();
        let stride = (self.w * 4) as usize;
        for row in 0..h as usize {
            let sy = (r.t - self.y) as usize + row;
            let s = sy * stride + ((r.l - self.x) as usize) * 4;
            px[row * w as usize * 4..(row + 1) * w as usize * 4].copy_from_slice(&src[s..s + w as usize * 4]);
        }
        for a in px.iter_mut().skip(3).step_by(4) {
            *a = 255;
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

/// Un-premultiplies a BGRA image in place (PNG stores straight alpha).
pub fn unpremultiply(px: &mut [u8]) {
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a > 0 && a < 255 {
            for c in 0..3 {
                p[c] = ((p[c] as u32 * 255 + a / 2) / a).min(255) as u8;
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
        let data: Vec<u8> = if opaque {
            img.px.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect()
        } else {
            let mut v = img.px.clone();
            unpremultiply(&mut v);
            v.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect()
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
    let rgb: Vec<u8> = img
        .px
        .chunks_exact(4)
        .flat_map(|p| {
            let a = p[3] as u32;
            let o = |c: u8| (c as u32 + (255 - a)).min(255) as u8;
            [o(p[2]), o(p[1]), o(p[0])]
        })
        .collect();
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
                px.extend_from_slice(&[(p[2] as u32 * a / 255) as u8, (p[1] as u32 * a / 255) as u8, (p[0] as u32 * a / 255) as u8, p[3]]);
            }
        }
        png::ColorType::Rgb => {
            for p in buf[..info.buffer_size()].chunks_exact(3) {
                px.extend_from_slice(&[p[2], p[1], p[0], 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for p in buf[..info.buffer_size()].chunks_exact(2) {
                let g = (p[0] as u32 * p[1] as u32 / 255) as u8;
                px.extend_from_slice(&[g, g, g, p[1]]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in &buf[..info.buffer_size()] {
                px.extend_from_slice(&[g, g, g, 255]);
            }
        }
        _ => return None,
    }
    Some(Image { w, h, px })
}

/// Area-average downscale to fit inside (max_w, max_h), for thumbnails. Premultiplied in and out.
pub fn downscale(img: &Image, max_w: u32, max_h: u32) -> Image {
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
}
