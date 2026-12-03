# Tells whether a capture lines up with the screen: compares the PNG with a GDI screenshot of the
# same screen rectangle (physical pixels) at offsets of up to 6 px and prints the best offset.
# 0,0 means aligned. Colours are compared as normalised luminance, so the display colour
# transform that GDI includes and Windows.Graphics.Capture does not, does not matter.
#   align.ps1 capture.png X Y      (call it in-process, & .\align.ps1, so negative X stays a number)
param([string]$Png, [int]$X, [int]$Y)
$ErrorActionPreference = 'Stop'
if (-not ('Align' -as [type])) {
Add-Type -ReferencedAssemblies System.Drawing @"
using System; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices;
public static class Align {
  [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr v);
  static float[] Gray(Bitmap b, out int w, out int h) {
    w = b.Width; h = b.Height; var g = new float[w * h];
    var d = b.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
    var px = new byte[d.Stride * h]; Marshal.Copy(d.Scan0, px, 0, px.Length); b.UnlockBits(d);
    double s = 0, s2 = 0;
    for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) { int i = y * d.Stride + x * 4; float v = 0.11f * px[i] + 0.59f * px[i + 1] + 0.3f * px[i + 2]; g[y * w + x] = v; s += v; s2 += v * v; }
    double m = s / g.Length, sd = Math.Sqrt(Math.Max(1e-6, s2 / g.Length - m * m));
    for (int i = 0; i < g.Length; i++) g[i] = (float)((g[i] - m) / sd);
    return g;
  }
  public static string Run(string png, int sx, int sy) {
    SetProcessDpiAwarenessContext(new IntPtr(-4));
    const int R = 6;
    using (var cap = new Bitmap(png)) {
      int w, h; var a = Gray(cap, out w, out h);
      using (var scr = new Bitmap(w + 2 * R, h + 2 * R, PixelFormat.Format32bppArgb)) {
        using (var g = Graphics.FromImage(scr)) g.CopyFromScreen(sx - R, sy - R, 0, 0, scr.Size);
        int W, H; var b = Gray(scr, out W, out H);
        double best = double.MaxValue, zero = 0; int bx = 0, by = 0;
        for (int dy = -R; dy <= R; dy++) for (int dx = -R; dx <= R; dx++) {
          double e = 0; int n = 0;
          for (int y = 0; y < h; y += 2) for (int x = 0; x < w; x += 2) { e += Math.Abs(a[y * w + x] - b[(y + R + dy) * W + x + R + dx]); n++; }
          e /= n; if (dx == 0 && dy == 0) zero = e;
          if (e < best) { best = e; bx = dx; by = dy; }
        }
        return String.Format("{0}x{1} at {2},{3}: best offset {4},{5} (error {6:F3}; at 0,0 {7:F3})", w, h, sx, sy, bx, by, best, zero);
      }
    }
  }
}
"@
}
[Align]::Run((Resolve-Path $Png).Path, $X, $Y)
