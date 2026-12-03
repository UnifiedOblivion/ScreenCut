# Security Policy

## Reporting a vulnerability

Do not report security vulnerabilities through public GitHub issues or pull requests.

Use GitHub's private vulnerability reporting (**Security › Advisories › Report a vulnerability** in this repository) to send details privately to the maintainers.

Include:

- A clear description of the vulnerability and its impact.
- Step-by-step reproduction instructions or a minimal proof of concept.
- The affected ScreenCut version or commit SHA and your Windows 11 build.
- A suggested mitigation or patch, if you have one.

Maintainers review private reports, confirm reproduction, and coordinate disclosure before publishing details.

## Supported versions

Security fixes land on `main` and ship in the next release. Verify that the issue reproduces on the latest release or `main` commit before reporting.

## Security architecture

ScreenCut is a local Windows 11 desktop app with no ScreenCut server:

- **No network:** the Rust core and the interface make no network requests. The webviews run under a content security policy that allows only the app's own pages and its local capture protocol (`src-tauri/tauri.conf.json`).
- **Text recognition:** copy-text and finding private details use Windows' own OCR on the PC.
- **Captures on disk:** working copies of captures (the original, the current image, a thumbnail and the editor's annotations) live in `%LOCALAPPDATA%\ScreenCut\captures` and are cleared after the time set in **Settings › History** (a week by default, 500 at most). Saved captures go to `Pictures\ScreenCut` only with **Save to a folder** on; recordings go to `Videos\ScreenCut`.
- **Logs:** `%LOCALAPPDATA%\ScreenCut\screencut.log` records timings and errors only, never the contents of a capture or recognised text.
- **Settings:** `%APPDATA%\ScreenCut\settings.json` holds preferences and shortcuts; it stores no credentials.
- **Installer:** the 0.1.0 installer is not code-signed yet. Download it only from this repository's Releases page.
