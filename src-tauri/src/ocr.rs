//! Text recognition with Windows' own engine (Windows.Media.Ocr): on the PC, in the languages
//! the user has installed, with nothing downloaded and nothing resident. The engine is created
//! for one request on a thread of its own and released with it.

use crate::capture::Image;
use serde::Serialize;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

/// One recognised word, in the image's pixels.
#[derive(Clone, Serialize)]
pub struct Word {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Serialize)]
pub struct Line {
    pub text: String,
    pub words: Vec<Word>,
}

/// Recognises the text in `img`. Blocks for as long as the engine takes (usually 100–400 ms).
pub fn recognize(img: Image) -> Result<Vec<Line>, String> {
    recognize_pass(img, false)
}

/// A second reading at the image's own size, for when the first one doubled it: the engine misses
/// different words at each size (monospace digits, dashes), so redaction reads both. Empty when the
/// first reading already used the image's own size.
pub fn recognize_second(img: Image) -> Result<Vec<Line>, String> {
    if scale_for(&img) < 1.01 {
        return Ok(Vec::new());
    }
    recognize_pass(img, true)
}

fn recognize_pass(img: Image, own_size: bool) -> Result<Vec<Line>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("screencut-ocr".into())
        .spawn(move || {
            unsafe {
                let _ = windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED);
            }
            let t = crate::util::now_ms();
            let r = run(&img, own_size).map_err(|e| {
                log::warn!("ocr: {e}");
                e
            });
            if let Ok(lines) = &r {
                log::info!("ocr: {}x{} -> {} lines in {:.0} ms", img.w, img.h, lines.len(), crate::util::now_ms() - t);
            }
            let _ = tx.send(r);
        })
        .map_err(|e| e.to_string())?;
    rx.recv().map_err(|_| "Text recognition stopped unexpectedly.".to_string())?
}

/// The lines as plain text, one per line.
pub fn text_of(lines: &[Line]) -> String {
    lines.iter().map(|l| l.text.trim_end()).collect::<Vec<_>>().join("\n")
}

/// The scale the first reading uses. Interface text is small: doubling it reads markedly better.
/// Larger images are brought down to what the engine accepts.
fn scale_for(img: &Image) -> f32 {
    let max = OcrEngine::MaxImageDimension().unwrap_or(2600) as f32;
    let big = img.w.max(img.h) as f32;
    let mut k: f32 = if img.h <= 900 && big * 2.0 <= max { 2.0 } else { 1.0 };
    if big * k > max {
        k = max / big;
    }
    k
}

fn run(img: &Image, own_size: bool) -> Result<Vec<Line>, String> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages().map_err(|_| no_language())?;
    let k = if own_size { 1.0 } else { scale_for(img) };
    let src = if (k - 1.0).abs() < 0.01 {
        img.clone()
    } else if k > 1.0 {
        upscale2(img)
    } else {
        crate::capture::downscale(img, (img.w as f32 * k) as u32, (img.h as f32 * k) as u32)
    };
    let k = src.w as f32 / img.w as f32;
    let writer = DataWriter::new().map_err(err)?;
    writer.WriteBytes(&src.px).map_err(err)?;
    let buf = writer.DetachBuffer().map_err(err)?;
    let bmp = SoftwareBitmap::CreateCopyFromBuffer(&buf, BitmapPixelFormat::Bgra8, src.w as i32, src.h as i32).map_err(err)?;
    let result = engine.RecognizeAsync(&bmp).map_err(err)?.join().map_err(err)?;
    let mut out = Vec::new();
    for line in result.Lines().map_err(err)? {
        let mut words = Vec::new();
        for w in line.Words().map_err(err)? {
            let r = w.BoundingRect().map_err(err)?;
            words.push(Word { text: w.Text().map_err(err)?.to_string(), x: r.X / k, y: r.Y / k, w: r.Width / k, h: r.Height / k });
        }
        out.push(Line { text: line.Text().map_err(err)?.to_string(), words });
    }
    Ok(out)
}

fn err(e: windows::core::Error) -> String {
    format!("Text recognition failed ({})", e.message())
}

fn no_language() -> String {
    "Windows has no text-recognition language installed. Add one in Settings → Time & language → Language & region.".into()
}

/// Doubles an image's size with bilinear filtering.
fn upscale2(img: &Image) -> Image {
    let (w, h) = (img.w as usize, img.h as usize);
    let (ow, oh) = (w * 2, h * 2);
    let mut px = vec![0u8; ow * oh * 4];
    let at = |x: usize, y: usize, c: usize| img.px[(y.min(h - 1) * w + x.min(w - 1)) * 4 + c] as u32;
    for oy in 0..oh {
        // Sample centres: output pixel oy maps to (oy + 0.5) / 2 - 0.5 in the source.
        let sy = ((oy as f32 + 0.5) / 2.0 - 0.5).max(0.0);
        let (y0, fy) = (sy as usize, sy.fract());
        for ox in 0..ow {
            let sx = ((ox as f32 + 0.5) / 2.0 - 0.5).max(0.0);
            let (x0, fx) = (sx as usize, sx.fract());
            for c in 0..4 {
                let top = at(x0, y0, c) as f32 * (1.0 - fx) + at(x0 + 1, y0, c) as f32 * fx;
                let bot = at(x0, y0 + 1, c) as f32 * (1.0 - fx) + at(x0 + 1, y0 + 1, c) as f32 * fx;
                px[(oy * ow + ox) * 4 + c] = (top * (1.0 - fy) + bot * fy).round() as u8;
            }
        }
    }
    Image { w: ow as u32, h: oh as u32, px }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upscale_doubles() {
        let img = Image { w: 2, h: 1, px: vec![0, 0, 0, 255, 255, 255, 255, 255] };
        let u = upscale2(&img);
        assert_eq!((u.w, u.h), (4, 2));
        assert_eq!(u.px[3], 255);
        assert!(u.px[4] < u.px[8]);
    }
}
