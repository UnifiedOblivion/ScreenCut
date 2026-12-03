//! Probe: grabs the primary output with DXGI Desktop Duplication and with a GDI BitBlt, and
//! prints the time each took and the colour of one pixel from each, to tell whether the display's
//! colour transform (Night light under Auto Color Management) ends up in the captured pixels.
//! Usage: cargo run --release --example dupl -- X Y
use std::time::Instant;
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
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
        let t_dev = t0.elapsed();
        let dxgi: IDXGIDevice = dev.cast()?;
        let adapter = dxgi.GetAdapter()?;
        let output: IDXGIOutput1 = adapter.EnumOutputs(0)?.cast()?;
        let desc = output.GetDesc()?;
        let t1 = Instant::now();
        let dup = output.DuplicateOutput(&dev)?;
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut res = None;
        // The first frame can arrive empty (no present yet); take the next one if so.
        for attempt in 0..4 {
            res = None;
            if dup.AcquireNextFrame(250, &mut info, &mut res).is_err() {
                println!("attempt {attempt}: timeout");
                continue;
            }
            println!("attempt {attempt}: last present {} accumulated {}", info.LastPresentTime, info.AccumulatedFrames);
            if info.LastPresentTime != 0 {
                break;
            }
            let _ = dup.ReleaseFrame();
        }
        let tex: ID3D11Texture2D = res.unwrap().cast()?;
        let mut td = D3D11_TEXTURE2D_DESC::default();
        tex.GetDesc(&mut td);
        let st = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0, ..td };
        let mut staging = None;
        dev.CreateTexture2D(&st, None, Some(&mut staging))?;
        let staging = staging.unwrap();
        ctx.CopyResource(&staging, &tex);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
        let t_dup = t1.elapsed();
        let p = (map.pData as *const u8).add((py as usize) * map.RowPitch as usize + px as usize * 4);
        let dx = [*p.add(2), *p.add(1), *p];
        ctx.Unmap(&staging, 0);
        let _ = dup.ReleaseFrame();
        println!("output {:?} format {:?} {}x{}", desc.DesktopCoordinates, td.Format, td.Width, td.Height);
        println!("dxgi: device {:?}, duplicate+frame+readback {:?}, pixel #{:02X}{:02X}{:02X}", t_dev, t_dup, dx[0], dx[1], dx[2]);

        let t2 = Instant::now();
        let screen = GetDC(None);
        let c = GetPixel(screen, px, py);
        ReleaseDC(None, screen);
        let g = [(c.0 & 0xff) as u8, ((c.0 >> 8) & 0xff) as u8, ((c.0 >> 16) & 0xff) as u8];
        println!("gdi:  {:?}, pixel #{:02X}{:02X}{:02X}", t2.elapsed(), g[0], g[1], g[2]);
        let _ = DXGI_FORMAT_B8G8R8A8_UNORM;
    }
    Ok(())
}
