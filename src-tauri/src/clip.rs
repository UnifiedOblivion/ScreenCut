//! The clipboard: a capture goes on as CF_DIB (every app reads it) and, once encoded, as PNG
//! (keeps transparent window corners for apps that read it). ScreenCut remembers the clipboard
//! sequence number it wrote, so an edit can refresh the clipboard only while the user has not
//! copied anything else since.

use crate::capture::Image;
use crate::util::wide;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::{CF_DIB, CF_HDROP, CF_UNICODETEXT};

static OUR_SEQ: AtomicU32 = AtomicU32::new(0);

pub fn png_format() -> u32 {
    let n = wide("PNG");
    unsafe { RegisterClipboardFormatW(PCWSTR(n.as_ptr())) }
}

fn global(bytes: &[u8]) -> Option<HGLOBAL> {
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
        let p = GlobalLock(h) as *mut u8;
        if p.is_null() {
            let _ = GlobalFree(Some(h));
            return None;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(h);
        Some(h)
    }
}

/// A bottom-up 32-bit CF_DIB. Transparent corners are composited over white, since most readers
/// of CF_DIB ignore alpha and would show them black.
pub fn dib_bytes(img: &Image) -> Vec<u8> {
    let hdr = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: img.w as i32,
        biHeight: img.h as i32,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: img.w * img.h * 4,
        ..Default::default()
    };
    let mut out = Vec::with_capacity(std::mem::size_of::<BITMAPINFOHEADER>() + img.px.len());
    out.extend_from_slice(unsafe { std::slice::from_raw_parts(&hdr as *const _ as *const u8, std::mem::size_of::<BITMAPINFOHEADER>()) });
    let row = (img.w * 4) as usize;
    if img.opaque() {
        for y in (0..img.h as usize).rev() {
            out.extend_from_slice(&img.px[y * row..(y + 1) * row]);
        }
    } else {
        for y in (0..img.h as usize).rev() {
            let src = &img.px[y * row..(y + 1) * row];
            for p in src.chunks_exact(4) {
                let a = p[3] as u32;
                if a == 255 {
                    out.extend_from_slice(&[p[0], p[1], p[2], 255]);
                } else {
                    // premultiplied over white
                    let inv = 255 - a;
                    out.extend_from_slice(&[
                        (p[0] as u32 + inv).min(255) as u8,
                        (p[1] as u32 + inv).min(255) as u8,
                        (p[2] as u32 + inv).min(255) as u8,
                        255,
                    ]);
                }
            }
        }
    }
    out
}

/// Puts an image on the clipboard. `owner` must be a window of the calling thread.
pub fn set(owner: HWND, img: &Image, png: Option<&[u8]>) -> bool {
    unsafe {
        if OpenClipboard(Some(owner)).is_err() {
            log::warn!("clipboard busy");
            return false;
        }
        let _ = EmptyClipboard();
        let mut ok = false;
        if let Some(h) = global(&dib_bytes(img)) {
            ok = SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(h.0))).is_ok();
        }
        if let Some(png) = png {
            if let Some(h) = global(png) {
                let _ = SetClipboardData(png_format(), Some(HANDLE(h.0)));
            }
        }
        let _ = CloseClipboard();
        OUR_SEQ.store(GetClipboardSequenceNumber(), Ordering::Relaxed);
        ok
    }
}

/// Adds the PNG to what ScreenCut already put on the clipboard, if nothing replaced it since.
pub fn add_png(owner: HWND, png: &[u8]) {
    unsafe {
        if GetClipboardSequenceNumber() != OUR_SEQ.load(Ordering::Relaxed) {
            return;
        }
        if OpenClipboard(Some(owner)).is_err() {
            return;
        }
        if let Some(h) = global(png) {
            let _ = SetClipboardData(png_format(), Some(HANDLE(h.0)));
        }
        let _ = CloseClipboard();
        OUR_SEQ.store(GetClipboardSequenceNumber(), Ordering::Relaxed);
    }
}

/// Puts text on the clipboard (CF_UNICODETEXT): what the colour picker and text capture copy.
pub fn set_text(owner: HWND, text: &str) -> bool {
    let mut w: Vec<u16> = text.encode_utf16().collect();
    w.push(0);
    let bytes = unsafe { std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 2) };
    unsafe {
        if OpenClipboard(Some(owner)).is_err() {
            log::warn!("clipboard busy");
            return false;
        }
        let _ = EmptyClipboard();
        let ok = global(bytes).map(|h| SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(h.0))).is_ok()).unwrap_or(false);
        let _ = CloseClipboard();
        OUR_SEQ.store(GetClipboardSequenceNumber(), Ordering::Relaxed);
        ok
    }
}

/// Puts files on the clipboard (CF_HDROP), as Explorer's Copy does: a recording pastes into a
/// chat or a folder.
pub fn set_files(owner: HWND, files: &[std::path::PathBuf]) -> bool {
    // DROPFILES, then the wide paths, each ending in a NUL, and a final NUL.
    let mut list: Vec<u16> = Vec::new();
    for f in files {
        list.extend(f.to_string_lossy().encode_utf16());
        list.push(0);
    }
    list.push(0);
    let header: [u32; 5] = [20, 0, 0, 0, 1]; // pFiles, pt.x, pt.y, fNC, fWide
    let mut bytes = Vec::with_capacity(20 + list.len() * 2);
    for v in header {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for c in list {
        bytes.extend_from_slice(&c.to_le_bytes());
    }
    unsafe {
        if OpenClipboard(Some(owner)).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let ok = global(&bytes).map(|h| SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(h.0))).is_ok()).unwrap_or(false);
        let _ = CloseClipboard();
        OUR_SEQ.store(GetClipboardSequenceNumber(), Ordering::Relaxed);
        ok
    }
}

/// True while the clipboard still holds what ScreenCut last wrote.
pub fn still_ours() -> bool {
    unsafe { GetClipboardSequenceNumber() == OUR_SEQ.load(Ordering::Relaxed) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dib_bytes_bottom_up_and_composites_alpha_over_white() {
        let hdr_len = std::mem::size_of::<BITMAPINFOHEADER>();
        // Opaque 2x2: row 0 = [1,2,3,255; 4,5,6,255], row 1 = [7,8,9,255; 10,11,12,255]
        let opaque = Image { w: 2, h: 2, px: vec![1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255, 10, 11, 12, 255] };
        let d = dib_bytes(&opaque);
        assert_eq!(d.len(), hdr_len + 16);
        assert_eq!(&d[hdr_len..hdr_len + 8], &[7, 8, 9, 255, 10, 11, 12, 255]);
        assert_eq!(&d[hdr_len + 8..], &[1, 2, 3, 255, 4, 5, 6, 255]);

        // Transparent pixel composites over white; semi-transparent premultiplied over white.
        let alpha = Image { w: 2, h: 1, px: vec![0, 0, 0, 0, 0, 64, 128, 128] };
        let d2 = dib_bytes(&alpha);
        assert_eq!(&d2[hdr_len..hdr_len + 4], &[255, 255, 255, 255]);
        assert_eq!(&d2[hdr_len + 4..], &[127, 191, 255, 255]);
    }
}
