<p align="center">
  <img src=".github/assets/hero.svg" alt="ScreenCut: screenshots and screen recording for Windows 11 that you can edit and drop anywhere" width="100%">
</p>

<p align="center">
  <strong>Screenshots and screen recording for Windows 11 that you can edit and drop anywhere. Installer or portable — free and open source.</strong>
</p>

<p align="center">
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/latest"><img src=".github/assets/download-button.svg" alt="Download ScreenCut for Windows 11" height="42"></a>
  &nbsp;
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/latest"><img src=".github/assets/portable-button.svg" alt="Download Portable ZIP for Windows 11" height="42"></a>
</p>

<p align="center">
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/latest"><img src="https://img.shields.io/github/v/release/UnifiedOblivion/ScreenCut?style=flat-square&color=0f0f11&labelColor=19191d" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-11-0f0f11?style=flat-square&labelColor=19191d&logo=windows11&logoColor=f0f0f3" alt="Windows 11">
  <img src="https://img.shields.io/badge/Tauri_2-Rust_%2B_Svelte_5-0f0f11?style=flat-square&labelColor=19191d&logo=tauri&logoColor=b4a7ff" alt="Tauri 2, Rust, and Svelte 5">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-0f0f11?style=flat-square&labelColor=19191d" alt="MIT License"></a>
</p>

<p align="center">
  <a href="#capture-in-one-motion">Capture</a> &middot;
  <a href="#drag-it-anywhere">Drag &amp; Drop</a> &middot;
  <a href="#an-editor-whose-edits-stay-editable">Editor</a> &middot;
  <a href="#copy-text-pin-and-more">Tools</a> &middot;
  <a href="#screen-recording">Recording</a> &middot;
  <a href="#shortcuts">Shortcuts</a> &middot;
  <a href="#install">Install</a> &middot;
  <a href="#privacy-and-data">Privacy</a> &middot;
  <a href="#build-from-source">Build</a>
</p>

---

## Capture in one motion

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>4</kbd> in any app. The screen freezes where it stands so menus and animations never slip away — click a highlighted window or drag a region with edge snapping and a live pixel loupe, and a compact thumbnail lands in the corner.

<p align="center">
  <img src=".github/assets/demo-capture.gif" alt="Recording of ScreenCut's capture overlay: the screen freezes with the shortcut hint bar, a violet highlight wraps a window and clicking sends its thumbnail to the bottom-right corner, then a second drag with the pixel loupe snaps cleanly to the window edge and stacks a second thumbnail above the first" width="100%">
</p>

- **Light at rest.** A native Rust core waits on Windows' own hotkey messages with no windows open. The capture overlay and corner thumbnails are drawn natively with Direct2D; the editor, History and Settings are webviews created when opened and destroyed when closed.
- **Pixel-exact framing.** Window highlights glide between windows under the pointer. Drag past 6 px for a region whose borders sit outside the captured pixels, snap to window and monitor edges (hold <kbd>Alt</kbd> to draw freely), and nudge pixel by pixel with the arrow keys.
- **Never in the way.** Focus returns immediately to the app you were in. The thumbnail never takes focus, pauses its countdown while you hover, stacks up to three captures, and leaves on its own.

## Drag it anywhere

Grab the corner thumbnail and drop it straight into Slack, a browser, a document or a folder — or click **Edit** to mark it up first. Every capture is also copied to your clipboard and optionally saved as PNG or JPG with a customisable file name.

<p align="center">
  <img src=".github/assets/demo-drop.gif" alt="Recording of ScreenCut's drag-and-drop workflow: a region of sample artwork is captured to the bottom-right thumbnail, hovering reveals Copy, Save and Edit controls, and dragging the thumbnail drops the image straight into a layout board before the thumbnail dismisses" width="100%">
</p>

- **One smooth handoff.** Hovering the thumbnail reveals **Copy**, **Save** and **Edit**; picking it up sinks the card while the native drag preview follows your pointer. Hold <kbd>Alt</kbd> while dropping to keep the thumbnail around for a second app.
- **Edits travel with the file.** When you edit a capture and click **Done**, ScreenCut updates the thumbnail, the clipboard and the saved file in place — or saves a separate `(edited)` copy beside the untouched original when **Keep original when edited** is turned on in Settings.

## An editor whose edits stay editable

Click any thumbnail — or reopen a capture from History — to annotate it. Every arrow, label, redact box, crop and background frame stays adjustable whenever you come back to it.

<p align="center">
  <img src=".github/assets/demo-editor.gif" alt="Recording of ScreenCut's v0.1.4 editor over a sample support ticket: using the grouped left tool rail, an Amber highlight marks the reproduction steps, a Rose rectangle and arrow call out the failure text, colour-coded Rose 1–2 and Blue 1–2 steps count independently per ink, a Blue word-wrapping note box is dragged and live-resized, Find private details automatically blurs five sensitive fields, a Dusk gradient frame is applied, and the Before and After split curtain slides across the canvas" width="100%">
</p>

- **Grouped tool rail &amp; multi-colour markup.** Arrows, lines, rectangles, ellipses, smooth freehand pen, highlighter (with its own ink palette), spotlight dimming and redaction (pixelate, blur or solid fill) sit in a clean left rail organized by category — and swapping colours between marks never overwrites what you just drew.
- **Colour-coded steps &amp; resizable notes.** Numbered steps (<kbd>N</kbd>) count independently per ink colour (Rose 1–2, Blue 1–2, and so on) with live previews of the next number. Text notes (<kbd>T</kbd>) wrap cleanly inside boxes you can drag to resize on the fly, even while typing.
- **Find private details on your PC.** Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd> (or click **Find private details** under Redact) to scan the capture with Windows' own text recognition and cover emails, phone numbers, Luhn-checked card numbers, API keys and IP addresses with adjustable redact boxes.
- **Non-destructive crop and posting frames.** Crop without throwing away pixels outside the frame (widen it again later), or wrap a shot in one of six gradient backgrounds with Tight, Medium or Wide padding, rounded corners and a soft shadow.

### Before &amp; After comparison

Press <kbd>\\</kbd> (or click **Compare** in the toolbar) to drag a live split curtain between the untouched original and your edited capture, flip between full **Original** and **Edited** views, or turn on **Keep original when edited** in **Settings › General** to keep both files side by side in your folder.

<p align="center">
  <img src=".github/assets/editor-compare.png" alt="ScreenCut's editor in Before and After Split mode: dragging the central divider reveals the untouched original support ticket on the left and the annotated, auto-redacted, Dusk-framed version on the right" width="100%">
</p>

## Copy text, pin and more

### Copy text from screen

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>2</kbd> (or press <kbd>T</kbd> while capturing) and drag over any text on screen — even inside images, videos or unselectable dialogs. Recognition runs locally with Windows' own OCR engine, and the editor's **Copy text** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd>) leaves out anything you cropped away or redacted.

<p align="center">
  <img src=".github/assets/demo-ocr.gif" alt="Recording of Copy text from screen: the Copy text overlay drags across two lines of a sample support ticket with the pixel loupe, and on release a native toast confirms Copied 2 lines of text (19 words)" width="100%">
</p>

### Pin above every window

Press <kbd>P</kbd> while capturing (or click **Pin** in the editor or History) to float a reference shot on top of every window while you scroll, code or compare numbers underneath.

<p align="center">
  <img src=".github/assets/demo-pin.gif" alt="Recording of Pin to screen: a sample bar chart card is captured in Pin mode, dragged over a list of open support tickets, and stays floating above the page as the ticket list scrolls underneath" width="100%">
</p>

| Tool | What it does |
| --- | --- |
| **Pin to screen** | Drag to move, scroll to zoom (snaps at 100%), <kbd>Ctrl</kbd>+scroll for opacity (20–100%), double-click to toggle 100% / 50%, or lock click-through from its menu and unlock from the tray. |
| **Colour picker** | Press <kbd>C</kbd> in the capture overlay to copy the exact hex colour under the pixel loupe straight to the clipboard. |
| **Self-timer** | Set a 3, 5 or 10-second countdown (via tray or custom shortcut) so you can open dropdown menus or hover tooltips before the screen freezes. Click the countdown toast to cancel. |
| **Repeat last area** | Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>5</kbd> to recapture the exact same rectangle for clean before-and-after comparisons. |

### History

Every screenshot and recording is kept locally for a week by default (1 day, 3 days, a week or a month; 500 at most), ready to filter, search, compare **Edited** vs **Original**, re-edit, pin, copy text from, or pop back out as a draggable thumbnail.

<p align="center">
  <img src=".github/assets/demo-history.gif" alt="Recording of ScreenCut's History window: switching between a recorded MP4 clip, saved artwork and an edited support ticket in the thumbnail grid, then toggling between Edited and Original in the inspector alongside Edit, Copy, Pin, Copy text, Thumbnail and Show in folder actions" width="100%">
</p>

## Screen recording

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>6</kbd>, drag over an area, window or monitor, and record straight to **MP4** (hardware H.264 at 30 or 60 fps, with optional system sound) or a looping **GIF** (15 fps, up to 960 px wide). The violet frame and floating control bar stay excluded from the video, optional click rings show viewers where you click, and the finished clip lands as a draggable thumbnail.

<p align="center">
  <img src=".github/assets/demo-record.gif" alt="Recording of ScreenCut's screen recorder: an area around a live animated bar chart is selected in Record mode, a compact floating control bar with elapsed timer, Pause, Stop and Discard sits beneath the live violet frame while bars update, and stopping lands the recording thumbnail in the bottom-right corner" width="100%">
</p>

## Launch trailer

<p align="center">
  <a href="https://github.com/UnifiedOblivion/ScreenCut/releases/download/v0.1.0/screencut-trailer.mp4"><img src=".github/assets/trailer-cover.jpg" alt="Watch the 62-second ScreenCut launch trailer: Forged Shutter mark above a Dusk-framed support ticket with colour-coded numbered steps, highlight, wrapped note and auto-redacted details" width="270"></a>
  <br><sub>Watch the 62-second launch trailer (MP4, from the v0.1.0 release).</sub>
</p>

## Shortcuts

Every shortcut below — global, capture overlay and editor — can be changed or cleared in **Settings › Shortcuts**, which flags both sides of a clash.

<p align="center">
  <img src=".github/assets/shortcuts-keymap.svg" alt="ScreenCut default shortcuts shown as sculpted keycaps: Area or window (Ctrl+Shift+4), Capture screen (Ctrl+Shift+3), Repeat last area (Ctrl+Shift+5), Copy text (Ctrl+Shift+2), Record screen (Ctrl+Shift+6), Cancel (Esc); while capturing: Space (Screen), Enter (Window), C (Colour), T (Copy text), P (Pin), M (Magnifier); in the editor: 1–7 (Inks), N (Steps), T (Notes), backslash (Compare), Ctrl+Shift+R (Redact), Enter (Done)" width="100%">
</p>

- **More global actions:** *Capture active window*, *Capture all screens*, *Capture with self-timer*, *Show last capture* and *Open History* are unbound by default and available in the tray menu or ready to bind in **Settings › Shortcuts**.
- **Print Screen:** <kbd>PrtScn</kbd> can be bound once Windows' *"Use the Print screen key to open screen capture"* is switched off (**Settings › Shortcuts** links straight to it).
- **While dragging:** hold <kbd>Shift</kbd> for a square, hold <kbd>Space</kbd> to move the selection, hold <kbd>Alt</kbd> to disable edge snapping, use arrow keys to nudge 1 px (<kbd>Shift</kbd> for 10 px), and press <kbd>Esc</kbd> or right-click to cancel.

<details>
<summary>Default editor shortcuts</summary>

| Category | Shortcuts |
| --- | --- |
| **Tools** | <kbd>V</kbd> Select · <kbd>A</kbd> Arrow · <kbd>L</kbd> Line · <kbd>R</kbd> Rectangle · <kbd>E</kbd> Ellipse · <kbd>T</kbd> Text · <kbd>N</kbd> Step · <kbd>H</kbd> Highlighter · <kbd>P</kbd> Pen · <kbd>S</kbd> Spotlight · <kbd>B</kbd> Redact · <kbd>C</kbd> Crop · <kbd>G</kbd> Background |
| **Style &amp; editing** | <kbd>1</kbd>–<kbd>7</kbd> Inks · <kbd>[</kbd> / <kbd>]</kbd> Size · <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> Undo / Redo · <kbd>Ctrl</kbd>+<kbd>D</kbd> Duplicate · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>R</kbd> Find private details · Arrows nudge (<kbd>Shift</kbd>: 10 px) |
| **Output &amp; view** | <kbd>Enter</kbd> Done · <kbd>Ctrl</kbd>+<kbd>C</kbd> Copy · <kbd>Ctrl</kbd>+<kbd>S</kbd> Save · <kbd>Ctrl</kbd>+<kbd>P</kbd> Pin · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> Copy text · <kbd>\\</kbd> Before/After · <kbd>Ctrl</kbd>+<kbd>0</kbd> Fit · <kbd>Ctrl</kbd>+<kbd>1</kbd> Actual size · <kbd>Ctrl</kbd>+<kbd>=</kbd> / <kbd>-</kbd> Zoom · Hold <kbd>Space</kbd> Pan |

</details>

## Install

**Windows 11 now. More platforms coming.**

1. **Choose installer or portable** from [Releases](https://github.com/UnifiedOblivion/ScreenCut/releases/latest):
   - **Installer (`ScreenCut_0.1.4_x64-setup.exe`):** Installs for your Windows account only with no administrator prompt, and updates automatically in-app from **Settings › General › Updates**.
   - **Portable (`ScreenCut_0.1.4_x64-portable.zip`):** Unzip anywhere (including a USB drive) and run `ScreenCut.exe` with no installation. Everything — settings, History, logs, WebView2 data, screenshots and recordings — stays inside a local `data\` folder beside `ScreenCut.exe` (`portable.txt` enables portable mode, or pass `--portable`). To upgrade later, replace `ScreenCut.exe` and keep your `data\` folder.
   - Neither binary is Authenticode-signed yet, so Windows SmartScreen may warn on first run: choose **More info › Run anyway**.
2. **On first run**, ScreenCut opens Settings once so you can see and customise your shortcuts. After that it waits quietly in the system tray; turn on **Start with Windows** in **Settings › General** to launch it at sign-in.
3. **Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>4</kbd>** in any app, drag a region or click a window, and drop the thumbnail wherever you need it.

ScreenCut is free and MIT-licensed: no account, no subscription and no sign-in.

## Privacy and data

ScreenCut has no telemetry, no analytics and never uploads captures, text or recordings. Its only network request is a periodic read-only check against this repository's GitHub Releases (`latest.json`) for signed app updates (verifying minisign signatures before installing). Its webviews run with background networking disabled under a content security policy limited to the app's own pages and local capture protocol, and text recognition runs on your PC through Windows' own OCR (`Windows.Media.Ocr`).

| Location (Installer) | Location (Portable) | Contents |
| --- | --- | --- |
| `%APPDATA%\ScreenCut\settings.json` | `<folder>\data\settings.json` | Preferences, file-naming pattern and shortcuts (no credentials) |
| `%LOCALAPPDATA%\ScreenCut\captures\<id>\` | `<folder>\data\captures\<id>\` | Working copies (`original.png`, current image, thumbnail, `doc.json` annotations and `meta.json`) that power History; cleared after **Settings › History** retention (7 days by default, 500 at most) |
| `%LOCALAPPDATA%\ScreenCut\screencut.log` | `<folder>\data\screencut.log` | Timings and errors only; restarts fresh past 256 KB and never logs image contents or recognised text |
| `%LOCALAPPDATA%\app.oblivionforge.screencut\` | `<folder>\data\webview\` | WebView2 runtime cache for the editor, History and Settings |
| `Pictures\ScreenCut` | `<folder>\data\Screenshots` | Saved PNG/JPG screenshots when **Save to a folder** is on (and `(edited)` sibling copies when **Keep original when edited** is enabled; customisable in Settings) |
| `Videos\ScreenCut` | `<folder>\data\Recordings` | Saved MP4 and GIF screen recordings (customisable in Settings) |

## Build from source

### Requirements

- Windows 11
- [Rust](https://rustup.rs) 1.85+ (`x86_64-pc-windows-msvc`)
- [Node.js](https://nodejs.org) 20.19+
- Visual Studio C++ Build Tools (*Desktop development with C++*)

### Commands

```sh
npm ci
npm run tauri dev            # development build with hot reload
npm run tauri build          # NSIS installer in src-tauri/target/release/bundle/nsis
npm run test:rust            # Rust unit tests
npm run check                # Svelte and TypeScript check
```

### Design and verification

- [DESIGN.md](DESIGN.md) — ScreenCut's design system, built on Vellum's tokens with documented departures for capture surfaces.
- [docs/research.html](docs/research.html) — competitor research and interaction-design comparison.
- [docs/verification.html](docs/verification.html) — measured idle CPU, memory, latency and test results.
- [docs/premium.html](docs/premium.html) — feature tour, walkthrough video and quality review.

## Contributing and license

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md). Report security issues privately via [SECURITY.md](SECURITY.md). Release notes live in [CHANGELOG.md](CHANGELOG.md).

Typography uses [Geist and Geist Mono](https://vercel.com/font) (OFL).

Licensed under the [MIT License](LICENSE).
