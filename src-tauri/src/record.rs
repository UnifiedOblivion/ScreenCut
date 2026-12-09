//! Screen recording: an area, a window or a whole monitor to MP4 (H.264, with what the PC plays
//! if Settings asks) or GIF. Nothing of it exists until a recording starts, and all of it is gone
//! when it stops.
//!
//! One recorder thread owns everything heavy: its own Direct3D device, a Windows.Graphics.Capture
//! session on the monitor (frames arrive only when the screen changes, so a still screen costs
//! almost nothing), the encoder (Media Foundation's sink writer, which uses the GPU's H.264
//! encoder, or WIC's GIF encoder) and the loopback audio client. The native thread draws the
//! control bar and the frame round the area; both are left out of the recording.

use crate::capture::{self, Image, Monitor, Rect};
use crate::gfx::{self, hex, rectf, rrect};
use crate::util::now_ms;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender};
use std::time::Duration;
use windows::core::{w, Interface, PCWSTR};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::{InitPropVariantFromBuffer, PropVariantClear, PROPVARIANT};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, CLSCTX_INPROC_SERVER};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Variant::VT_UI2;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::*;

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

enum Cmd {
    Pause(bool),
    Stop { save: bool },
}

struct Cfg {
    mon: Monitor,
    /// The area, in the monitor's own pixels, with an even width and height.
    area: Rect,
    path: PathBuf,
    gif: bool,
    fps: u32,
    cursor: bool,
    clicks: bool,
    audio: bool,
}

struct Done {
    path: PathBuf,
    duration_ms: u64,
}

// ---------------------------------------------------------------------------------------------
// Start and stop (native thread)

/// Starts recording `rect` (screen pixels). `first` is the frozen frame's crop, for the card.
pub fn start(rect: Rect, first: Image) {
    if active() {
        return;
    }
    let s = crate::settings::get();
    let mons = capture::monitors();
    let (cx, cy) = rect.center();
    let Some(mon) = capture::monitor_at(&mons, cx, cy).cloned() else { return };
    // One monitor: an area across a bezel is cut to the monitor it is mostly on.
    let Some(r) = rect.intersect(&mon.rect) else { return };
    let (mut w, mut h) = (r.w(), r.h());
    w -= w % 2;
    h -= h % 2;
    if w < 16 || h < 16 {
        crate::toast::show("That area is too small to record", crate::toast::Glyph::Alert, 2200);
        return;
    }
    let area = Rect { l: r.l - mon.rect.l, t: r.t - mon.rect.t, r: r.l - mon.rect.l + w, b: r.t - mon.rect.t + h };
    let gif = s.record_format == "gif";
    let folder = PathBuf::from(&s.record_folder);
    let _ = std::fs::create_dir_all(&folder);
    let base = crate::store::file_name(&s.name_pattern.replace("ScreenCut", "ScreenCut Recording"), w as u32, h as u32);
    let ext = if gif { "gif" } else { "mp4" };
    let mut path = folder.join(format!("{base}.{ext}"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{base} ({n}).{ext}"));
        n += 1;
    }
    let cfg = Cfg { mon: mon.clone(), area, path, gif, fps: if gif { 15 } else { s.record_fps }, cursor: s.record_cursor, clicks: s.record_clicks, audio: s.record_audio && !gif };
    let screen_rect = Rect { l: mon.rect.l + area.l, t: mon.rect.t + area.t, r: mon.rect.l + area.r, b: mon.rect.t + area.b };
    let (tx, rx) = channel::<Cmd>();
    let (ready_tx, ready_rx) = channel::<Result<(), String>>();
    ACTIVE.store(true, Ordering::Relaxed);
    let clicks = cfg.clicks;
    let spawned = std::thread::Builder::new().name("screencut-record".into()).spawn(move || {
        let r = unsafe { record(cfg, rx, ready_tx) };
        crate::native::post(move || finished(r));
    });
    if spawned.is_err() {
        ACTIVE.store(false, Ordering::Relaxed);
        return;
    }
    // Wait for the encoder and the capture to be up, so a failure is reported at once.
    match ready_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            log::error!("record: {e}");
            ACTIVE.store(false, Ordering::Relaxed);
            crate::toast::show(e, crate::toast::Glyph::Alert, 3200);
            return;
        }
        Err(_) => {}
    }
    if clicks {
        hook_clicks(true);
    }
    let full = screen_rect == mon.rect;
    UI.with(|u| *u.borrow_mut() = Some(Ui::new(tx, screen_rect, &mon, full, first)));
    crate::app::recording_changed(true);
    log::info!("record: started {}x{} at {:?}", w, h, screen_rect);
}

/// Stops the recording; `save` false throws it away.
pub fn stop(save: bool) {
    UI.with(|u| {
        if let Some(ui) = u.borrow_mut().as_mut() {
            let _ = ui.tx.send(Cmd::Stop { save });
            ui.stopping = true;
            ui.render();
        }
    });
}

fn toggle_pause() {
    UI.with(|u| {
        if let Some(ui) = u.borrow_mut().as_mut() {
            let now = now_ms();
            match ui.paused_at.take() {
                Some(t) => ui.paused_total += now - t,
                None => ui.paused_at = Some(now),
            }
            let _ = ui.tx.send(Cmd::Pause(ui.paused_at.is_some()));
            ui.render();
        }
    });
}

fn finished(r: Result<Option<Done>, String>) {
    hook_clicks(false);
    let ui = UI.with(|u| u.borrow_mut().take());
    ACTIVE.store(false, Ordering::Relaxed);
    crate::app::recording_changed(false);
    let Some(ui) = ui else { return };
    match r {
        Ok(Some(done)) => {
            log::info!("record: saved {} ({} ms)", done.path.display(), done.duration_ms);
            let s = crate::settings::get();
            let id = crate::store::add_video(&ui.first, ui.rect, done.path.clone(), done.duration_ms);
            if s.copy_to_clipboard {
                crate::native::copy_files(&[done.path.clone()]);
            }
            if s.show_thumbnail {
                let mut o = crate::thumb::Opts::from_settings(&s);
                o.video_ms = Some(done.duration_ms);
                crate::thumb::show(id, &ui.first, ui.rect, o);
            } else {
                crate::toast::show("Recording saved", crate::toast::Glyph::Check, 1800);
            }
            crate::app::emit_captured(id);
        }
        Ok(None) => crate::toast::show("Recording discarded", crate::toast::Glyph::Check, 1600),
        Err(e) => {
            log::error!("record: {e}");
            crate::toast::show(e, crate::toast::Glyph::Alert, 3200);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Clicks: a low-level mouse hook on the native thread, only while recording.

struct Click {
    t: i64,
    x: i32,
    y: i32,
}

static CLICKS: parking_lot::Mutex<Vec<Click>> = parking_lot::Mutex::new(Vec::new());
static HOOK: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

fn hook_clicks(on: bool) {
    unsafe {
        let old = HOOK.swap(0, Ordering::Relaxed);
        if old != 0 {
            let _ = UnhookWindowsHookEx(HHOOK(old as *mut _));
        }
        CLICKS.lock().clear();
        if on {
            let module = GetModuleHandleW(None).ok().map(|m| m.into());
            if let Ok(h) = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0) {
                HOOK.store(h.0 as isize, Ordering::Relaxed);
            }
        }
    }
}

unsafe extern "system" fn mouse_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN) {
        let m = &*(l.0 as *const MSLLHOOKSTRUCT);
        let mut c = CLICKS.lock();
        c.push(Click { t: qpc_100ns(), x: m.pt.x, y: m.pt.y });
        if c.len() > 32 {
            c.remove(0);
        }
    }
    CallNextHookEx(None, code, w, l)
}

fn qpc_100ns() -> i64 {
    static FREQ: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    let f = *FREQ.get_or_init(|| unsafe {
        let mut f = 0i64;
        let _ = QueryPerformanceFrequency(&mut f);
        f.max(1)
    });
    unsafe {
        let mut c = 0i64;
        let _ = QueryPerformanceCounter(&mut c);
        ((c as i128 * 10_000_000) / f as i128) as i64
    }
}

// ---------------------------------------------------------------------------------------------
// The recorder thread

unsafe fn record(cfg: Cfg, rx: Receiver<Cmd>, ready: Sender<Result<(), String>>) -> Result<Option<Done>, String> {
    let _ = windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED);
    let setup = || -> Result<_, String> {
        let (d3d, ctx) = device().map_err(|e| format!("No graphics device for recording ({})", e.message()))?;
        let dxgi: IDXGIDevice = d3d.cast().map_err(|e| e.message())?;
        let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi).and_then(|i| i.cast()).map_err(|e| e.message())?;
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>().map_err(|e| e.message())?;
        let item: GraphicsCaptureItem = interop.CreateForMonitor(HMONITOR(cfg.mon.hmon as *mut _)).map_err(|e| e.message())?;
        let size = item.Size().map_err(|e| e.message())?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size).map_err(|e| e.message())?;
        let (w, h) = (cfg.area.w() as u32, cfg.area.h() as u32);
        let staging = {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            };
            let mut t = None;
            d3d.CreateTexture2D(&desc, None, Some(&mut t)).map_err(|e| e.message())?;
            t.unwrap()
        };
        let audio = if cfg.audio {
            match Loopback::new() {
                Ok(a) => Some(a),
                Err(e) => {
                    log::warn!("record: no system sound ({e})");
                    None
                }
            }
        } else {
            None
        };
        let enc = if cfg.gif {
            let (ow, oh) = gif_size(w, h);
            Enc::Gif(Gif::new(&cfg.path, ow, oh)?)
        } else {
            Enc::Mp4(Mp4::new(&cfg.path, w, h, cfg.fps, audio.as_ref().map(|a| (a.rate, a.ch_out)))?)
        };
        Ok((d3d, ctx, item, pool, staging, enc, audio))
    };
    let (d3d, ctx, item, pool, staging, mut enc, mut audio) = match setup() {
        Ok(v) => v,
        Err(e) => {
            let _ = ready.send(Err(e.clone()));
            return Err(e);
        }
    };
    let _ = d3d;
    let (ftx, frx) = sync_channel::<Direct3D11CaptureFrame>(2);
    let handler = TypedEventHandler::new(move |p: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
        if let Some(p) = p.as_ref() {
            if let Ok(f) = p.TryGetNextFrame() {
                // Full: the encoder is behind, so this frame is skipped (and closed on drop).
                let _ = ftx.try_send(f);
            }
        }
        Ok(())
    });
    let session = pool.FrameArrived(&handler).and_then(|_| pool.CreateCaptureSession(&item));
    let session = match session {
        Ok(s) => s,
        Err(e) => {
            let m = format!("Recording could not start ({})", e.message());
            let _ = ready.send(Err(m.clone()));
            return Err(m);
        }
    };
    let _ = session.SetIsBorderRequired(false);
    let _ = session.SetIsCursorCaptureEnabled(cfg.cursor);
    if let Err(e) = session.StartCapture() {
        let m = format!("Recording could not start ({})", e.message());
        let _ = ready.send(Err(m.clone()));
        return Err(m);
    }
    if let Some(a) = &audio {
        let _ = a.client.Start();
    }
    let _ = ready.send(Ok(()));

    let (w, h) = (cfg.area.w() as usize, cfg.area.h() as usize);
    let interval = 10_000_000 / cfg.fps as i64;
    let t0 = qpc_100ns();
    let mut paused_at: Option<i64> = None;
    let mut paused_total: i64 = 0;
    let mut last_t: Option<i64> = None;
    let mut buf = vec![0u8; w * h * 4];
    let mut last_rings = false;
    let mut save = true;
    let scale = cfg.mon.scale;
    loop {
        let mut stop = false;
        while let Ok(c) = rx.try_recv() {
            match c {
                Cmd::Pause(on) => {
                    let now = qpc_100ns();
                    if on && paused_at.is_none() {
                        paused_at = Some(now);
                    } else if !on {
                        if let Some(p) = paused_at.take() {
                            paused_total += now - p;
                        }
                    }
                }
                Cmd::Stop { save: s } => {
                    save = s;
                    stop = true;
                }
            }
        }
        if stop {
            break;
        }
        let now_t = qpc_100ns() - t0 - paused_total;
        if let (Some(a), Enc::Mp4(m)) = (audio.as_mut(), &mut enc) {
            a.pump(m, now_t, paused_at.is_some());
        }
        let Ok(frame) = frx.recv_timeout(Duration::from_millis(if audio.is_some() { 10 } else { 30 })) else { continue };
        if paused_at.is_some() {
            continue;
        }
        let ft = frame.SystemRelativeTime().map(|t| t.Duration).unwrap_or_else(|_| qpc_100ns());
        let t = (ft - t0 - paused_total).max(0);
        if let Some(l) = last_t {
            if t - l < interval * 3 / 4 {
                continue;
            }
        }
        let Ok(src) = frame.Surface().and_then(|s| s.cast::<IDirect3DDxgiInterfaceAccess>()).and_then(|a| a.GetInterface::<ID3D11Texture2D>()) else { continue };
        let mut sd = D3D11_TEXTURE2D_DESC::default();
        src.GetDesc(&mut sd);
        if cfg.area.r as u32 > sd.Width || cfg.area.b as u32 > sd.Height {
            // The monitor changed size under the recording.
            continue;
        }
        let bx = D3D11_BOX { left: cfg.area.l as u32, top: cfg.area.t as u32, front: 0, right: cfg.area.r as u32, bottom: cfg.area.b as u32, back: 1 };
        ctx.CopySubresourceRegion(&staging, 0, 0, 0, 0, &src, 0, Some(&bx));
        drop(frame);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        if ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map)).is_err() {
            continue;
        }
        let changed = copy_if_changed(map.pData as *const u8, map.RowPitch as usize, &mut buf, w, h);
        ctx.Unmap(&staging, 0);
        // Windows sends a frame whenever anything on the monitor changes. When the recorded area
        // itself is unchanged (and no click ring is fading), the frame is skipped before it is
        // converted and encoded: the last one is simply held longer.
        let rings = cfg.clicks && clicks_live(ft);
        if !changed && last_t.is_some() && !rings && !last_rings {
            continue;
        }
        last_rings = rings;
        if rings {
            draw_clicks(&mut buf, w, h, &cfg, ft, scale);
        }
        if let Err(e) = enc.write(&buf, w, h, t) {
            log::error!("record: encode: {e}");
        }
        last_t = Some(t);
    }
    let end_t = qpc_100ns() - t0 - paused_total - paused_at.map(|p| qpc_100ns() - p).unwrap_or(0);
    let _ = session.Close();
    let _ = pool.Close();
    if let Some(a) = &audio {
        let _ = a.client.Stop();
    }
    let ok = enc.finish(end_t);
    drop(enc);
    if !cfg.gif {
        let _ = MFShutdown();
    }
    if !save {
        let _ = std::fs::remove_file(&cfg.path);
        return Ok(None);
    }
    ok?;
    if last_t.is_none() {
        let _ = std::fs::remove_file(&cfg.path);
        return Err("Nothing was recorded: the screen did not draw a frame.".into());
    }
    Ok(Some(Done { path: cfg.path, duration_ms: (end_t / 10_000).max(0) as u64 }))
}

unsafe fn device() -> windows::core::Result<(ID3D11Device, ID3D11DeviceContext)> {
    let mut d3d = None;
    let mut ctx = None;
    let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
    if D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, Default::default(), flags, None, D3D11_SDK_VERSION, Some(&mut d3d), None, Some(&mut ctx)).is_err() {
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, Default::default(), flags, None, D3D11_SDK_VERSION, Some(&mut d3d), None, Some(&mut ctx))?;
    }
    Ok((d3d.unwrap(), ctx.unwrap()))
}

/// A ring where a button went down, growing and fading over 450 ms.
/// Whether a click ring is still fading at `now`.
fn clicks_live(now: i64) -> bool {
    CLICKS.lock().iter().any(|k| now - k.t < 4_500_000)
}

/// Copies the mapped frame (`pitch` bytes a row) into `buf`, which holds the last frame, and says
/// whether anything differed. Rows are compared until one differs and only copied after it, so
/// an unchanged frame costs one compare (about 0.1 ms for 720p) and no copy, conversion or encode.
unsafe fn copy_if_changed(src: *const u8, pitch: usize, buf: &mut [u8], w: usize, h: usize) -> bool {
    let row = w * 4;
    let src_row = |y: usize| std::slice::from_raw_parts(src.add(y * pitch), row);
    let mut y = 0;
    while y < h && src_row(y) == &buf[y * row..(y + 1) * row] {
        y += 1;
    }
    let changed = y < h;
    for y in y..h {
        buf[y * row..(y + 1) * row].copy_from_slice(src_row(y));
    }
    changed
}

fn draw_clicks(buf: &mut [u8], w: usize, h: usize, cfg: &Cfg, now: i64, s: f32) {
    let mut c = CLICKS.lock();
    c.retain(|k| now - k.t < 4_500_000);
    for k in c.iter() {
        let age = ((now - k.t) as f32 / 4_500_000.0).clamp(0.0, 1.0);
        let (cx, cy) = ((k.x - cfg.mon.rect.l - cfg.area.l) as f32, (k.y - cfg.mon.rect.t - cfg.area.t) as f32);
        let r = (10.0 + 14.0 * age) * s;
        let th = 2.5 * s;
        let a = (1.0 - age) * 0.9;
        let (x0, x1) = (((cx - r - th - 2.0).floor().max(0.0)) as usize, ((cx + r + th + 2.0).ceil() as usize).min(w));
        let (y0, y1) = (((cy - r - th - 2.0).floor().max(0.0)) as usize, ((cy + r + th + 2.0).ceil() as usize).min(h));
        for y in y0..y1 {
            for x in x0..x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() - r;
                // A white ring with a dark edge either side, so it shows on any page.
                let white = (1.0 - (d.abs() - th / 2.0).clamp(0.0, 1.0)) * a;
                let dark = (1.0 - (d.abs() - th / 2.0 - 1.2).abs().clamp(0.0, 1.0)) * a * 0.45;
                let i = (y * w + x) * 4;
                for ch in 0..3 {
                    let v = buf[i + ch] as f32;
                    let v = v * (1.0 - dark);
                    buf[i + ch] = (v * (1.0 - white) + 255.0 * white).round() as u8;
                }
            }
        }
    }
}

/// The GIF's size: at most 960 wide. It rounds the way `capture::downscale` does when only the
/// width limits it, so every downscaled frame comes out exactly this size.
fn gif_size(w: u32, h: u32) -> (u32, u32) {
    let k = (960.0 / w as f64).min(1.0);
    (((w as f64 * k).round() as u32).max(2), ((h as f64 * k).round() as u32).max(2))
}

enum Enc {
    Mp4(Mp4),
    Gif(Gif),
}

impl Enc {
    fn write(&mut self, bgra: &[u8], w: usize, h: usize, t: i64) -> Result<(), String> {
        match self {
            Enc::Mp4(m) => m.write(bgra, w, h, t),
            Enc::Gif(g) => g.write(bgra, w, h, t),
        }
    }
    fn finish(&mut self, t: i64) -> Result<(), String> {
        match self {
            Enc::Mp4(m) => m.finish(t),
            Enc::Gif(g) => g.finish(t),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// MP4: Media Foundation's sink writer, H.264 (the GPU's encoder where there is one) and AAC.

struct Mp4 {
    w: IMFSinkWriter,
    video: u32,
    audio: Option<u32>,
    interval: i64,
    nv12: Vec<u8>,
    last_t: Option<i64>,
}

fn mf<T>(r: windows::core::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("The video encoder failed ({})", e.message()))
}

impl Mp4 {
    unsafe fn new(path: &std::path::Path, w: u32, h: u32, fps: u32, audio: Option<(u32, u16)>) -> Result<Mp4, String> {
        mf(MFStartup(MF_VERSION, MFSTARTUP_FULL))?;
        let mut attrs = None;
        mf(MFCreateAttributes(&mut attrs, 2))?;
        let attrs = attrs.unwrap();
        mf(attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1))?;
        mf(attrs.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1))?;
        let wp = crate::util::wide(&path.to_string_lossy());
        let writer = mf(MFCreateSinkWriterFromURL(PCWSTR(wp.as_ptr()), None, &attrs))?;
        let size = ((w as u64) << 32) | h as u64;
        let rate = ((fps as u64) << 32) | 1;
        // Screens compress well: about 0.1 bit a pixel a frame (7.5 Mbit/s for 1080p at 30).
        let bitrate = ((w as f64 * h as f64 * fps as f64 * 0.1) as u32).clamp(1_500_000, 30_000_000);
        let out = mf(MFCreateMediaType())?;
        mf(out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video))?;
        mf(out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264))?;
        mf(out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate))?;
        mf(out.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32))?;
        mf(out.SetUINT64(&MF_MT_FRAME_SIZE, size))?;
        mf(out.SetUINT64(&MF_MT_FRAME_RATE, rate))?;
        mf(out.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1))?;
        let _ = out.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
        let _ = out.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
        let mut video = 0u32;
        mf(writer.AddStream(&out).map(|i| video = i))?;
        let inp = mf(MFCreateMediaType())?;
        mf(inp.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video))?;
        mf(inp.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12))?;
        mf(inp.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32))?;
        mf(inp.SetUINT64(&MF_MT_FRAME_SIZE, size))?;
        mf(inp.SetUINT64(&MF_MT_FRAME_RATE, rate))?;
        mf(inp.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1))?;
        let _ = inp.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
        writer.SetInputMediaType(video, &inp, None).map_err(|e| {
            if w > 4096 || h > 2304 {
                "This area is larger than the video encoder accepts (4096 × 2304). Record a smaller area, or choose GIF.".to_string()
            } else {
                format!("The video encoder refused the format ({})", e.message())
            }
        })?;
        let mut audio_stream = None;
        if let Some((sr, ch)) = audio {
            let aout = mf(MFCreateMediaType())?;
            mf(aout.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio))?;
            mf(aout.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC))?;
            mf(aout.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, sr))?;
            mf(aout.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, ch as u32))?;
            mf(aout.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16))?;
            mf(aout.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 24_000))?;
            let ain = mf(MFCreateMediaType())?;
            mf(ain.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio))?;
            mf(ain.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM))?;
            mf(ain.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, sr))?;
            mf(ain.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, ch as u32))?;
            mf(ain.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16))?;
            mf(ain.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, ch as u32 * 2))?;
            mf(ain.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, sr * ch as u32 * 2))?;
            match writer.AddStream(&aout).and_then(|i| writer.SetInputMediaType(i, &ain, None).map(|_| i)) {
                Ok(i) => audio_stream = Some(i),
                Err(e) => log::warn!("record: audio stream refused ({}), recording without sound", e.message()),
            }
        }
        mf(writer.BeginWriting())?;
        Ok(Mp4 { w: writer, video, audio: audio_stream, interval: 10_000_000 / fps as i64, nv12: vec![0; (w * h * 3 / 2) as usize], last_t: None })
    }

    fn write(&mut self, bgra: &[u8], w: usize, h: usize, t: i64) -> Result<(), String> {
        bgra_to_nv12(bgra, w, h, &mut self.nv12);
        unsafe { self.sample(t) }?;
        self.last_t = Some(t);
        Ok(())
    }

    unsafe fn sample(&self, t: i64) -> Result<(), String> {
        let buf = mf(MFCreateMemoryBuffer(self.nv12.len() as u32))?;
        let mut p = std::ptr::null_mut();
        mf(buf.Lock(&mut p, None, None))?;
        std::ptr::copy_nonoverlapping(self.nv12.as_ptr(), p, self.nv12.len());
        let _ = buf.Unlock();
        mf(buf.SetCurrentLength(self.nv12.len() as u32))?;
        let s = mf(MFCreateSample())?;
        mf(s.AddBuffer(&buf))?;
        mf(s.SetSampleTime(t))?;
        mf(s.SetSampleDuration(self.interval))?;
        mf(self.w.WriteSample(self.video, &s))
    }

    unsafe fn write_audio(&self, pcm: &[i16], t: i64, dur: i64) {
        let Some(stream) = self.audio else { return };
        let bytes = std::slice::from_raw_parts(pcm.as_ptr() as *const u8, pcm.len() * 2);
        let Ok(buf) = MFCreateMemoryBuffer(bytes.len() as u32) else { return };
        let mut p = std::ptr::null_mut();
        if buf.Lock(&mut p, None, None).is_err() {
            return;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = buf.Unlock();
        let _ = buf.SetCurrentLength(bytes.len() as u32);
        if let Ok(s) = MFCreateSample() {
            let _ = s.AddBuffer(&buf);
            let _ = s.SetSampleTime(t);
            let _ = s.SetSampleDuration(dur);
            let _ = self.w.WriteSample(stream, &s);
        }
    }

    fn finish(&mut self, end: i64) -> Result<(), String> {
        unsafe {
            // A still screen sends no frames: the last one is held to the end, so the video is
            // as long as the recording.
            if let Some(l) = self.last_t {
                if end - l > self.interval {
                    let _ = self.sample(end - self.interval);
                }
            }
            mf(self.w.Finalize())
        }
    }
}

/// BGRA to NV12 (BT.709, limited range), in four bands on four threads for large areas. The
/// width and height are even (`start` makes them so).
fn bgra_to_nv12(src: &[u8], w: usize, h: usize, dst: &mut [u8]) {
    let (yp, uv) = dst.split_at_mut(w * h);
    let bands = if w * h > 1_000_000 { 4 } else { 1 };
    let rows = (h / 2).div_ceil(bands) * 2;
    if bands == 1 {
        nv12_band(src, w, yp, uv);
        return;
    }
    std::thread::scope(|sc| {
        for ((yb, uvb), sb) in yp.chunks_mut(w * rows).zip(uv.chunks_mut(w * rows / 2)).zip(src.chunks(w * 4 * rows)) {
            sc.spawn(move || nv12_band(sb, w, yb, uvb));
        }
    });
}

#[inline(always)]
fn luma(b: u8, g: u8, r: u8) -> u8 {
    (((47 * r as u32 + 157 * g as u32 + 16 * b as u32 + 128) >> 8) + 16) as u8
}

/// One band of rows, two rows at a time: each pixel is read once for its luma and its block's
/// chroma. The sums are the ones the earlier per-plane loops made, so the output is the same.
fn nv12_band(sb: &[u8], w: usize, yb: &mut [u8], uvb: &mut [u8]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 is present.
        unsafe { nv12_band_avx2(sb, w, yb, uvb) };
        return;
    }
    nv12_band_scalar(sb, w, yb, uvb, 0);
}

/// The scalar form, from pixel column `x0` on (the AVX2 form hands it the last few columns).
fn nv12_band_scalar(sb: &[u8], w: usize, yb: &mut [u8], uvb: &mut [u8], x0: usize) {
    let row = w * 4;
    for ((pair, ys), uv) in sb.chunks_exact(row * 2).zip(yb.chunks_exact_mut(w * 2)).zip(uvb.chunks_exact_mut(w)) {
        let (top, bot) = pair.split_at(row);
        let (y0, y1) = ys.split_at_mut(w);
        let mut x = x0;
        while x < w {
            let (t, b) = (&top[x * 4..x * 4 + 8], &bot[x * 4..x * 4 + 8]);
            y0[x] = luma(t[0], t[1], t[2]);
            y0[x + 1] = luma(t[4], t[5], t[6]);
            y1[x] = luma(b[0], b[1], b[2]);
            y1[x + 1] = luma(b[4], b[5], b[6]);
            let sb_ = (t[0] as i32 + t[4] as i32 + b[0] as i32 + b[4] as i32) / 4;
            let sg = (t[1] as i32 + t[5] as i32 + b[1] as i32 + b[5] as i32) / 4;
            let sr = (t[2] as i32 + t[6] as i32 + b[2] as i32 + b[6] as i32) / 4;
            uv[x] = (((-26 * sr - 87 * sg + 112 * sb_ + 128) >> 8) + 128).clamp(0, 255) as u8;
            uv[x + 1] = (((112 * sr - 102 * sg - 10 * sb_ + 128) >> 8) + 128).clamp(0, 255) as u8;
            x += 2;
        }
    }
}

/// The same arithmetic eight pixels at a time. Every intermediate fits the lanes it is in: luma
/// sums reach 56,228 (unsigned 16-bit), chroma products stay inside signed 32-bit.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn nv12_band_avx2(sb: &[u8], w: usize, yb: &mut [u8], uvb: &mut [u8]) {
    use std::arch::x86_64::*;
    let row = w * 4;
    let simd_w = w / 8 * 8;
    // Per pixel [B, G, R, A] as 16-bit lanes: madd pairs (B·16 + G·157) and (R·47 + A·0).
    let ky = _mm256_setr_epi16(16, 157, 47, 0, 16, 157, 47, 0, 16, 157, 47, 0, 16, 157, 47, 0);
    let k128 = _mm256_set1_epi32(128);
    let k16 = _mm256_set1_epi32(16);
    // Block averages [B G R A B G R A]: madd pairs give U = 112B − 87G − 26R and V = −10B − 102G + 112R.
    let kuv = _mm256_setr_epi16(112, -87, -26, 0, -10, -102, 112, 0, 112, -87, -26, 0, -10, -102, 112, 0);
    for ((pair, ys), uv) in sb.chunks_exact(row * 2).zip(yb.chunks_exact_mut(w * 2)).zip(uvb.chunks_exact_mut(w)) {
        let (top, bot) = pair.split_at(row);
        let (y0, y1) = ys.split_at_mut(w);
        let mut x = 0;
        while x < simd_w {
            let t = _mm256_loadu_si256(top.as_ptr().add(x * 4) as *const __m256i);
            let b = _mm256_loadu_si256(bot.as_ptr().add(x * 4) as *const __m256i);
            // Luma: eight pixels per row.
            for (src, dst) in [(t, y0.as_mut_ptr().add(x)), (b, y1.as_mut_ptr().add(x))] {
                let lo = _mm256_cvtepu8_epi16(_mm256_castsi256_si128(src)); // pixels 0..4
                let hi = _mm256_cvtepu8_epi16(_mm256_extracti128_si256::<1>(src)); // pixels 4..8
                let ml = _mm256_madd_epi16(lo, ky); // [bg0 r0 bg1 r1 | bg2 r2 bg3 r3]
                let mh = _mm256_madd_epi16(hi, ky); // [bg4 r4 bg5 r5 | bg6 r6 bg7 r7]
                let s = _mm256_hadd_epi32(ml, mh); // [p0 p1 p4 p5 | p2 p3 p6 p7]
                let s = _mm256_add_epi32(_mm256_srli_epi32::<8>(_mm256_add_epi32(s, k128)), k16);
                let s = _mm256_permutevar8x32_epi32(s, _mm256_setr_epi32(0, 1, 4, 5, 2, 3, 6, 7));
                let p16 = _mm256_packus_epi32(s, s); // [p0..p3 p0..p3 | p4..p7 p4..p7]
                let p8 = _mm256_packus_epi16(p16, p16);
                let v = _mm256_permutevar8x32_epi32(p8, _mm256_setr_epi32(0, 4, 0, 0, 0, 0, 0, 0));
                std::ptr::write_unaligned(dst as *mut u64, _mm_cvtsi128_si64(_mm256_castsi256_si128(v)) as u64);
            }
            // Chroma: four 2 × 2 blocks. Sum the rows as 16-bit, then the horizontal pairs.
            let tl = _mm256_cvtepu8_epi16(_mm256_castsi256_si128(t));
            let th = _mm256_cvtepu8_epi16(_mm256_extracti128_si256::<1>(t));
            let bl = _mm256_cvtepu8_epi16(_mm256_castsi256_si128(b));
            let bh = _mm256_cvtepu8_epi16(_mm256_extracti128_si256::<1>(b));
            // [B0 G0 R0 A0 B1 G1 R1 A1 | B2 .. A3] column sums, then add pixel pairs.
            let cl = _mm256_add_epi16(tl, bl);
            let ch = _mm256_add_epi16(th, bh);
            // Words 0..4 of each 128-bit lane now hold one block's [B G R A] sums (blocks 0 and 1
            // in `pl`, 2 and 3 in `ph`); the average truncates, as `/ 4` does, and is copied into
            // words 4..8 so one madd makes U's and V's partial sums side by side.
            let al = _mm256_srli_epi16::<2>(_mm256_add_epi16(cl, _mm256_srli_si256::<8>(cl)));
            let ah = _mm256_srli_epi16::<2>(_mm256_add_epi16(ch, _mm256_srli_si256::<8>(ch)));
            let al = _mm256_unpacklo_epi64(al, al);
            let ah = _mm256_unpacklo_epi64(ah, ah);
            let ml = _mm256_madd_epi16(al, kuv); // [u0 u0' v0 v0' | u1 u1' v1 v1']
            let mh = _mm256_madd_epi16(ah, kuv); // [u2 u2' v2 v2' | u3 u3' v3 v3']
            let s = _mm256_hadd_epi32(ml, mh); // [U0 V0 U2 V2 | U1 V1 U3 V3]
            let s = _mm256_add_epi32(_mm256_srai_epi32::<8>(_mm256_add_epi32(s, k128)), k128);
            let s = _mm256_permutevar8x32_epi32(s, _mm256_setr_epi32(0, 1, 4, 5, 2, 3, 6, 7));
            // The packs saturate to 0..255, which is the clamp.
            let p16 = _mm256_packus_epi32(s, s);
            let p8 = _mm256_packus_epi16(p16, p16);
            let v = _mm256_permutevar8x32_epi32(p8, _mm256_setr_epi32(0, 4, 0, 0, 0, 0, 0, 0));
            std::ptr::write_unaligned(uv.as_mut_ptr().add(x) as *mut u64, _mm_cvtsi128_si64(_mm256_castsi256_si128(v)) as u64);
            x += 8;
        }
    }
    if simd_w < w {
        nv12_band_scalar(sb, w, yb, uvb, simd_w);
    }
}

/// The conversion as it was written first, kept for the test that holds the fast forms to it.
#[cfg(test)]
fn bgra_to_nv12_reference(src: &[u8], w: usize, h: usize, dst: &mut [u8]) {
    let (yp, uv) = dst.split_at_mut(w * h);
    let bands = 1;
    let rows = (h / 2).div_ceil(bands) * 2;
    std::thread::scope(|sc| {
        for ((yb, uvb), sb) in yp.chunks_mut(w * rows).zip(uv.chunks_mut(w * rows / 2)).zip(src.chunks(w * 4 * rows)) {
            sc.spawn(move || {
                let bh = yb.len() / w;
                for y in 0..bh {
                    for x in 0..w {
                        let i = (y * w + x) * 4;
                        let (b, g, r) = (sb[i] as i32, sb[i + 1] as i32, sb[i + 2] as i32);
                        yb[y * w + x] = (((47 * r + 157 * g + 16 * b + 128) >> 8) + 16) as u8;
                    }
                }
                for y in (0..bh).step_by(2) {
                    for x in (0..w).step_by(2) {
                        let mut acc = [0i32; 3];
                        for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                            let yy = (y + dy).min(bh - 1);
                            let i = (yy * w + x + dx) * 4;
                            acc[0] += sb[i] as i32;
                            acc[1] += sb[i + 1] as i32;
                            acc[2] += sb[i + 2] as i32;
                        }
                        let (b, g, r) = (acc[0] / 4, acc[1] / 4, acc[2] / 4);
                        let o = (y / 2) * w + x;
                        uvb[o] = (((-26 * r - 87 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
                        uvb[o + 1] = (((112 * r - 102 * g - 10 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
                    }
                }
            });
        }
    });
}

// ---------------------------------------------------------------------------------------------
// What the PC plays: WASAPI loopback on the default output, as 16-bit PCM for the AAC encoder.

struct Loopback {
    client: IAudioClient,
    cap: IAudioCaptureClient,
    rate: u32,
    ch_in: u16,
    ch_out: u16,
    float: bool,
    bits: u16,
    /// Frames written so far: the audio's own clock.
    written: u64,
    pcm: Vec<i16>,
}

impl Loopback {
    unsafe fn new() -> Result<Loopback, String> {
        let e = |x: windows::core::Error| x.message().to_string();
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(e)?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).map_err(e)?;
        let client: IAudioClient = dev.Activate(CLSCTX_ALL, None).map_err(e)?;
        let fmt = client.GetMixFormat().map_err(e)?;
        let f = *fmt;
        let tag = f.wFormatTag as u32;
        let float = tag == 3 || (tag == 0xFFFE && {
            let ext = &*(fmt as *const WAVEFORMATEXTENSIBLE);
            let sub = ext.SubFormat;
            // KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
            sub == windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71)
        });
        let (rate, ch_in, bits) = (f.nSamplesPerSec, f.nChannels, f.wBitsPerSample);
        let r = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 10_000_000, 0, fmt, None);
        CoTaskMemFree(Some(fmt as _));
        r.map_err(e)?;
        if !(float && bits == 32) && bits != 16 {
            return Err(format!("unsupported mix format ({bits}-bit)"));
        }
        if rate != 44_100 && rate != 48_000 {
            return Err(format!("unsupported sample rate ({rate} Hz)"));
        }
        let cap: IAudioCaptureClient = client.GetService().map_err(e)?;
        Ok(Loopback { client, cap, rate, ch_in, ch_out: ch_in.min(2), float, bits, written: 0, pcm: Vec::new() })
    }

    /// Moves what has arrived into the file; fills silence when nothing plays (loopback sends
    /// nothing then), so sound stays in step with the picture.
    unsafe fn pump(&mut self, m: &Mp4, now_t: i64, paused: bool) {
        loop {
            let Ok(n) = self.cap.GetNextPacketSize() else { return };
            if n == 0 {
                break;
            }
            let mut data = std::ptr::null_mut();
            let mut frames = 0u32;
            let mut flags = 0u32;
            if self.cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None).is_err() {
                return;
            }
            if !paused {
                let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                self.pcm.clear();
                for f in 0..frames as usize {
                    for c in 0..self.ch_out as usize {
                        let v = if silent {
                            0
                        } else if self.float {
                            let p = data as *const f32;
                            (*p.add(f * self.ch_in as usize + c) * 32767.0).clamp(-32768.0, 32767.0) as i16
                        } else {
                            *(data as *const i16).add(f * self.ch_in as usize + c)
                        };
                        self.pcm.push(v);
                    }
                }
                self.emit(m, frames);
            }
            let _ = self.cap.ReleaseBuffer(frames);
        }
        if paused {
            return;
        }
        let expected = (now_t.max(0) as u64 * self.rate as u64) / 10_000_000;
        let slack = self.rate as u64 / 10;
        if expected > self.written + slack {
            let frames = (expected - self.written - self.rate as u64 / 50) as u32;
            self.pcm.clear();
            self.pcm.resize(frames as usize * self.ch_out as usize, 0);
            self.emit(m, frames);
        }
        let _ = self.bits;
    }

    unsafe fn emit(&mut self, m: &Mp4, frames: u32) {
        let t = (self.written as i64 * 10_000_000) / self.rate as i64;
        let dur = (frames as i64 * 10_000_000) / self.rate as i64;
        m.write_audio(&self.pcm, t, dur);
        self.written += frames as u64;
    }
}

// ---------------------------------------------------------------------------------------------
// GIF: WIC's encoder, a palette per frame, looping forever, 15 frames a second at most 960 wide.

struct Gif {
    factory: IWICImagingFactory,
    enc: IWICBitmapEncoder,
    _stream: IWICStream,
    w: u32,
    h: u32,
    /// The frame waiting for its delay (known once the next one arrives).
    pending: Option<(Vec<u8>, i64)>,
}

fn wic<T>(r: windows::core::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("The GIF encoder failed ({})", e.message()))
}

impl Gif {
    unsafe fn new(path: &std::path::Path, w: u32, h: u32) -> Result<Gif, String> {
        let factory: IWICImagingFactory = wic(CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER))?;
        let stream = wic(factory.CreateStream())?;
        let wp = crate::util::wide(&path.to_string_lossy());
        wic(stream.InitializeFromFilename(PCWSTR(wp.as_ptr()), GENERIC_WRITE.0))?;
        let enc = wic(factory.CreateEncoder(&GUID_ContainerFormatGif, std::ptr::null()))?;
        wic(enc.Initialize(&stream, WICBitmapEncoderNoCache))?;
        // Loop forever: the NETSCAPE2.0 application extension.
        if let Ok(q) = enc.GetMetadataQueryWriter() {
            let app = b"NETSCAPE2.0";
            let data = [3u8, 1, 0, 0, 0];
            if let Ok(mut v) = InitPropVariantFromBuffer(app.as_ptr() as _, app.len() as u32) {
                let _ = q.SetMetadataByName(w!("/appext/application"), &v);
                let _ = PropVariantClear(&mut v);
            }
            if let Ok(mut v) = InitPropVariantFromBuffer(data.as_ptr() as _, data.len() as u32) {
                let _ = q.SetMetadataByName(w!("/appext/data"), &v);
                let _ = PropVariantClear(&mut v);
            }
        }
        Ok(Gif { factory, enc, _stream: stream, w, h, pending: None })
    }

    fn write(&mut self, bgra: &[u8], w: usize, h: usize, t: i64) -> Result<(), String> {
        let small = if (w as u32, h as u32) == (self.w, self.h) {
            Image { w: w as u32, h: h as u32, px: bgra.to_vec() }
        } else {
            capture::downscale_slice(bgra, w as u32, h as u32, self.w, u32::MAX)
        };
        // A frame of another size would leave WIC's encoder half-written and refuse every later
        // frame, so it is turned away before the encoder sees it.
        if (small.w, small.h) != (self.w, self.h) {
            return Err(format!("The GIF frame is {} × {}, not {} × {}", small.w, small.h, self.w, self.h));
        }
        if let Some((px, pt)) = self.pending.take() {
            unsafe { self.frame(&px, t - pt) }?;
        }
        self.pending = Some((small.px, t));
        Ok(())
    }

    unsafe fn frame(&self, px: &[u8], dur: i64) -> Result<(), String> {
        let mut frame = None;
        let mut props = None;
        wic(self.enc.CreateNewFrame(&mut frame, &mut props))?;
        let frame = frame.unwrap();
        wic(frame.Initialize(props.as_ref()))?;
        wic(frame.SetSize(self.w, self.h))?;
        let mut fmt = GUID_WICPixelFormat8bppIndexed;
        wic(frame.SetPixelFormat(&mut fmt))?;
        let src = wic(self.factory.CreateBitmapFromMemory(self.w, self.h, &GUID_WICPixelFormat32bppBGRA, self.w * 4, px))?;
        let pal = wic(self.factory.CreatePalette())?;
        wic(pal.InitializeFromBitmap(&src, 256, false))?;
        wic(frame.SetPalette(&pal))?;
        let conv = wic(self.factory.CreateFormatConverter())?;
        wic(conv.Initialize(&src, &GUID_WICPixelFormat8bppIndexed, WICBitmapDitherTypeNone, &pal, 0.0, WICBitmapPaletteTypeCustom))?;
        if let Ok(q) = frame.GetMetadataQueryWriter() {
            // Hundredths of a second; browsers treat under 2 as 10, so never less than 2.
            let cs = ((dur + 50_000) / 100_000).clamp(2, 65535) as u16;
            let mut v = PROPVARIANT::default();
            {
                let inner = &mut *v.Anonymous.Anonymous;
                inner.vt = VT_UI2;
                inner.Anonymous.uiVal = cs;
            }
            let _ = q.SetMetadataByName(w!("/grctlext/Delay"), &v);
        }
        wic(frame.WriteSource(&conv, std::ptr::null()))?;
        wic(frame.Commit())
    }

    fn finish(&mut self, end: i64) -> Result<(), String> {
        unsafe {
            if let Some((px, pt)) = self.pending.take() {
                self.frame(&px, (end - pt).max(660_000))?;
            }
            wic(self.enc.Commit())
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The control bar and the frame round the area (native thread). Neither appears in the video.

struct Ui {
    tx: Sender<Cmd>,
    rect: Rect,
    first: Image,
    bar: HWND,
    edges: Vec<HWND>,
    s: f32,
    t0: f64,
    paused_at: Option<f64>,
    paused_total: f64,
    stopping: bool,
    hot: Hot,
    rt: Option<ID2D1DCRenderTarget>,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    dw: i32,
    dh: i32,
    bx: i32,
    by: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Hot {
    None,
    Pause,
    Stop,
    Discard,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
}

const BAR_H: f32 = 44.0;
const BAR_W: f32 = 264.0;
const M: f32 = 20.0;

impl Ui {
    fn new(tx: Sender<Cmd>, rect: Rect, mon: &Monitor, full: bool, first: Image) -> Ui {
        let s = mon.scale;
        let (bw, bh) = (BAR_W * s, BAR_H * s);
        let m = (M * s).round();
        let cx = (rect.l + rect.r) as f32 / 2.0;
        // Under the area when there is room, else inside its foot (it is left out of the video).
        let below = rect.b as f32 + 12.0 * s;
        let by = if !full && below + bh < mon.work.b as f32 - 8.0 * s { below } else { (rect.b.min(mon.work.b)) as f32 - 16.0 * s - bh };
        let bx = (cx - bw / 2.0).clamp(mon.rect.l as f32 + 8.0 * s, mon.rect.r as f32 - bw - 8.0 * s);
        let (dw, dh) = ((bw + 2.0 * m) as i32, (bh + 2.0 * m) as i32);
        let mut ui = Ui {
            tx,
            rect,
            first,
            bar: HWND::default(),
            edges: Vec::new(),
            s,
            t0: now_ms(),
            paused_at: None,
            paused_total: 0.0,
            stopping: false,
            hot: Hot::None,
            rt: None,
            dc: HDC::default(),
            dib: HBITMAP::default(),
            old: HGDIOBJ::default(),
            dw,
            dh,
            bx: (bx - m).round() as i32,
            by: (by - m).round() as i32,
        };
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            static mut REGISTERED: bool = false;
            if !REGISTERED {
                let wc = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(bar_proc), hInstance: hinst.into(), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: w!("ScreenCutRecordBar"), ..Default::default() };
                RegisterClassExW(&wc);
                let we = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(edge_proc), hInstance: hinst.into(), hbrBackground: CreateSolidBrush(COLORREF(0x00FFA7B4)), lpszClassName: w!("ScreenCutRecordEdge"), ..Default::default() };
                RegisterClassExW(&we);
                REGISTERED = true;
            }
            if !full {
                // The frame: four 2px strips just outside the area in the main colour (recording
                // is live), click-through.
                let t = (2.0 * s).round() as i32;
                for (x, y, w, h) in [(rect.l - t, rect.t - t, rect.w() + 2 * t, t), (rect.l - t, rect.b, rect.w() + 2 * t, t), (rect.l - t, rect.t, t, rect.h()), (rect.r, rect.t, t, rect.h())] {
                    if let Ok(e) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, w!("ScreenCutRecordEdge"), w!(""), WS_POPUP, x, y, w, h, None, None, Some(hinst.into()), None) {
                        let _ = SetLayeredWindowAttributes(e, COLORREF(0), 230, LWA_ALPHA);
                        if std::env::var_os("SCREENCUT_SHOW_IN_CAPTURE").is_none() {
                            let _ = SetWindowDisplayAffinity(e, WDA_EXCLUDEFROMCAPTURE);
                        }
                        let _ = ShowWindow(e, SW_SHOWNOACTIVATE);
                        ui.edges.push(e);
                    }
                }
            }
            if let Ok(b) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, w!("ScreenCutRecordBar"), w!("ScreenCut recording"), WS_POPUP, ui.bx, ui.by, dw, dh, None, None, Some(hinst.into()), None) {
                // Kept out of the recording (SCREENCUT_SHOW_IN_CAPTURE=1 lets tests photograph it).
                if std::env::var_os("SCREENCUT_SHOW_IN_CAPTURE").is_none() {
                    let _ = SetWindowDisplayAffinity(b, WDA_EXCLUDEFROMCAPTURE);
                }
                ui.bar = b;
                let dc = CreateCompatibleDC(None);
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: dw, biHeight: -dh, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                    ..Default::default()
                };
                let mut bits = std::ptr::null_mut();
                let dib = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap_or_default();
                let old = SelectObject(dc, dib.into());
                (ui.dc, ui.dib, ui.old) = (dc, dib, old);
                ui.rt = gfx::with(|g| {
                    let props = D2D1_RENDER_TARGET_PROPERTIES {
                        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        ..Default::default()
                    };
                    g.d2d.CreateDCRenderTarget(&props).ok()
                });
                ui.render();
                let _ = ShowWindow(b, SW_SHOWNOACTIVATE);
                // The elapsed time ticks twice a second; nothing else runs.
                let _ = SetTimer(Some(b), 1, 500, None);
            }
        }
        ui
    }

    fn zones(&self) -> [(Hot, D2D_RECT_F); 3] {
        let s = self.s;
        let m = (M * s).round();
        let (bw, bh) = (BAR_W * s, BAR_H * s);
        let (r, t) = (m + bw - 8.0 * s, m + (bh - 28.0 * s) / 2.0);
        let b = t + 28.0 * s;
        let discard = rectf(r - 28.0 * s, t, r, b);
        let stop = rectf(discard.left - 6.0 * s - 76.0 * s, t, discard.left - 6.0 * s, b);
        let pause = rectf(stop.left - 6.0 * s - 28.0 * s, t, stop.left - 6.0 * s, b);
        [(Hot::Pause, pause), (Hot::Stop, stop), (Hot::Discard, discard)]
    }

    fn hit(&self, x: i32, y: i32) -> Hot {
        let (x, y) = (x as f32, y as f32);
        self.zones().iter().find(|(_, z)| x >= z.left && x <= z.right && y >= z.top && y <= z.bottom).map(|(h, _)| *h).unwrap_or(Hot::None)
    }

    fn elapsed(&self) -> f64 {
        let now = now_ms();
        now - self.t0 - self.paused_total - self.paused_at.map(|p| now - p).unwrap_or(0.0)
    }

    fn render(&mut self) {
        let Some(rt) = self.rt.clone() else { return };
        let s = self.s;
        let m = (M * s).round();
        let (bw, bh) = (BAR_W * s, BAR_H * s);
        unsafe {
            let r = RECT { left: 0, top: 0, right: self.dw, bottom: self.dh };
            if rt.BindDC(self.dc, &r).is_err() {
                return;
            }
            let rt0: ID2D1RenderTarget = rt.cast().unwrap();
            rt0.BeginDraw();
            rt0.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            let rad = 12.0 * s;
            let b = gfx::brush(&rt0, hex(0, 0.0));
            gfx::soft_shadow_with(&rt0, &b, rectf(m, m, m + bw, m + bh), rad, 16.0 * s, 6.0 * s, 0.9);
            b.SetColor(&hex(gfx::BG_MENU, 1.0));
            rt0.FillRoundedRectangle(&rrect(m, m, m + bw, m + bh, rad), &b);
            b.SetColor(&hex(0xffffff, 0.12));
            rt0.DrawRoundedRectangle(&rrect(m + 0.5, m + 0.5, m + bw - 0.5, m + bh - 0.5, rad), &b, 1.0, None);
            b.SetColor(&hex(0xffffff, 0.06));
            rt0.DrawLine(gfx::pt(m + rad, m + 1.5), gfx::pt(m + bw - rad, m + 1.5), &b, 1.0, None);
            // Live: a soft square in the main colour (amber while paused), then the time.
            let paused = self.paused_at.is_some();
            b.SetColor(&hex(if paused { 0xf0b44c } else { gfx::LIVE_2 }, 1.0));
            let (lx, ly) = (m + 14.0 * s, m + bh / 2.0 - 4.0 * s);
            rt0.FillRoundedRectangle(&rrect(lx, ly, lx + 8.0 * s, ly + 8.0 * s, 2.0 * s), &b);
            let fmt = gfx::with(|g| g.text(13.0 * s, 600));
            let label = if self.stopping { "Saving…".to_string() } else { crate::thumb::duration_label(self.elapsed().max(0.0) as u64) };
            let (lay, _, lh) = gfx::with(|g| g.layout(&label, &fmt));
            b.SetColor(&hex(gfx::TEXT, 1.0));
            rt0.DrawTextLayout(gfx::pt(lx + 8.0 * s + 9.0 * s, m + (bh - lh) / 2.0), &lay, &b, D2D1_DRAW_TEXT_OPTIONS_NONE);
            if paused && !self.stopping {
                let fmt2 = gfx::with(|g| g.text(12.0 * s, 500));
                let (l2, _, h2) = gfx::with(|g| g.layout("Paused", &fmt2));
                b.SetColor(&hex(gfx::TEXT_2, 1.0));
                rt0.DrawTextLayout(gfx::pt(lx + 66.0 * s, m + (bh - h2) / 2.0), &l2, &b, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
            for (hot, z) in self.zones() {
                let on = self.hot == hot && !self.stopping;
                let r5 = 7.0 * s;
                if hot == Hot::Stop {
                    // The primary action: the pearl cap with a stop square and "Stop".
                    b.SetColor(&hex(if on { 0xffffff } else { gfx::PRIMARY }, if self.stopping { 0.5 } else { 1.0 }));
                    rt0.FillRoundedRectangle(&rrect(z.left, z.top, z.right, z.bottom, r5), &b);
                    b.SetColor(&hex(gfx::TEXT_INV, 1.0));
                    let sq = 9.0 * s;
                    let fmt3 = gfx::with(|g| g.text(12.5 * s, 600));
                    let (l3, w3, h3) = gfx::with(|g| g.layout("Stop", &fmt3));
                    let x0 = (z.left + z.right - (sq + 7.0 * s + w3)) / 2.0;
                    let yc = (z.top + z.bottom) / 2.0;
                    rt0.FillRoundedRectangle(&rrect(x0, yc - sq / 2.0, x0 + sq, yc + sq / 2.0, 2.0 * s), &b);
                    rt0.DrawTextLayout(gfx::pt(x0 + sq + 7.0 * s, yc - h3 / 2.0), &l3, &b, D2D1_DRAW_TEXT_OPTIONS_NONE);
                } else {
                    b.SetColor(&hex(if on { gfx::BG_PRESSED } else { 0x1c1c21 }, 1.0));
                    rt0.FillRoundedRectangle(&rrect(z.left, z.top, z.right, z.bottom, r5), &b);
                    b.SetColor(&hex(0xffffff, if on { 0.2 } else { 0.1 }));
                    rt0.DrawRoundedRectangle(&rrect(z.left + 0.5, z.top + 0.5, z.right - 0.5, z.bottom - 0.5, r5), &b, 1.0, None);
                    let isz = 14.0 * s;
                    let k = isz / 20.0;
                    let (ix, iy) = ((z.left + z.right - isz) / 2.0, (z.top + z.bottom - isz) / 2.0);
                    b.SetColor(&hex(gfx::TEXT, 1.0));
                    if hot == Hot::Pause && !paused {
                        for x in [7.0, 13.0] {
                            rt0.FillRoundedRectangle(&rrect(ix + (x - 1.6) * k, iy + 4.5 * k, ix + (x + 1.6) * k, iy + 15.5 * k, 1.0 * k), &b);
                        }
                    } else if hot == Hot::Pause {
                        let geo = gfx::svg("M6.5 4.75v10.5a.6.6 0 0 0 .9.52l8.6-5.25a.6.6 0 0 0 0-1.04L7.4 4.23a.6.6 0 0 0-.9.52Z", k, ix, iy, true);
                        rt0.FillGeometry(&geo, &b, None);
                    } else {
                        // Discard: a bin, not a ×, which on Windows reads as closing the bar.
                        let geo = gfx::svg("M4 6h12M8 6V4.5h4V6M5.6 6l.75 9.6a1 1 0 0 0 1 .9h5.3a1 1 0 0 0 1-.9L14.4 6M8.6 9v4.5M11.4 9v4.5", k, ix, iy, false);
                        rt0.DrawGeometry(&geo, &b, 1.5 * k, &gfx::stroke_style());
                    }
                }
            }
            let _ = rt0.EndDraw(None, None);
            let size = SIZE { cx: self.dw, cy: self.dh };
            let pos = POINT { x: self.bx, y: self.by };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.bar, None, Some(&pos), Some(&size), Some(self.dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
        }
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.is_invalid() {
                SelectObject(self.dc, self.old);
                let _ = DeleteObject(self.dib.into());
                let _ = DeleteDC(self.dc);
            }
            if !self.bar.is_invalid() {
                let _ = DestroyWindow(self.bar);
            }
            for e in &self.edges {
                let _ = DestroyWindow(*e);
            }
        }
    }
}

unsafe extern "system" fn edge_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn bar_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let pt = || ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32);
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_NCHITTEST => {
            let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
            let _ = ScreenToClient(hwnd, &mut p);
            let inside = UI.with(|u| {
                u.borrow().as_ref().map(|ui| {
                    let m = (M * ui.s).round() as i32;
                    p.x >= m && p.y >= m && p.x <= ui.dw - m && p.y <= ui.dh - m
                })
            });
            LRESULT(if inside == Some(true) { HTCLIENT as isize } else { HTTRANSPARENT as isize })
        }
        WM_MOUSEMOVE => {
            let (x, y) = pt();
            UI.with(|u| {
                if let Some(ui) = u.borrow_mut().as_mut() {
                    let h = ui.hit(x, y);
                    if h != ui.hot {
                        ui.hot = h;
                        ui.render();
                    }
                }
            });
            let mut tme = windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT>() as u32,
                dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::TrackMouseEvent(&mut tme);
            LRESULT(0)
        }
        windows::Win32::UI::Controls::WM_MOUSELEAVE => {
            UI.with(|u| {
                if let Some(ui) = u.borrow_mut().as_mut() {
                    ui.hot = Hot::None;
                    ui.render();
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (x, y) = pt();
            let (h, stopping) = UI.with(|u| u.borrow().as_ref().map(|ui| (ui.hit(x, y), ui.stopping))).unwrap_or((Hot::None, true));
            if !stopping {
                match h {
                    Hot::Pause => toggle_pause(),
                    Hot::Stop => stop(true),
                    Hot::Discard => stop(false),
                    Hot::None => {}
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            UI.with(|u| {
                if let Some(ui) = u.borrow_mut().as_mut() {
                    ui.render();
                }
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_if_changed_tells_frames_apart() {
        // A mapped texture's rows are padded: 64 bytes a row here for a 10-pixel-wide area.
        let (w, h, pitch) = (10usize, 3usize, 64usize);
        let mut src = vec![7u8; pitch * h];
        let mut buf = vec![0u8; w * h * 4];
        let tight = |s: &[u8]| (0..h).flat_map(|y| s[y * pitch..y * pitch + w * 4].to_vec()).collect::<Vec<u8>>();
        assert!(unsafe { copy_if_changed(src.as_ptr(), pitch, &mut buf, w, h) }, "the first frame differs from the empty buffer");
        assert_eq!(buf, tight(&src));
        assert!(!unsafe { copy_if_changed(src.as_ptr(), pitch, &mut buf, w, h) }, "the same frame again");
        src[pitch * 2 + w * 4 - 1] = 8;
        assert!(unsafe { copy_if_changed(src.as_ptr(), pitch, &mut buf, w, h) }, "the last byte of the last row");
        assert_eq!(buf, tight(&src));
        src[w * 4] = 9; // padding past the row: not part of the frame
        assert!(!unsafe { copy_if_changed(src.as_ptr(), pitch, &mut buf, w, h) }, "padding is ignored");
        src[0] = 1;
        assert!(unsafe { copy_if_changed(src.as_ptr(), pitch, &mut buf, w, h) }, "the first byte");
        assert_eq!(buf, tight(&src), "rows after the first change are copied too");
    }

    #[test]
    fn nv12_matches_the_reference() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        // Widths that are and are not multiples of eight, and one large enough for four bands.
        for (w, h) in [(2usize, 2usize), (10, 4), (16, 2), (1238, 634), (1280, 720), (1442, 720)] {
            for fill in 0..3 {
                let src: Vec<u8> = (0..w * h * 4)
                    .map(|_| match fill {
                        0 => next() as u8,
                        1 => if next() & 1 == 0 { 0 } else { 255 },
                        _ => (next() % 3) as u8 * 127,
                    })
                    .collect();
                let mut fast = vec![0u8; w * h * 3 / 2];
                let mut slow = vec![1u8; w * h * 3 / 2];
                bgra_to_nv12(&src, w, h, &mut fast);
                bgra_to_nv12_reference(&src, w, h, &mut slow);
                assert!(fast == slow, "{w} × {h}, fill {fill}: the fast conversion differs");
                let mut scalar = vec![2u8; w * h * 3 / 2];
                let (yp, uv) = scalar.split_at_mut(w * h);
                nv12_band_scalar(&src, w, yp, uv, 0);
                assert!(scalar == slow, "{w} × {h}, fill {fill}: the scalar conversion differs");
            }
        }
    }

    #[test]
    fn nv12_of_white_and_black() {
        let (w, h) = (4, 2);
        let mut src = vec![255u8; w * h * 4];
        for p in src[..w * 4].chunks_exact_mut(4) {
            p[0] = 0;
            p[1] = 0;
            p[2] = 0;
        }
        let mut dst = vec![0u8; w * h * 3 / 2];
        bgra_to_nv12(&src, w, h, &mut dst);
        assert_eq!(dst[0], 16, "black is 16 in limited range");
        assert!((234..=236).contains(&dst[w]), "white is 235, got {}", dst[w]);
        assert!((126..=130).contains(&dst[w * h]), "grey has neutral chroma");
    }
    /// Timings of the per-frame work for a 1280 × 720 area: `cargo test --release bench_ -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn bench_frame_work() {
        let (w, h) = (1280usize, 720usize);
        let a: Vec<u8> = (0..w * h * 4).map(|i| (i * 2654435761usize >> 13) as u8).collect();
        let mut b = a.clone();
        let mut nv = vec![0u8; w * h * 3 / 2];
        let n = 200;
        let time = |name: &str, f: &mut dyn FnMut()| {
            f();
            let t = std::time::Instant::now();
            for _ in 0..n {
                f();
            }
            println!("{name}: {:.3} ms", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
        };
        time("copy rows", &mut || b.copy_from_slice(std::hint::black_box(&a)));
        time("copy_if_changed, unchanged", &mut || {
            std::hint::black_box(unsafe { copy_if_changed(std::hint::black_box(a.as_ptr()), w * 4, &mut b, w, h) });
        });
        time("bgra_to_nv12", &mut || bgra_to_nv12(std::hint::black_box(&a), w, h, &mut nv));
        time("bgra_to_nv12_reference", &mut || bgra_to_nv12_reference(std::hint::black_box(&a), w, h, &mut nv));
    }

    #[test]
    fn gif_fits_960() {
        assert_eq!(gif_size(1920, 1080), (960, 540));
        assert_eq!(gif_size(400, 300), (400, 300));
    }
    #[test]
    fn gif_encodes_frames() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        // 1240 × 634 is the area the trailer recorded: it downscales to 960 × 491.
        let path = std::env::temp_dir().join(format!("screencut-gif-test-{}.gif", std::process::id()));
        let (w, h) = (1240usize, 634usize);
        let (ow, oh) = gif_size(w as u32, h as u32);
        assert_eq!((ow, oh), (960, 491));
        let mut g = unsafe { Gif::new(&path, ow, oh) }.expect("new");
        for i in 0..3u8 {
            let px: Vec<u8> = (0..w * h).flat_map(|k| [i * 60, (k % 256) as u8, 128, 255]).collect();
            g.write(&px, w, h, i as i64 * 700_000).expect("write");
        }
        g.finish(2_100_000).expect("finish");
        drop(g);
        let bytes = std::fs::read(&path).expect("read");
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"GIF89a"), "a GIF header");
        assert!(bytes.windows(11).any(|x| x == b"NETSCAPE2.0"), "loops");
        assert_eq!(bytes.windows(3).filter(|x| x == &[0x21, 0xF9, 0x04]).count(), 3, "three frames with delays");
    }
}
