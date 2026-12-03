<img src="assets/icon.svg" width="64" height="64" alt="">

# ScreenCut

<p align="center">
  <strong>Screenshots and screen recording for Windows 11. Free and open source.</strong>
</p>

<p align="center">
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/latest"><img src=".github/assets/download-button.svg" alt="Download ScreenCut for Windows 11" height="40"></a>
</p>

<p align="center">
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/latest"><img src="https://img.shields.io/github/v/release/UnifiedOblivion/ScreenCut?style=flat-square&color=0f0f11&labelColor=19191d" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-11-0f0f11?style=flat-square&labelColor=19191d&logo=windows11&logoColor=f0f0f3" alt="Windows 11">
  <img src="https://img.shields.io/badge/Tauri_2-Rust_%2B_Svelte_5-0f0f11?style=flat-square&labelColor=19191d&logo=tauri&logoColor=b4a7ff" alt="Tauri 2, Rust, and Svelte 5">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-0f0f11?style=flat-square&labelColor=19191d" alt="MIT License"></a>
</p>

<p align="center">
  <a href="#overview">Overview</a> &middot;
  <a href="#trailer">Trailer</a> &middot;
  <a href="#shortcuts">Shortcuts</a> &middot;
  <a href="#install">Install</a> &middot;
  <a href="#build">Build</a> &middot;
  <a href="#data">Data</a> &middot;
  <a href="#contributing-and-license">Contributing</a>
</p>

---

## Overview

Screenshots for Windows 11 that you can edit and drop anywhere, by OblivionForge. Press **Ctrl+Shift+4**, drag a region or click a window, and a small thumbnail lands in the corner. Click it to annotate; drag it straight into Slack, a browser, a document or a folder.

- **Light at rest.** A native Rust core waits on Windows' own hotkey messages with no windows open. The capture overlay and the thumbnail are drawn natively with Direct2D; the editor and Settings are webviews created when opened and destroyed when closed.
- **Precise.** The screen freezes the moment you press the shortcut. Windows highlight under the pointer and the highlight glides between them; drag past 6 px for a region whose edges snap to window edges, with a pixel loupe and arrow-key nudging.
- **Never in the way.** The thumbnail never takes focus, pauses while you hover, and leaves on its own. Focus goes back to the app you were in.
- **Edits stay editable.** Arrows, shapes, text, numbered steps, highlighter, pen, spotlight, pixelate/blur, a crop that can be widened again and a background for posting. Done applies the edit to the thumbnail, the clipboard and the saved file.
- **More than a screenshot.** Copy the text in any part of the screen, pin a capture on top of every window, pick a colour, capture on a timer, find and cover private details, and record the screen as MP4 (with system sound) or GIF. History keeps every capture for a week.

**Windows 11 now. More platforms coming.**

## Trailer

<p align="center">
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/download/v0.1.0/screencut-trailer.mp4"><img src=".github/assets/trailer-cover.jpg" alt="Watch the ScreenCut trailer: a sample support ticket marked up in ScreenCut, with an arrow, a highlight, numbered steps and its private details covered, on a background, with Free and open source, Windows 11 and GitHub below" width="270"></a>
  <br><sub>The 62-second launch trailer (MP4, from the v0.1.0 release).</sub>
</p>

## Shortcuts

Every key below can be changed in Settings → Shortcuts, which warns about clashes.

| Anywhere | Default |
|---|---|
| Capture area or window | Ctrl+Shift+4 |
| Capture screen (monitor under the pointer) | Ctrl+Shift+3 |
| Capture the last area again | Ctrl+Shift+5 |
| Copy text from screen | Ctrl+Shift+2 |
| Record screen (press again to stop) | Ctrl+Shift+6 |
| Active window, all screens, self-timer, last capture, History | not set (also in the tray menu) |

Print Screen can be used instead once Windows' "Use the Print screen key to open screen capture" is turned off (Settings links to it).

While capturing: drag for a region, click for a window, **Space** for the whole screen, **Enter** for the highlighted window, **C** copies the colour under the pointer, **T** switches to copy text and **P** to pin, **Shift** for a square, hold **Space** while dragging to move the selection, hold **Alt** to stop edge snapping, **arrow keys** move the pointer one pixel (Shift: ten), **M** toggles the magnifier, **Esc** or right-click cancels.

In the editor: one letter per tool (V A L R E T N H P S B C G), **1–7** for the inks, **[** and **]** for the size, **Ctrl+Shift+T** copies the text, **Ctrl+Shift+R** finds private details, **Ctrl+P** pins, **Enter** is Done.

## Install

1. **Download** `ScreenCut_0.1.0_x64-setup.exe` from [Releases](https://github.com/UnifiedOblivion/ScreenCut/releases/latest) and run it. It isn't code-signed yet, so Windows may warn you first: choose **More info › Run anyway**. It installs for your Windows account only, with no administrator prompt.
2. **On first run** ScreenCut opens Settings once so you can see the shortcuts. After that it waits in the system tray; **Start with Windows** in Settings starts it there when you sign in.
3. **Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>4</kbd>** in any app, drag a region or click a window, and drag the thumbnail where you need it.

ScreenCut is free and MIT-licensed: no account, no subscription, and no network requests of its own.

## Build

Requirements: Windows 11, Rust (MSVC toolchain), Node.js, and the Visual Studio C++ Build Tools.

```sh
npm install
npm run tauri dev            # development
npm run tauri build          # installer in src-tauri/target/release/bundle/nsis
npm run test:rust            # unit tests
npm run check                # Svelte and TypeScript check
```

## Data

Settings live in `%APPDATA%\ScreenCut\settings.json`. Working copies of captures (the original, the current image, a small thumbnail and the editor's annotations) live in `%LOCALAPPDATA%\ScreenCut\captures`; they make up History and are cleared after the time set in Settings → History (a week by default, 500 at most). The log (`screencut.log`, timings and errors only) sits beside them. With "Save to a folder" on, captures are also written to `Pictures\ScreenCut`; recordings always go to `Videos\ScreenCut`. Text recognition is Windows' own and runs on the PC.

## Design and verification

- [DESIGN.md](DESIGN.md): how ScreenCut uses Vellum's design system and where it departs.
- [docs/research.html](docs/research.html): the competitor research and Gemini's interaction-design comparison.
- [docs/verification.html](docs/verification.html): measured idle CPU and memory, latency, and what was tested.
- [docs/premium.html](docs/premium.html): the premium set shown and measured: every feature, screenshots, a walkthrough video, base against new, and the review.

## Contributing and License

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md). Report security issues privately via [SECURITY.md](SECURITY.md). What changed in each release is in [CHANGELOG.md](CHANGELOG.md).

Typography uses [Geist and Geist Mono](https://vercel.com/font) (OFL).

Licensed under the [MIT License](LICENSE).
