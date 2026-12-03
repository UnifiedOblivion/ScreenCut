# Competitor facts in the trailer

Round 2 added two beats modelled on the Vellum v5.3 trailer: a price ladder (main 28.57–33.57 s, Reels 9.15–13.55 s in the round-6 cuts) and a feature grid (main only, 33.57–37.97 s). SPEC.md has the full timeline. Every fact below was read on the vendor's or project's own page on **2 Dec 2026** (live fetch, Firecrawl `maxAge: 0`, or `gh api`). No competitor logo or interface appears, and the film makes no speed or memory comparison: the only measured figures (15.1 MB, 14.6 ms, and recording CPU of 1.7% still and 8.5% in motion) describe ScreenCut alone.

The rule for the grid: a cell gets a check when the product's own README or docs list the feature, and a dash otherwise. The footnote says "Dash: not listed", so a dash never claims a product can't do something. Where a product lists something close to a row but not the row itself, the cell stays a dash and the reason is written below.

## Price ladder

On screen: "What it costs per year", Snagit $39 / year, PicPick Pro $36 / year, ScreenCut $0, "Free and open source. For home and work. MIT licence." Footnote: "Yearly list prices before discounts, 2 Dec 2026: techsmith.com, picpick.app".

Both prices are the yearly list price, so the two rows use the same billing period. Both pages showed a lower first-year or sale price on the day; the film uses the list price and says so.

| On screen | Source | Quoted passage (2 Dec 2026) |
| --- | --- | --- |
| Snagit $39 / year | https://www.techsmith.com/store/snagit | "$39.00 $33.15 first year" … "per user per year billed yearly" ($39.00 is the list price, struck through beside the first-year price) |
| PicPick Pro $36 / year | https://picpick.app/en/pricing/ | Professional: "$36" struck through beside "$30" "per year" ($36 is the list price) |
| ScreenCut $0, MIT | `LICENSE` in this repository | "MIT License … Copyright (c) 2026 UnifiedOblivion and ScreenCut contributors" |

### Free tiers (not on screen)

- **PicPick** has a free tier: Home, "Personal, non-commercial use only"; the page also says "Personal use is always free. Pro enables commercial and business use" and "You can choose between a subscription or a lifetime license. The lifetime option is a limited-time offer." The film therefore says ScreenCut is free "at home and at work" and names the paid tier ("PicPick Pro"), never PicPick as a whole.
- **Snagit** lists no free plan on its store page.

## Feature grid

On screen: "Free screenshot tools on Windows", columns ShareX, Greenshot, Flameshot, Snipping Tool, ScreenCut, with the legend "– Not listed" beside the column names (round 5). Footnote: "From each app's README or docs, 2 Dec 2026. Dash: not listed."

| Row | ShareX | Greenshot | Flameshot | Snipping Tool | ScreenCut |
| --- | :---: | :---: | :---: | :---: | :---: |
| Drag the thumbnail into any app | ✓ | – | – | – | ✓ |
| Find private details for you | – | – | – | ✓ | ✓ |
| Pin a capture on top | ✓ | – | ✓ | – | ✓ |
| Record the screen | ✓ | – | – | ✓ | ✓ |
| Add a background for posting | ✓ | – | – | – | ✓ |

Versions current on the day (`gh api repos/<repo>/releases/latest`): ShareX v22.5.0 (26 Nov 2026), Greenshot v1.3.328 (19 Oct 2026), Flameshot v15.0.0 (7 Nov 2026). All three are GPL-3.0. Snipping Tool is Microsoft's built-in app.

### Sources for each cell

**ShareX** ([README](https://github.com/ShareX/ShareX/blob/develop/README.md), [changelog](https://getsharex.com/changelog), [image beautifier](https://getsharex.com/docs/image-beautifier))

- Drag ✓: changelog, ShareX 13.5.0: "Added drag and drop file support to toast notification"; ShareX 13.0.0: "File thumbnails can be dragged to copy file to Windows Explorer or another application".
- Find private details –: the README says "Sensitive information can be hidden with blur, pixelate or smart eraser tools before a screenshot is shared." That is hiding by hand, not finding, so the cell is a dash.
- Pin ✓: README tool list: "Pin to screen".
- Record ✓: README: "Screen recording" and "GIF screen recording".
- Background ✓: README tool list: "Image beautifier"; its page: "The image beautifier opens an image in the ShareX image editor with the background tools ready to use."

**Greenshot 1.3** ([README](https://github.com/greenshot/greenshot/blob/main/README.md), [capture guide](https://github.com/greenshot/greenshot/blob/main/docs/capture-user-guide.md))

- The README's key features: "Quickly create screenshots of a selected region, window or fullscreen." and "Easily annotate, highlight or obfuscate parts of the screenshot." The capture guide adds text capture: "Greenshot reads the text on the screen with the text recognition of Windows". None of the five rows is listed for 1.3, so every cell is a dash.
- Not counted: Greenshot's documentation for 1.4, which "is in development on the `main` branch", describes "Redact Text … finds text with OCR and covers every match" and a viewer "to keep it on top of other windows". Those would turn two Greenshot cells into checks once 1.4 is released; re-check before reusing the grid.

**Flameshot** ([README](https://github.com/flameshot-org/flameshot/blob/master/README.md), [key bindings](https://flameshot.org/docs/guide/key-bindings/))

- The README's features: "Customizable appearance.", "Easy to use.", "In-app screenshot editing.", "DBus interface.", "Upload to Imgur." Its key table lists "Set Pixelate as the paint tool" (by hand).
- Pin ✓: key bindings page: "# Capture the region, copy to clipboard and at the same time write to file and pin the image" above `flameshot gui --clipboard --pin --path ~/Pictures`.
- Drag, find private details, record and background: not listed, so dashes.

**Snipping Tool** ([Use Snipping Tool to capture screenshots](https://support.microsoft.com/en-us/windows/apps/use-snipping-tool-to-capture-screenshots), page updated 26 Nov 2026)

- Record ✓: "Video snip | Capture a video clip of a rectangular selection of any part of the screen you like."
- Find private details ✓: "use the tools to Copy all text or to Quick redact any email addresses or phone numbers in the snip."
- Drag, pin and background: not listed on the page, so dashes.

**ScreenCut** (this repository's `README.md`, Overview)

- Drag ✓: "drag it straight into Slack, a browser, a document or a folder."
- Find private details ✓, Pin ✓, Record ✓: "pin a capture on top of every window, … find and cover private details, and record the screen as MP4".
- Background ✓: "a crop that can be widened again and a background for posting."

## Product research

The product team's research in `../../docs/research.html` informed the decision to show the thumbnail landing in a second application. It is not quoted on screen.
