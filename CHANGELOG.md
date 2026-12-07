# Changelog

All notable changes to ScreenCut are documented in this file.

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
