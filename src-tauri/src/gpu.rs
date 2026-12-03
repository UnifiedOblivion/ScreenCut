//! The GPU, borrowed only while capturing. One Direct3D 11 device serves Windows.Graphics.Capture
//! (which returns the desktop before the display's colour transform, so Night light and colour
//! profiles never tint a screenshot), the overlay's swap chain and Direct2D. A resident device
//! costs about 50 MB on the machine this was measured on, so it is created when a shortcut fires,
//! kept warm for repeat captures, and dropped WARM_MS after the last one.

use crate::capture::{Frame, Monitor, Rect};
use crate::util::now_ms;
use std::cell::RefCell;
use std::time::Duration;
use windows::core::Interface;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;

pub const WARM_MS: u32 = 20_000;

#[derive(Clone)]
pub struct Gpu {
    pub d3d: ID3D11Device,
    pub ctx: ID3D11DeviceContext,
    winrt: IDirect3DDevice,
    pub dc: ID2D1DeviceContext,
    pub factory: IDXGIFactory2,
}

thread_local! {
    static GPU: RefCell<Option<Gpu>> = const { RefCell::new(None) };
}

/// The device, created if it is not warm. Call on the native thread.
pub fn get() -> windows::core::Result<Gpu> {
    if let Some(g) = GPU.with(|g| g.borrow().clone()) {
        return Ok(g);
    }
    let t = now_ms();
    let g = unsafe { create()? };
    log::info!("gpu: device created in {:.1} ms", now_ms() - t);
    GPU.with(|c| *c.borrow_mut() = Some(g.clone()));
    Ok(g)
}

/// Drops the device (called once the warm period has passed with nothing open).
pub fn release() {
    if let Some(g) = GPU.with(|g| g.borrow_mut().take()) {
        unsafe {
            g.dc.SetTarget(None);
            // Deferred destruction otherwise keeps freed resources until the next flush.
            g.ctx.ClearState();
            g.ctx.Flush();
        }
        drop(g);
        log::info!("gpu: device released");
    }
}

unsafe fn create() -> windows::core::Result<Gpu> {
    let mut d3d = None;
    let mut ctx = None;
    let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
    // WARP (the software rasteriser) keeps capture working on a machine without a usable GPU.
    if D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, Default::default(), flags, None, D3D11_SDK_VERSION, Some(&mut d3d), None, Some(&mut ctx)).is_err() {
        log::warn!("gpu: no hardware device, using WARP");
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, Default::default(), flags, None, D3D11_SDK_VERSION, Some(&mut d3d), None, Some(&mut ctx))?;
    }
    let d3d = d3d.unwrap();
    let ctx = ctx.unwrap();
    let dxgi: IDXGIDevice = d3d.cast()?;
    // One queued frame: the overlay follows the pointer with the least lag.
    if let Ok(d1) = dxgi.cast::<IDXGIDevice1>() {
        let _ = d1.SetMaximumFrameLatency(1);
    }
    let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
    let d2d = crate::gfx::with(|g| g.d2d.CreateDevice(&dxgi))?;
    let dc = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
    let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
    Ok(Gpu { d3d, ctx, winrt, dc, factory })
}

/// The whole desktop as one GPU texture plus its CPU copy (for crops and the loupe's colour).
pub struct Grab {
    pub tex: ID3D11Texture2D,
    pub frame: Frame,
}

/// Captures every monitor with Windows.Graphics.Capture and composes them into one texture laid
/// out like the virtual desktop.
pub fn grab(g: &Gpu, mons: &[Monitor], virt: Rect) -> windows::core::Result<Grab> {
    unsafe {
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let (tx, rx) = std::sync::mpsc::channel::<(usize, Direct3D11CaptureFrame)>();
        let mut live = Vec::new();
        for (i, m) in mons.iter().enumerate() {
            let item: GraphicsCaptureItem = interop.CreateForMonitor(HMONITOR(m.hmon as *mut _))?;
            let size = item.Size()?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&g.winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 1, size)?;
            let tx = tx.clone();
            pool.FrameArrived(&TypedEventHandler::new(move |p: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
                if let Some(p) = p.as_ref() {
                    if let Ok(f) = p.TryGetNextFrame() {
                        let _ = tx.send((i, f));
                    }
                }
                Ok(())
            }))?;
            let session = pool.CreateCaptureSession(&item)?;
            // No yellow frame around the screen, and no pointer in the picture.
            let _ = session.SetIsBorderRequired(false);
            let _ = session.SetIsCursorCaptureEnabled(false);
            session.StartCapture()?;
            live.push((pool, session));
        }
        drop(tx);
        let desc = D3D11_TEXTURE2D_DESC {
            Width: virt.w() as u32,
            Height: virt.h() as u32,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let mut tex = None;
        g.d3d.CreateTexture2D(&desc, None, Some(&mut tex))?;
        let tex = tex.unwrap();
        let mut got = vec![false; mons.len()];
        let deadline = now_ms() + 800.0;
        while got.iter().any(|g| !g) {
            let left = (deadline - now_ms()).max(0.0);
            let Ok((i, f)) = rx.recv_timeout(Duration::from_millis(left as u64)) else { break };
            if got[i] {
                continue;
            }
            let src: ID3D11Texture2D = f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
            let mut sd = D3D11_TEXTURE2D_DESC::default();
            src.GetDesc(&mut sd);
            let m = &mons[i];
            let bx = D3D11_BOX { left: 0, top: 0, front: 0, right: sd.Width.min(m.rect.w() as u32), bottom: sd.Height.min(m.rect.h() as u32), back: 1 };
            g.ctx.CopySubresourceRegion(&tex, 0, (m.rect.l - virt.l) as u32, (m.rect.t - virt.t) as u32, 0, &src, 0, Some(&bx));
            got[i] = true;
            let _ = f.Close();
        }
        for (pool, session) in live {
            let _ = session.Close();
            let _ = pool.Close();
        }
        if got.iter().any(|g| !g) {
            return Err(windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL));
        }
        let frame = read_back(g, &tex, virt)?;
        Ok(Grab { tex, frame })
    }
}

unsafe fn read_back(g: &Gpu, tex: &ID3D11Texture2D, virt: Rect) -> windows::core::Result<Frame> {
    let mut d = D3D11_TEXTURE2D_DESC::default();
    tex.GetDesc(&mut d);
    let st = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0, ..d };
    let mut staging = None;
    g.d3d.CreateTexture2D(&st, None, Some(&mut staging))?;
    let staging = staging.unwrap();
    g.ctx.CopyResource(&staging, tex);
    let mut map = D3D11_MAPPED_SUBRESOURCE::default();
    g.ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
    let (w, h) = (d.Width as usize, d.Height as usize);
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        let src = std::slice::from_raw_parts((map.pData as *const u8).add(y * map.RowPitch as usize), w * 4);
        px[y * w * 4..(y + 1) * w * 4].copy_from_slice(src);
    }
    g.ctx.Unmap(&staging, 0);
    Ok(Frame::from_pixels(virt.l, virt.t, w as i32, h as i32, px))
}
