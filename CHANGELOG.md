# Changelog

All notable changes to ScreenCut are documented in this file.

## v0.1.3

### Added
- **Self-contained portable edition (`ScreenCut_0.1.3_x64-portable.zip`):** Extract and run `ScreenCut.exe` from any folder or USB drive with no installation. When `portable.txt` (or `portable`, `--portable`, or an existing `data\settings.json`) is present beside `ScreenCut.exe`, settings, History, logs, WebView2 cache, and default Screenshots/Recordings folders stay inside a local `data\` directory with no `%APPDATA%` or `%LOCALAPPDATA%` footprint.
- **Portable-safe update notifications:** Portable builds still check GitHub Releases for newer versions, label themselves `(Portable)` in **Settings › General › About**, and link straight to GitHub Releases instead of launching the NSIS installer.

## v0.1.2

### Changed
- **Much lower memory and GPU use with the editor open:** Tuned WebView2's low-memory mode and process layout, eliminated the idle WebView2 GPU process (~59% less private RAM, ~27% smaller working set, and 0 MB WebView2 GPU VRAM at 1440p), and released the capture Direct3D device immediately when the editor opens.
- **Faster editor canvas and redactions:** Cached the static stage backdrop and drop shadow for near-instant pan/select/drag repaints, optimized blur and pixelate redaction caches, and released canvas buffers cleanly on close.
- **Faster thumbnail and GIF imaging:** Replaced 2D box downscaling with a streaming two-pass separable filter (~3× faster), eliminated extra pixel-buffer clones and reallocations across PNG/JPEG/clipboard/GIF encoding, and offloaded disk/PNG/OCR IPC work off the UI thread.
- **Leaner native surfaces, History and Settings:** Reused Direct2D brushes and cached DirectWrite formats/layouts across the overlay, thumbnails, pins, toasts and recorder bar; capped History's decoded thumbnail cache with viewport-aware LRU eviction; parallelized Settings startup IPC.

### Fixed
- **Hidden WebView2 retention and premature prewarming:** Fixed an editor prewarm/ready race that could leave an unused hidden WebView2 alive in the background, and restricted editor prewarming to hovering the **Edit** button on screenshot thumbnails.

## v0.1.1

### Added
- **Built-in signed updates:** ScreenCut checks GitHub Releases 30 seconds after launch and every six hours, surfaces an **Update available** button in Settings, History and the system tray, verifies minisign signatures before installing, and includes a **Check for updates** control in **Settings › General**.

### Changed
- **Forged Shutter brand identity:** New pure-black app icon, Windows/Tauri icon set, animated top-bar and empty-state mark, and Settings › General › About brand tile.
- **Lower recording CPU:** Faster AVX2 colour conversion cuts CPU usage while recording moving content by more than half with byte-for-byte identical output.

## v0.1.0

First public release, for Windows 11. Free and MIT-licensed.

### What's in it

- **Capture in one motion:** press `Ctrl+Shift+4`, drag a region or click a window, and a thumbnail lands in the corner. The screen freezes the moment you press the shortcut; regions snap to window edges, with a pixel loupe and arrow-key nudging.
- **Drag it anywhere:** drag the thumbnail straight into Slack, a browser, a document or a folder. It never takes focus, pauses while you hover, and leaves on its own.
- **An editor whose edits stay editable:** arrows, shapes, text, numbered steps, highlighter, pen, spotlight, pixelate and blur, a crop that can be widened again, and a background for posting. **Done** applies the edit to the thumbnail, the clipboard and the saved file.
- **More than a screenshot:** copy the text in any part of the screen, pin a capture above every window, pick a colour, capture on a self-timer, and find and cover private details.
- **Screen recording:** record an area, a window or a monitor to MP4, with system sound if you choose, or to a looping GIF up to 960 pixels wide.
- **History:** screenshots and recordings are kept for a week by default (500 at most), ready to open again.
- **Shortcuts:** every shortcut can be changed in **Settings › Shortcuts**, which shows both sides of a clash.

### Known issues

- **Unsigned installer:** Windows SmartScreen may warn before the first run; choose **More info › Run anyway**.
