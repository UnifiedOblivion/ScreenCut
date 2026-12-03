# Contributing to ScreenCut

Thank you for your interest in contributing to ScreenCut, a Windows 11 screenshot and screen-recording tool built with Tauri 2, Rust and Svelte 5.

## Development setup

### Requirements

- Windows 11
- [Rust](https://rustup.rs) 1.85 or newer (`x86_64-pc-windows-msvc` toolchain)
- [Node.js](https://nodejs.org) 20 or newer
- Visual Studio C++ Build Tools (Desktop development with C++ workload)

### Run locally

```sh
npm ci
npm run tauri dev
```

A development build uses the same data folders as an installed copy (`%APPDATA%\ScreenCut` and `%LOCALAPPDATA%\ScreenCut`) and registers the same global shortcuts, so close the installed ScreenCut from the tray first.

## Project boundaries and conventions

- **Rust owns the hot path (`src-tauri/src/`):** global shortcuts (`native.rs` receives them, `hotkey.rs` parses and records them), the frozen-screen capture overlay and window snapping (`capture.rs`, `overlay.rs`, drawn with `gfx.rs`), the corner thumbnail and its drag and drop (`thumb.rs`, `dnd.rs`), pinned captures (`pin.rs`), screen recording (`record.rs`), text recognition with Windows' own OCR (`ocr.rs`), and captures on disk (`store.rs`). The overlay and the thumbnail are drawn natively with Direct2D; keep webviews off that path.
- **Svelte 5 interface (`src/`):** the editor (`src/editor`), History (`src/history`) and Settings (`src/settings`) are webviews created when opened and destroyed when closed. Use Svelte 5 runes and TypeScript.
- **Design:** follow [`DESIGN.md`](DESIGN.md) for any UI change. It explains which of Vellum's design rules ScreenCut keeps and where it departs.
- **Light at rest:** with nothing open, ScreenCut should only be waiting on Windows' hotkey messages. Measure idle CPU and memory before and after a change that touches startup or the tray ([`docs/verification.html`](docs/verification.html) shows how they were measured).
- **Privacy:** ScreenCut makes no network requests of its own. Keep it that way, never log the contents of a capture or recognised text, and keep text recognition on the PC.
- **Voice and copy:** use plain, active English. Keep UI copy direct and accurate to what the code does.

## Before opening a pull request

Run the same checks as CI:

```sh
npx svelte-check --tsconfig ./tsconfig.json --threshold warning
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

## Pull request guidelines

- Keep pull requests focused on a single bug fix, feature or improvement.
- For larger changes, open an issue first to discuss the approach.
- Include before/after screenshots for UI changes, made with sample data only.
- Update `README.md` when behavior, shortcuts or defaults change.
- Never commit captures, recordings, logs, personal paths, credentials or `.env` files.

## Community standards

All contributors are expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md). By submitting a pull request, you agree that your contributions will be licensed under the [MIT License](LICENSE).
