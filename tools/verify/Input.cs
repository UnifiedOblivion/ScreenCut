// Test driver for ScreenCut's verification scripts: real input through SendInput (global hotkeys,
// OLE drag and drop and the overlay all see it as the user's own), screenshots of the virtual
// desktop, and window lookup. Loaded by sc.ps1 with Add-Type; physical pixels throughout.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class SC {
  [StructLayout(LayoutKind.Sequential)] struct MOUSEINPUT { public int dx, dy; public uint mouseData, dwFlags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Sequential)] struct KEYBDINPUT { public ushort wVk, wScan; public uint dwFlags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] struct UNION { [FieldOffset(0)] public MOUSEINPUT mi; [FieldOffset(0)] public KEYBDINPUT ki; }
  [StructLayout(LayoutKind.Sequential)] struct INPUT { public uint type; public UNION u; }
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] i, int size);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
  [DllImport("user32.dll")] static extern int GetSystemMetrics(int i);
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int size);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);

  public static void Init() { SetProcessDpiAwarenessContext(new IntPtr(-4)); }

  static void Mouse(uint flags) {
    var i = new INPUT { type = 0 }; i.u.mi.dwFlags = flags;
    SendInput(1, new[] { i }, Marshal.SizeOf(typeof(INPUT)));
  }
  public static void Move(int x, int y) { SetCursorPos(x, y); Mouse(0x0001); }
  public static void Down() { Mouse(0x0002); }
  public static void Up() { Mouse(0x0004); }
  public static void RightClick() { Mouse(0x0008); Thread.Sleep(30); Mouse(0x0010); }
  public static void Click(int x, int y) { Move(x, y); Thread.Sleep(60); Down(); Thread.Sleep(50); Up(); }
  /// Press at (x1,y1), glide to (x2,y2) in `steps` moves `ms` apart, release.
  public static void Drag(int x1, int y1, int x2, int y2, int steps, int ms, int holdMs) {
    Move(x1, y1); Thread.Sleep(80); Down(); Thread.Sleep(80);
    for (int s = 1; s <= steps; s++) {
      double t = (double)s / steps;
      Move((int)Math.Round(x1 + (x2 - x1) * t), (int)Math.Round(y1 + (y2 - y1) * t));
      Thread.Sleep(ms);
    }
    Thread.Sleep(holdMs); Up();
  }

  static readonly Dictionary<string, ushort> VK = new Dictionary<string, ushort> {
    {"ctrl",0x11},{"shift",0x10},{"alt",0x12},{"win",0x5B},{"esc",0x1B},{"enter",0x0D},{"space",0x20},{"tab",0x09},
    {"left",0x25},{"up",0x26},{"right",0x27},{"down",0x28},{"prtsc",0x2C},{"delete",0x2E},{"backspace",0x08},
    {"[",0xDB},{"]",0xDD}
  };
  static ushort Vk(string k) {
    k = k.ToLowerInvariant();
    if (VK.ContainsKey(k)) return VK[k];
    if (k.Length == 1) return (ushort)char.ToUpperInvariant(k[0]);
    if (k.StartsWith("f")) return (ushort)(0x6F + int.Parse(k.Substring(1)));
    throw new ArgumentException("key " + k);
  }
  static void Key(ushort vk, bool up) {
    var i = new INPUT { type = 1 }; i.u.ki.wVk = vk; i.u.ki.dwFlags = up ? 2u : 0u;
    if (vk >= 0x21 && vk <= 0x2E) i.u.ki.dwFlags |= 1; // extended keys
    SendInput(1, new[] { i }, Marshal.SizeOf(typeof(INPUT)));
  }
  /// "ctrl+shift+4": modifiers down in order, the key tapped, modifiers up in reverse.
  public static void Keys(string combo) {
    var parts = combo.Split('+');
    var vks = new List<ushort>();
    foreach (var p in parts) vks.Add(Vk(p));
    for (int i = 0; i < vks.Count; i++) { Key(vks[i], false); Thread.Sleep(15); }
    for (int i = vks.Count - 1; i >= 0; i--) { Key(vks[i], true); Thread.Sleep(15); }
  }
  public static void KeyDown(string k) { Key(Vk(k), false); }
  public static void KeyUp(string k) { Key(Vk(k), true); }

  public static void Shot(string path, int x, int y, int w, int h) {
    if (w <= 0) { x = GetSystemMetrics(76); y = GetSystemMetrics(77); w = GetSystemMetrics(78); h = GetSystemMetrics(79); }
    using (var b = new Bitmap(w, h, PixelFormat.Format32bppArgb))
    using (var g = Graphics.FromImage(b)) {
      g.CopyFromScreen(x, y, 0, 0, new Size(w, h), CopyPixelOperation.SourceCopy);
      b.Save(path, ImageFormat.Png);
    }
  }

  /// Visible top-level windows whose title contains `part`: handle, pid, visible bounds.
  public static List<string> Find(string part) {
    var o = new List<string>();
    EnumWindows((h, l) => {
      if (!IsWindowVisible(h)) return true;
      var s = new StringBuilder(512); GetWindowText(h, s, 512);
      var c = new StringBuilder(128); GetClassName(h, c, 128);
      if (s.ToString().IndexOf(part, StringComparison.OrdinalIgnoreCase) < 0 && c.ToString().IndexOf(part, StringComparison.OrdinalIgnoreCase) < 0) return true;
      RECT r; if (DwmGetWindowAttribute(h, 9, out r, 16) != 0) GetWindowRect(h, out r);
      uint pid; GetWindowThreadProcessId(h, out pid);
      o.Add(string.Format("{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}", h, pid, r.L, r.T, r.R, r.B, c, s));
      return true;
    }, IntPtr.Zero);
    return o;
  }
  public static void Focus(long h) { SetForegroundWindow(new IntPtr(h)); }
}
