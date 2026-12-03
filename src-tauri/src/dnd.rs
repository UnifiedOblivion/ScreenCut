//! Dragging a capture into another app. The data object is the shell's own for the PNG file
//! (CF_HDROP and shell IDs: Explorer, browsers, Slack, Teams, Discord, Office, VS Code all take
//! it), plus the image itself as "PNG" and CF_DIB for apps that accept pixels rather than files.
//! The drag image is the thumbnail card, held where the pointer grabbed it.

use crate::capture::Image;
use crate::clip;
use crate::util::wide;
use std::path::Path;
use windows::core::{PCWSTR, Interface};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::*;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    Dropped,
    Cancelled,
    Failed,
}

fn hglobal(bytes: &[u8]) -> Option<HGLOBAL> {
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
        let p = GlobalLock(h) as *mut u8;
        if p.is_null() {
            return None;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(h);
        Some(h)
    }
}

unsafe fn add_global(obj: &IDataObject, format: u32, bytes: &[u8]) {
    let Some(h) = hglobal(bytes) else { return };
    let fe = FORMATETC { cfFormat: format as u16, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    let med = STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: h }, pUnkForRelease: std::mem::ManuallyDrop::new(None) };
    if obj.SetData(&fe, &med, true).is_err() {
        let _ = GlobalFree(Some(h));
    }
}

/// A premultiplied 32-bit top-down DIB section for the drag image.
unsafe fn drag_bitmap(img: &Image) -> Option<HBITMAP> {
    let bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: img.w as i32,
            biHeight: -(img.h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bmp = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
    std::ptr::copy_nonoverlapping(img.px.as_ptr(), bits as *mut u8, img.px.len());
    Some(bmp)
}

/// Runs a drag of `file` from `hwnd`. Blocks in OLE's modal loop until the drop or cancel.
/// `card` is the drag image (premultiplied BGRA) and (gx, gy) where in it the pointer holds.
pub fn drag(hwnd: HWND, file: &Path, full: Option<&Image>, png: Option<&[u8]>, card: &Image, gx: i32, gy: i32) -> Outcome {
    unsafe {
        let path = wide(&file.to_string_lossy());
        let mut pidl: *mut ITEMIDLIST = std::ptr::null_mut();
        if let Err(e) = SHParseDisplayName(PCWSTR(path.as_ptr()), None, &mut pidl, 0, None) {
            log::error!("drag: parse {}: {e}", file.display());
            return Outcome::Failed;
        }
        let child = ILClone(ILFindLastID(pidl));
        let parent = ILClone(pidl);
        let _ = ILRemoveLastID(Some(parent));
        let obj: windows::core::Result<IDataObject> = SHCreateDataObject(Some(parent), Some(&[child as *const ITEMIDLIST]), None);
        ILFree(Some(pidl));
        ILFree(Some(parent));
        ILFree(Some(child));
        let obj = match obj {
            Ok(o) => o,
            Err(e) => {
                log::error!("drag: data object: {e}");
                return Outcome::Failed;
            }
        };
        if let Some(png) = png {
            add_global(&obj, clip::png_format(), png);
        }
        // Some targets (Paint among them) only accept a drag that allows a move, so moving is
        // allowed; this tells Explorer to copy unless the user holds Shift.
        let preferred = RegisterClipboardFormatW(windows::core::w!("Preferred DropEffect"));
        add_global(&obj, preferred, &DROPEFFECT_COPY.0.to_le_bytes());
        if let Some(full) = full {
            add_global(&obj, CF_DIB.0 as u32, &clip::dib_bytes(full));
        }
        // The card follows the pointer, held where it was grabbed.
        if let Ok(helper) = CoCreateInstance::<_, IDragSourceHelper>(&CLSID_DragDropHelper, None, CLSCTX_INPROC_SERVER) {
            if let Some(bmp) = drag_bitmap(card) {
                let shdi = SHDRAGIMAGE {
                    sizeDragImage: SIZE { cx: card.w as i32, cy: card.h as i32 },
                    ptOffset: POINT { x: gx, y: gy },
                    hbmpDragImage: bmp,
                    crColorKey: COLORREF(0xFFFFFFFF),
                };
                // On success the helper owns the bitmap.
                if helper.InitializeFromBitmap(&shdi, &obj).is_err() {
                    let _ = DeleteObject(bmp.into());
                }
            }
        }
        let r = SHDoDragDrop(Some(hwnd), &obj, None, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK);
        match r {
            Ok(eff) if eff != DROPEFFECT_NONE => Outcome::Dropped,
            Ok(_) => Outcome::Cancelled,
            // DRAGDROP_S_DROP arrives as Ok; DRAGDROP_S_CANCEL as Ok with no effect.
            Err(e) if e.code() == DRAGDROP_S_CANCEL => Outcome::Cancelled,
            Err(e) => {
                log::warn!("drag: {e}");
                Outcome::Failed
            }
        }
    }
}

#[allow(dead_code)]
fn _iface<T: Interface>(_: &T) {}
