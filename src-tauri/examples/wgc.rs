//! Probe: grabs the monitor under (X, Y) with Windows.Graphics.Capture and prints the time to the
//! first frame and the colour of the pixel at (X, Y), to compare with BitBlt (see dupl.rs).
//! Usage: cargo run --release --example wgc -- X Y
use std::time::Instant;
use windows::core::Interface;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST};
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::HiDpi::*;

fn main() -> windows::core::Result<()> {
    let args: Vec<i32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let (px, py) = (args.first().copied().unwrap_or(10), args.get(1).copied().unwrap_or(10));
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let t0 = Instant::now();
        let mut dev = None;
        let mut ctx = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))?;
        let dev = dev.unwrap();
        let ctx = ctx.unwrap();
        let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast()?;
        let t_dev = t0.elapsed();
        let t1 = Instant::now();
        let mon = MonitorFromPoint(POINT { x: px, y: py }, MONITOR_DEFAULTTONEAREST);
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = interop.CreateForMonitor(mon)?;
        let size = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 1, size)?;
        let (tx, rx) = std::sync::mpsc::channel();
        pool.FrameArrived(&TypedEventHandler::new(move |p: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
            if let Some(p) = p.as_ref() {
                if let Ok(f) = p.TryGetNextFrame() {
                    let _ = tx.send(f);
                }
            }
            Ok(())
        }))?;
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsBorderRequired(false);
        let _ = session.SetIsCursorCaptureEnabled(false);
        session.StartCapture()?;
        let frame = rx.recv_timeout(std::time::Duration::from_secs(2)).expect("a frame");
        let t_frame = t1.elapsed();
        let surface = frame.Surface()?;
        let access: IDirect3DDxgiInterfaceAccess = surface.cast()?;
        let tex: ID3D11Texture2D = access.GetInterface()?;
        let mut td = D3D11_TEXTURE2D_DESC::default();
        tex.GetDesc(&mut td);
        let st = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0, ..td };
        let mut staging = None;
        dev.CreateTexture2D(&st, None, Some(&mut staging))?;
        let staging = staging.unwrap();
        ctx.CopyResource(&staging, &tex);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
        let t_read = t1.elapsed();
        let p = (map.pData as *const u8).add((py as usize) * map.RowPitch as usize + px as usize * 4);
        println!("wgc {}x{}: device {:?}, first frame {:?}, read back {:?}, pixel #{:02X}{:02X}{:02X}", td.Width, td.Height, t_dev, t_frame, t_read, *p.add(2), *p.add(1), *p);
        ctx.Unmap(&staging, 0);
        let _ = session.Close();
        let _ = pool.Close();
        drop((frame, surface, access, tex, staging));
        if let Ok(s) = std::env::var("HOLD_SECS") {
            // Keep only the device alive, to measure what a resident device costs.
            println!("holding device for {s} s");
            std::thread::sleep(std::time::Duration::from_secs(s.parse().unwrap_or(5)));
        }
    }
    Ok(())
}
