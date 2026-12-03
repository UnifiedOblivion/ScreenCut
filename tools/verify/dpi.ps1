# Reads or changes a monitor's display scaling, for testing capture alignment across mixed DPI.
# Uses the undocumented DisplayConfig DPI packets (types -3 get, -4 set) that Settings uses.
# Scale is set relative to the monitor's recommended step (0 = recommended, +1 = one step up).
#   dpi.ps1 list
#   dpi.ps1 set \\.\DISPLAY2 2
param([Parameter(Position = 0)][string]$Cmd = 'list', [Parameter(Position = 1)][string]$Device, [Parameter(Position = 2)][int]$Rel)
$ErrorActionPreference = 'Stop'
if (-not ('DpiScale' -as [type])) {
  Add-Type @"
using System; using System.Runtime.InteropServices; using System.Collections.Generic;
public static class DpiScale {
  [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint f, out uint np, out uint nm);
  [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint f, ref uint np, byte[] p, ref uint nm, byte[] m, IntPtr t);
  [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(byte[] packet);
  [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(byte[] packet);
  public static readonly int[] Steps = { 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500 };
  static byte[] Header(int type, int size, byte[] path, int off) {
    var b = new byte[size];
    BitConverter.GetBytes(type).CopyTo(b, 0); BitConverter.GetBytes(size).CopyTo(b, 4);
    Array.Copy(path, off, b, 8, 12); // adapterId (LUID) + source id
    return b;
  }
  // name, min, cur, max (relative steps), recommended percent index
  public static List<string> List() {
    uint np, nm; GetDisplayConfigBufferSizes(2, out np, out nm);
    var p = new byte[np * 72]; var m = new byte[nm * 64];
    int r = QueryDisplayConfig(2, ref np, p, ref nm, m, IntPtr.Zero);
    if (r != 0) throw new Exception("QueryDisplayConfig " + r);
    var o = new List<string>();
    for (int i = 0; i < np; i++) {
      int off = i * 72;
      var n = Header(1, 84, p, off); DisplayConfigGetDeviceInfo(n);
      string name = System.Text.Encoding.Unicode.GetString(n, 20, 64).TrimEnd('\0');
      var g = Header(-3, 32, p, off); int e = DisplayConfigGetDeviceInfo(g);
      int min = BitConverter.ToInt32(g, 20), cur = BitConverter.ToInt32(g, 24), max = BitConverter.ToInt32(g, 28);
      int rec = Math.Abs(min);
      o.Add(name + "|" + min + "|" + cur + "|" + max + "|" + (e == 0 ? Steps[rec + cur] + "%" : "err " + e));
    }
    return o;
  }
  public static int Set(string device, int rel) {
    uint np, nm; GetDisplayConfigBufferSizes(2, out np, out nm);
    var p = new byte[np * 72]; var m = new byte[nm * 64];
    QueryDisplayConfig(2, ref np, p, ref nm, m, IntPtr.Zero);
    for (int i = 0; i < np; i++) {
      int off = i * 72;
      var n = Header(1, 84, p, off); DisplayConfigGetDeviceInfo(n);
      if (System.Text.Encoding.Unicode.GetString(n, 20, 64).TrimEnd('\0') != device) continue;
      var s = Header(-4, 24, p, off); BitConverter.GetBytes(rel).CopyTo(s, 20);
      return DisplayConfigSetDeviceInfo(s);
    }
    return -1;
  }
}
"@
}
switch ($Cmd) {
  'list' { [DpiScale]::List() }
  'set' { [DpiScale]::Set($Device, $Rel) }
}
