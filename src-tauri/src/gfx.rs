//! Direct2D and DirectWrite for the native surfaces (the capture overlay and the thumbnail), with
//! Vellum's colours and Geist loaded from the app itself. Factories are created once on the
//! native thread and kept; they cost a few hundred KB, while render targets are made per surface
//! and dropped with it.

use crate::util::wide;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows_numerics::Matrix3x2;

pub struct Gfx {
    pub d2d: ID2D1Factory1,
    pub dw: IDWriteFactory5,
    /// Geist from the app's own font file, or None to fall back to Segoe UI Variable.
    fonts: Option<IDWriteFontCollection1>,
    round_stroke: ID2D1StrokeStyle,
    tabular: Option<IDWriteTypography>,
    formats: RefCell<HashMap<(u32, u32), IDWriteTextFormat>>,
}

thread_local! {
    static GFX: OnceCell<Gfx> = const { OnceCell::new() };
}

pub fn with<R>(f: impl FnOnce(&Gfx) -> R) -> R {
    GFX.with(|g| f(g.get_or_init(|| Gfx::new().expect("Direct2D is available on Windows 11"))))
}

/// Geist (SIL Open Font License), the variable latin cut that Settings and the editor load too.
static GEIST: &[u8] = include_bytes!("../../src/assets/fonts/Geist-latin-wght.woff2");

impl Gfx {
    fn new() -> windows::core::Result<Gfx> {
        unsafe {
            let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let fonts = match load_geist(&dw) {
                Ok(c) => Some(c),
                Err(e) => {
                    log::warn!("Geist unavailable, using Segoe UI Variable: {e}");
                    None
                }
            };
            let base: ID2D1Factory = d2d.cast()?;
            let sprops = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                dashStyle: D2D1_DASH_STYLE_SOLID,
                dashOffset: 0.0,
            };
            let round_stroke = base.CreateStrokeStyle(&sprops, None)?;
            let tabular = dw.CreateTypography().ok().inspect(|t| {
                let _ = t.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 });
            });
            Ok(Gfx { d2d, dw, fonts, round_stroke, tabular, formats: RefCell::new(HashMap::new()) })
        }
    }

    /// The factory's Direct2D 1.0 face, whose stroke styles take the plain properties.
    pub fn base(&self) -> ID2D1Factory {
        self.d2d.cast().expect("ID2D1Factory")
    }

    /// A text format in the interface face. `size` is in pixels (cached by size and weight).
    pub fn text(&self, size: f32, weight: u32) -> IDWriteTextFormat {
        let key = (size.to_bits(), weight);
        if let Some(f) = self.formats.borrow().get(&key) {
            return f.clone();
        }
        unsafe {
            let (family, coll): (PCWSTR, Option<IDWriteFontCollection>) = match &self.fonts {
                Some(c) => (w!("Geist"), c.cast().ok()),
                None => (w!("Segoe UI Variable Text"), None),
            };
            let f = self
                .dw
                .CreateTextFormat(family, coll.as_ref(), DWRITE_FONT_WEIGHT(weight as i32), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("en-us"))
                .expect("text format");
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            self.formats.borrow_mut().insert(key, f.clone());
            f
        }
    }

    /// Lays out one line of text; returns the layout and its width and height in pixels.
    /// Figures are tabular so changing numbers do not jitter.
    pub fn layout(&self, s: &str, fmt: &IDWriteTextFormat) -> (IDWriteTextLayout, f32, f32) {
        unsafe {
            let ws: Vec<u16> = s.encode_utf16().collect();
            let l = self.dw.CreateTextLayout(&ws, fmt, 4096.0, 512.0).expect("text layout");
            if let Some(t) = &self.tabular {
                let _ = l.SetTypography(t, DWRITE_TEXT_RANGE { startPosition: 0, length: ws.len() as u32 });
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            let _ = l.GetMetrics(&mut m);
            (l, m.width, m.height)
        }
    }
}

unsafe fn load_geist(dw: &IDWriteFactory5) -> windows::core::Result<IDWriteFontCollection1> {
    let loader = dw.CreateInMemoryFontFileLoader()?;
    dw.RegisterFontFileLoader(&loader)?;
    let builder = dw.CreateFontSetBuilder()?;
    for data in [GEIST] {
        // DirectWrite reads WOFF2 itself: unpack to a plain font stream, then copy it into the
        // in-memory loader so the bytes outlive this function.
        let stream = dw.UnpackFontFile(DWRITE_CONTAINER_TYPE_WOFF2, data.as_ptr() as _, data.len() as u32)?;
        let size = stream.GetFileSize()?;
        let mut frag: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut ctx: *mut std::ffi::c_void = std::ptr::null_mut();
        stream.ReadFileFragment(&mut frag as *mut _ as *mut *mut std::ffi::c_void, 0, size, &mut ctx)?;
        let bytes = std::slice::from_raw_parts(frag as *const u8, size as usize).to_vec();
        stream.ReleaseFileFragment(ctx);
        let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
        let file = loader.CreateInMemoryFontFileReference(dw, leaked.as_ptr() as _, leaked.len() as u32, None)?;
        builder.AddFontFile(&file)?;
    }
    let set = builder.CreateFontSet()?;
    // Geist is one variable font: the typographic model keeps it one family, "Geist", whose
    // weight axis answers the weights asked for. The older weight-stretch-style model would split
    // its named instances into families of their own ("Geist SemiBold").
    if let Ok(f6) = dw.cast::<IDWriteFactory6>() {
        if let Ok(c) = f6.CreateFontCollectionFromFontSet(&set, DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC) {
            return c.cast();
        }
    }
    dw.CreateFontCollectionFromFontSet(&set)
}

// ---------------------------------------------------------------------------------------------
// Colour: Vellum's tokens (src/styles/tokens.css), as D2D colours.

pub fn hex(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((rgb >> 16) & 0xff) as f32 / 255.0,
        g: ((rgb >> 8) & 0xff) as f32 / 255.0,
        b: (rgb & 0xff) as f32 / 255.0,
        a,
    }
}

// Obsidian Press: the neutral ladder, pearl for controls, the main colour (--live*) only for what
// is live: the window being targeted, the region being drawn, an open editor, an edit landing.
pub const BG_WELL: u32 = 0x060607;
pub const BG_SURFACE: u32 = 0x131316;
pub const BG_PRESSED: u32 = 0x222227;
/// Floating panels (menus, toasts, the overlay's pills and loupe): `--bg-menu`.
pub const BG_MENU: u32 = 0x16161a;
pub const TEXT: u32 = 0xf4f4f6;
pub const TEXT_2: u32 = 0xa6a6ae;
pub const TEXT_3: u32 = 0x888891;
pub const TEXT_INV: u32 = 0x09090b;
/// The pearl primary (`--primary-bg`); white under the pointer.
pub const PRIMARY: u32 = 0xf0f0f3;
pub const LIVE: u32 = 0x8b7af0;
pub const LIVE_2: u32 = 0xb4a7ff;
pub const LIVE_PALE: u32 = 0xddd6ff;
/// Success is white with a drawn check.
pub const OK: u32 = 0xf0f0f2;
/// Rose: what failed (`--danger`).
pub const DANGER: u32 = 0xf0717c;

pub fn rectf(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

pub fn rrect(l: f32, t: f32, r: f32, b: f32, rad: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT { rect: rectf(l, t, r, b), radiusX: rad, radiusY: rad }
}

pub fn pt(x: f32, y: f32) -> windows_numerics::Vector2 {
    windows_numerics::Vector2 { X: x, Y: y }
}

pub fn identity() -> Matrix3x2 {
    Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 }
}

/// Scale about (cx, cy), then translate.
pub fn scale_at(s: f32, cx: f32, cy: f32, dx: f32, dy: f32) -> Matrix3x2 {
    Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: cx - s * cx + dx, M32: cy - s * cy + dy }
}

pub fn brush(rt: &ID2D1RenderTarget, c: D2D1_COLOR_F) -> ID2D1SolidColorBrush {
    unsafe { rt.CreateSolidColorBrush(&c, None).expect("brush") }
}

/// A soft drop shadow under a rounded rectangle, as stacked translucent rounded rectangles,
/// reusing a caller-owned solid brush. Cheaper than a blur effect and close to Vellum's
/// --shadow-menu at these sizes.
pub fn soft_shadow_with(rt: &ID2D1RenderTarget, b: &ID2D1SolidColorBrush, r: D2D_RECT_F, radius: f32, spread: f32, dy: f32, alpha: f32) {
    let steps = 10;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let grow = spread * (1.0 - t);
        let a = alpha * (t * t) / steps as f32 * 2.2;
        unsafe {
            b.SetColor(&hex(0, a));
            rt.FillRoundedRectangle(&rrect(r.left - grow, r.top - grow + dy, r.right + grow, r.bottom + grow + dy, radius + grow), b);
        }
    }
}

/// A path built from a closure, for icons and glyphs.
pub fn path(f: impl FnOnce(&ID2D1GeometrySink)) -> ID2D1PathGeometry {
    with(|g| unsafe {
        let p = g.d2d.CreatePathGeometry().expect("path");
        let s = p.Open().expect("sink");
        f(&s);
        let _ = s.Close();
        p.cast().expect("path geometry")
    })
}

pub fn stroke_style() -> ID2D1StrokeStyle {
    with(|g| g.round_stroke.clone())
}

/// Builds a geometry from SVG path data, so the native surfaces draw the same icon paths as the
/// webview (Vellum's 20px icon family). Supports M L H V C S Q A Z, absolute and relative.
/// `k` scales and (dx, dy) offsets every coordinate.
pub fn svg(d: &str, k: f32, dx: f32, dy: f32, filled: bool) -> ID2D1PathGeometry {
    let toks = tokenize(d);
    path(|s| unsafe {
        let mut i = 0;
        let (mut x, mut y) = (0f32, 0f32);
        let (mut sx, mut sy) = (0f32, 0f32);
        let (mut cx2, mut cy2) = (0f32, 0f32); // last control point for S
        let mut open = false;
        let mut cmd = 'M';
        let begin = if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW };
        let p = |x: f32, y: f32| pt(x * k + dx, y * k + dy);
        let num = |i: &mut usize| -> f32 {
            let v = match toks.get(*i) {
                Some(Tok::Num(n)) => *n,
                _ => 0.0,
            };
            *i += 1;
            v
        };
        while i < toks.len() {
            if let Tok::Cmd(c) = toks[i] {
                cmd = c;
                i += 1;
            }
            let rel = cmd.is_ascii_lowercase();
            let (bx, by) = if rel { (x, y) } else { (0.0, 0.0) };
            match cmd.to_ascii_uppercase() {
                'M' => {
                    if open {
                        s.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    x = bx + num(&mut i);
                    y = by + num(&mut i);
                    sx = x;
                    sy = y;
                    s.BeginFigure(p(x, y), begin);
                    open = true;
                    // Further pairs after M are line-tos.
                    cmd = if rel { 'l' } else { 'L' };
                }
                'L' => {
                    x = bx + num(&mut i);
                    y = by + num(&mut i);
                    s.AddLine(p(x, y));
                }
                'H' => {
                    x = bx + num(&mut i);
                    s.AddLine(p(x, y));
                }
                'V' => {
                    y = by + num(&mut i);
                    s.AddLine(p(x, y));
                }
                'C' => {
                    let (x1, y1) = (bx + num(&mut i), by + num(&mut i));
                    let (x2, y2) = (bx + num(&mut i), by + num(&mut i));
                    let (x3, y3) = (bx + num(&mut i), by + num(&mut i));
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(x1, y1), point2: p(x2, y2), point3: p(x3, y3) });
                    (cx2, cy2, x, y) = (x2, y2, x3, y3);
                }
                'S' => {
                    let (x1, y1) = (2.0 * x - cx2, 2.0 * y - cy2);
                    let (x2, y2) = (bx + num(&mut i), by + num(&mut i));
                    let (x3, y3) = (bx + num(&mut i), by + num(&mut i));
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(x1, y1), point2: p(x2, y2), point3: p(x3, y3) });
                    (cx2, cy2, x, y) = (x2, y2, x3, y3);
                }
                'Q' => {
                    let (x1, y1) = (bx + num(&mut i), by + num(&mut i));
                    let (x2, y2) = (bx + num(&mut i), by + num(&mut i));
                    s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: p(x1, y1), point2: p(x2, y2) });
                    (x, y) = (x2, y2);
                }
                'A' => {
                    let (rx, ry, rot) = (num(&mut i), num(&mut i), num(&mut i));
                    let (large, sweep) = (num(&mut i) != 0.0, num(&mut i) != 0.0);
                    let (x2, y2) = (bx + num(&mut i), by + num(&mut i));
                    s.AddArc(&D2D1_ARC_SEGMENT {
                        point: p(x2, y2),
                        size: D2D_SIZE_F { width: rx * k, height: ry * k },
                        rotationAngle: rot,
                        sweepDirection: if sweep { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                        arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                    });
                    (x, y) = (x2, y2);
                }
                'Z' => {
                    if open {
                        s.EndFigure(D2D1_FIGURE_END_CLOSED);
                        open = false;
                    }
                    (x, y) = (sx, sy);
                }
                _ => i += 1,
            }
            if !matches!(cmd.to_ascii_uppercase(), 'C' | 'S') {
                (cx2, cy2) = (x, y);
            }
        }
        if open {
            s.EndFigure(D2D1_FIGURE_END_OPEN);
        }
    })
}

#[derive(Clone, Copy, Debug)]
enum Tok {
    Cmd(char),
    Num(f32),
}

fn tokenize(d: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let b = d.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            out.push(Tok::Cmd(c));
            i += 1;
        } else if c == '-' || c == '.' || c.is_ascii_digit() {
            let start = i;
            let mut seen_dot = c == '.';
            i += 1;
            while i < b.len() {
                let ch = b[i] as char;
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else if (ch == 'e' || ch == 'E') && i + 1 < b.len() {
                    i += 1;
                    if b[i] == b'-' || b[i] == b'+' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            out.push(Tok::Num(d[start..i].parse().unwrap_or(0.0)));
        } else {
            i += 1;
        }
    }
    out
}

#[allow(dead_code)]
pub fn w16(s: &str) -> Vec<u16> {
    wide(s)
}
