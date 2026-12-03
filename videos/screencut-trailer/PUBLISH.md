# Publishing ScreenCut as open source

Prepared on 2 Dec 2026 by the round-2 design sub-agent. This is a report: nothing was deleted, rewritten, pushed or published, and no repository settings were changed. The owner gives the go-ahead for every step under "Publish steps".

This file sits inside the repository, so it names private details by kind and location only (for example `C:\Users\<account>\…`), never by value.

## Verdict

Not ready to publish as it stands. Three findings block a public push of the current history; the rest are small.

1. **Private desktop content in committed screenshots** (browser tabs, local folder names).
2. **General Sans font files in the history**, under a licence that forbids redistribution.
3. **The owner's personal Gmail address on every commit.**

All three are solved at once by publishing a fresh history (one commit built from a cleaned tree, under a GitHub noreply address). Option A below does that; option B keeps the history and accepts findings 2 and 3.

## Scope of the audit

- **Branches** (what a push would publish): `main`, `feat/v1`, `feat/vellum-neutral`, `feat/obsidian-press`, `feat/horizon`, `feat/premium` and `feat/screencut-launch-trailer`, 28 commits in all. Every other branch is already merged into `feat/screencut-launch-trailer`.
- **T3 Code checkpoint refs** under `refs/t3/orchestration-v2/checkpoints/*` (72 commits). These snapshot the working folder, untracked files included. They exist only in this local clone and are not branches.
- **The remote:** `origin` is the private repository `UnifiedOblivion/screencut` (lowercase name), created 26 Nov 2026, holding only `Initial commit` (f3d6363) on `main`. It has no releases.
- **Methods:** every line ever added on a branch (`git log -p --branches`) scanned for API keys and tokens (OpenAI/ElevenLabs-style `sk-`/`sk_`, GitHub, AWS, Google, Slack, private-key blocks, bearer tokens, key and password assignments, named env keys), email addresses, Windows and POSIX user paths and private IPs; commit metadata and messages read; every image any branch ever carried (42 unique, files and base64 inside `docs/*.html`) looked at, plus frames from the walkthrough video; `.env` and `keys` traced through all refs.

## Findings

| # | Severity | Finding | Where | Recommended action |
| --- | --- | --- | --- | --- |
| 1 | High | **Personal browsing in screenshots.** A browser's vertical tab list shows the owner's open tabs: store and game-sale pages, searches, dashboards, a state business registry. | `docs/verification/ui/1-overlay-hint.png`, `2-overlay-window.png`, `3-overlay-region.png` | Replace with captures over the sample pages, or crop to the overlay. **Re-shot in round 4** (commit a053a2f): the same overlay states over the Harbor Desk sample page on the release build. The old pictures stay in the history, so option B would still publish them. |
| 2 | High | **Local folders in screenshots.** A file manager lists folders and drives on this PC (project folders, an archive folder, a downloads folder, drive names). | `docs/verification/mixed-dpi-overlay.png`, `mixed-dpi-overlay-rel0.png`, `mixed-dpi-overlay-rel2.png`, and the same picture embedded at the top of `docs/verification.html` | Replace or crop. **Re-shot in round 4** (commit a053a2f): DISPLAY2 at 150% and at 100% again, with a sample page's window on a plain backdrop in place of the file manager; `fig-mixed-dpi.jpg` and the embedded picture follow, and the figure's alt text now names a sample page's window. Old pictures stay in the history (see row 1). |
| 3 | High | **General Sans font files in the history.** `src/assets/fonts/GeneralSans-500.woff2`, `-600`, `-700` were added in d0ba79a and removed in 6d09437. General Sans is under the ITF Free Font License, whose section 02 says the font may not be "made available to any other person or entity … through another font website, font library, marketplace, repository … publicly accessible servers" (fontshare.com/licenses/itf-ffl, read 2 Dec 2026). Pushing the history publishes those files. | commits d0ba79a … 6d09437 | Publish a fresh history (option A), or rewrite the history to drop the files before pushing. |
| 4 | Medium | **Personal email on every commit.** All 28 branch commits are authored and committed with the owner's personal Gmail address. A public push makes it visible on every commit. | commit metadata | Option A commits under the GitHub noreply address `82561906+UnifiedOblivion@users.noreply.github.com`. Either way, set that address in `git config user.email` for this repository and turn on GitHub's "Block command line pushes that expose my email". |
| 5 | Medium | **Windows account name in screenshots and video.** Settings shows `C:\Users\<account>\Pictures\ScreenCut` and `…\Videos\ScreenCut`. | `docs/premium.html` (embedded Settings shots of "After a capture" and "Recording"), `docs/verification/ui/8-settings.png` (both versions in history), `docs/premium.media/walkthrough.mp4` at about 96–98 s | Re-shoot with folders set to a neutral path, or blur the field, or accept (it is the account name only). **Re-shot in round 4** (commit a053a2f) with the folders at `C:\ScreenCut\Pictures` and `C:\ScreenCut\Videos`: both Settings shots, `ui/8-settings.png` and the whole walkthrough (re-recorded, 1:55, poster re-embedded). Old versions stay in the history (see row 1). |
| 6 | Medium | **Local paths with the account name in text.** | `docs/verification/latency.log` (8 lines naming saved capture files), `videos/screencut-trailer/footage/film.ps1` line 9 (the release build's path), `videos/screencut-trailer/footage/mix.mjs` line 4 (default path to the Vellum trailer folder) | Replace with `%USERPROFILE%`-relative paths or a required argument. **Trailer scripts done in round 3** (commit 3219029: film.ps1 uses `%USERPROFILE%`, mix.mjs takes an argument or the home folder); `latency.log` stays with the owner. **`latency.log` done in round 4** (commit 770eeed): its 8 paths now read `%USERPROFILE%\Pictures\ScreenCut\…`. |
| 7 | Info | **`keys` file.** Untracked in the main checkout (14 bytes; contents not read). It was never committed to a branch or to the remote (its blob is unreachable from every branch and from `origin`). It **is** stored in 24 local T3 checkpoint commits under `refs/t3/…` (blob 0b9912e5…). This branch now ignores `/keys` and `.env.*`. | main checkout; local `refs/t3/*` | Push named branches only. Never use `git push --mirror` or push `refs/t3/*`. If the file holds a credential, consider moving it outside the repository folder. |
| 8 | Info | **`.env`.** No `.env` file appears in any ref. `.gitignore` covers `.env` and (now) `.env.*`. | | None. |
| 9 | Info | **No secrets in the branch history.** No pattern above matched any line ever added on a branch. The only email-shaped match was `128x128@2x.png`. | | None. |
| 10 | Low | **Someone else's public GitHub page in screenshots.** Several verification shots capture github.com/storytold/artcraft (its file list and contributors' avatars). Public content, but not ours. | `docs/verification/fig-*.jpg`, `ui/4`–`7`, embedded in `docs/verification.html` | Optional: re-shoot on the sample pages. **Re-shot in round 4** (commit a053a2f): `fig-*.jpg` and `ui/4`–`7` now show the sample page; they show the current release build's thumbnail and editor, not the 26 Nov build the UI review saw. |
| 15 | High | **General Sans inside the docs.** The house block `<style id="house-assets">` embeds General Sans as base64 `@font-face` data in the current tree, which publishes the font under the same licence as row 3. Found in round 4. **Resolved (owner's choice, 3 Dec 2026):** the two General Sans `@font-face` rules are stripped from all three docs (35,182 bytes each), and the house-assets note says why. Headings fall back to the next font in `--sans` (Segoe UI Variable on Windows). check-density still passes on premium.html. Never re-run `house-sync.mjs --assets` on the public copies. | `docs/premium.html`, `docs/research.html`, `docs/verification.html` | Done. Option A keeps the older, font-carrying versions out of the public history. |
| 11 | Low | **Geist licence text missing.** `src/assets/fonts/Geist-latin-wght.woff2` is OFL-licensed; the OFL asks that the licence travel with the font. | `src/assets/fonts/` | Add Geist's `OFL.txt` beside the font. **Done in round 3** (the text @fontsource-variable/geist 5.3.0 ships). |
| 12 | Low | **Link to a sibling repository.** `DESIGN.md`'s front matter points to `../vellum/DESIGN.md`, which will not resolve in the public repository. | `DESIGN.md` line 4 | Link to github.com/UnifiedOblivion/Vellum/blob/main/DESIGN.md. **Done in round 3.** |
| 13 | Low | **The trailer project is in the repository.** `videos/screencut-trailer` holds the trailer's scripts, docs, call ledger and transcripts (media are gitignored). It names the ElevenLabs voice ID, an identifier, not a credential. | `videos/screencut-trailer/` | Keep it (it documents how the film was made) or leave it out of the public tree. |
| 14 | Info | **Sample data by design.** The ticket in the trailer and docs uses example.com, a 555 number, the 4242 test card and `sk-test_…fakeKEY…`; the chart says "sample data". | | None. |

### Release, signing and deploy workflows (not copied)

- Vellum's `.github/workflows/release.yml` builds and **signs** the NSIS installer with `tauri-apps/tauri-action` (secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) and drafts a GitHub Release with the installer, signature and `latest.json`. It was not copied. ScreenCut has no updater plugin or signing key yet, so it would need adapting before use.
- Only `.github/workflows/ci.yml` was added: `npm ci`, `svelte-check --threshold warning`, `npm run build`, `cargo test --lib` on `windows-latest`. Run locally on 2 Dec 2026 against the same sources: svelte-check 0 errors and 0 warnings over 118 files; the Vite build succeeded; Rust unit tests 14 passed, 0 failed.

## Publish steps

Run from the main checkout after merging the reviewed branch, with the owner's go-ahead. Commands assume Git Bash and the GitHub CLI signed in as UnifiedOblivion.

### 1. Clean the tree (owner's call on each finding)

Resolve findings 1, 2, 5, 6 (and 10–12 if wanted) on a branch and commit. The GIF bug is fixed (commit 33755d7, verified with a real 960 × 491 recording on the release build), and its "Known issues" line is gone from CHANGELOG.md.

### 2. Build the installer

```sh
npm ci
npm run tauri build
# → src-tauri/target/release/bundle/nsis/ScreenCut_0.1.0_x64-setup.exe
```

### 3. Prepare the public branch

**Option A, fresh history (recommended; resolves findings 3 and 4):**

```sh
git config user.email "82561906+UnifiedOblivion@users.noreply.github.com"
git switch --orphan public-main
git checkout feat/screencut-launch-trailer -- .     # or the cleaned branch from step 1
git status --short                                  # confirm keys, .env and media are absent
git commit -m "ScreenCut 0.1.0"
```

The remote's `main` holds only `Initial commit`, so this push replaces it:

```sh
git push --force origin public-main:main
```

**Option B, keep the history (publishes findings 3 and 4):**

```sh
git push origin feat/screencut-launch-trailer:main  # fast-forwards over Initial commit
```

Push only this one ref. Do not use `--mirror`, and do not push `refs/t3/*` (finding 7).

### 4. Name, describe and open the repository

```sh
gh repo rename ScreenCut --repo UnifiedOblivion/screencut      # optional: the README and trailer write "ScreenCut"; GitHub matches either case
gh repo edit UnifiedOblivion/ScreenCut --default-branch main \
  --description "Screenshots and screen recording for Windows 11. Free and open source." \
  --homepage "https://github.com/UnifiedOblivion/ScreenCut/releases/latest"
gh repo edit UnifiedOblivion/ScreenCut --visibility public --accept-visibility-change-consequences
gh api -X PUT repos/UnifiedOblivion/ScreenCut/private-vulnerability-reporting   # SECURITY.md and CODE_OF_CONDUCT.md point here
```

### 5. Tag and release v0.1.0 with the installer and the trailer

The README's trailer link expects an asset named exactly `screencut-trailer.mp4`, so copy the render under that name first (`gh release create` treats `#text` after a path as a display label, not a file name).

```sh
cp videos/screencut-trailer/renders/screencut-main.mp4 /tmp/screencut-trailer.mp4
sed -n '/^## v0.1.0/,$p' CHANGELOG.md | tail -n +2 > /tmp/screencut-notes.md
git tag -a v0.1.0 -m "ScreenCut 0.1.0"
git push origin v0.1.0
gh release create v0.1.0 --repo UnifiedOblivion/ScreenCut --title "ScreenCut 0.1.0" \
  --notes-file /tmp/screencut-notes.md \
  src-tauri/target/release/bundle/nsis/ScreenCut_0.1.0_x64-setup.exe \
  /tmp/screencut-trailer.mp4
```

### 6. Check before posting

- The README renders: badges (the release badge needs the release), the download button, the trailer cover and its link.
- https://github.com/UnifiedOblivion/ScreenCut/releases/latest offers `ScreenCut_0.1.0_x64-setup.exe`, and https://github.com/UnifiedOblivion/ScreenCut/releases/download/v0.1.0/screencut-trailer.mp4 plays.
- The CI workflow ran green on `main`.
- Then post with `screencut-0.1.0-upload.zip` (captions in SOCIAL.md).
