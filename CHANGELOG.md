# Changelog

All notable changes to ScreenCut are documented in this file.

## v0.1.4

### Added
- **Colour-coded numbered steps:** Each ink colour now keeps its own independent numbering sequence starting at `1` (e.g. Red 1–3, then switching to Blue starts at Blue 1 while Red 1–3 stay intact), with a live **Next** badge preview in the style strip and automatic per-colour renumbering on delete or recolour.
- **Resizable, word-wrapping text and note boxes:** Click to type a quick auto-sized label or click-and-drag to draw a custom note box, with eight directional resize handles available both live while typing and when selected. Changing ink, size or Label while typing updates live without closing text editing.
- **Before & After comparison (`\` or Compare):** Interactive draggable split curtain (`Split` / `Original` / `Edited`) in the editor reusing the already-loaded original bitmap with zero extra canvas allocation, plus an **Edited / Original** toggle in History's inspector.
- **Keep original when edited (`Settings › After a capture`):** Optional toggle that preserves the untouched original file in your save folder and saves edits to a sibling `(edited)` copy instead of overwriting it.

### Changed
- **Redesigned editor workspace and icons:** Organized the 13 tools into a dedicated 88 px left tool rail with labeled recessed wells (**Select**, **Shapes**, **Markup**, **Focus**, **Canvas**), refined the 20 px icon set, added an active tool/selection badge and proper recessed size well to the style strip, and kept the top bar spacious even at minimum window width.
- **Smoother multi-colour drawing workflow:** Coloured drawing tools (pen, arrow, line, rectangle, ellipse, highlighter and numbered step) leave finished marks unselected so switching inks or sizes applies to the next mark instead of recolouring the previous one, while `Delete`, arrow nudge, `Ctrl+D`, `Esc` and `Select` still reach the mark just drawn. Pen strokes render as smooth quadratic curves and draw freely over other marks; the highlighter keeps its own 5-ink palette; last-used drawing tool, inks and styles persist between captures.

### Fixed
- Size preset buttons in the editor style strip now show their raised active state properly, pressing Smaller/Larger at the ends of the range no longer alters the next mark's default size, and re-picking a mark's existing ink or pressing an ink key on a spotlight no longer adds empty undo steps.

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
