---
name: ScreenCut
description: Screenshots for Windows 11 that you capture, edit and drop in one motion.
inherits: Vellum (../vellum/DESIGN.md), 0.2.0 "Obsidian Press" with the "Horizon" direction (2026-11-30), tokens copied unchanged into src/styles/tokens.css
colors:
  # Vellum's tokens are used as-is; these are ScreenCut's additions.
  stage: "{colors.bg-well}"
  overlay-dim: "rgba(6, 6, 7, 0.46)"
  ink-rose: "#ff4d5e"
  ink-amber: "#ffb224"
  ink-mint: "#2fd47b"
  ink-blue: "#3d8bff"
  ink-violet: "#8b78ff"
  ink-white: "#ffffff"
  ink-black: "#111118"
rounded:
  thumbnail: "10px"
  loupe: "12px"
  tool: "6px"
---

# Design System: ScreenCut

## Overview

ScreenCut is the second OblivionForge tool and wears Vellum 0.2.0's "Obsidian Press" in its "Horizon" direction so the two read as one family: an ink ground (#060607) under one faint overhead light, panes that are a gradient and hairlines (never glass) with the light caught on their top edge, a 44px top bar that carries the page's one title, bevels that vanish on press, hover-reveal scrollbars, pearl-white controls whose faces fall off from lip to foot, the pearl primary as a lit cap, fields that sit below the surface, sculpted keycaps, soft rectangles instead of circles, Geist for the interface and Geist Mono for figures that are data. The tokens are copied into `src/styles/tokens.css` without edits (Vellum's Literata is left out: ScreenCut has no transcripts); `app.css`, the switch, the segmented control, the keycaps and `lib/tip.ts` are Vellum's. Vellum's halftone does not appear: it belongs to data and first impressions, and every ScreenCut surface is a working one (the overlay, the card, the editor, Settings).

Vellum's **One Colour Rule**, **Pearl Rule** and **Shape Rule** hold. Marks and controls are soft rectangles: `--r-soft` 5px for marks of 20px and up (swatches, switch tracks, the card's close button), `--r-soft-md` 3px for 12–19px (switch thumbs), `--r-soft-sm` 2px under 12px (scrollbar thumbs). ScreenCut draws no capsule; round survives only in what you draw on a capture (an ellipse, a step number). The main colour (`--live*`, violet) means only that something is live: the window being targeted and the region being drawn in the overlay, the shortcut recorder while it listens, the thumbnail's Editing chip while the editor is open, and the ring when an edit lands. Every control is pearl or neutral: the primary button, the on switch, focus rings, the current tool, the chosen ink and the selection handles. Success is white with a drawn check; rose fails, amber warns.

The difference is what each app puts in front of you. Vellum shows your words; ScreenCut shows someone else's interface, so its surfaces step back further and its marks must read on any screenshot.

## Mark

"Forged Shutter": a forged two-leaf pearl display monolith sheared cleanly along a 45° laser plane on pure black (`#000000`, zero purple background wash). The lifted top-right wing ignites in OblivionForge's live violet current (`#cbc2ff → #7f6ee6 → #5342b8`), dissolving rightward into graduated slats in Vellum's OblivionForge slat language while three 45°-beveled energy slats trail across the open viewport. Small titlebar sizes (`< 26px`) use a bold 3-slat wing flank for crisp DPI rendering; larger tiles use the full fine slat rhythm. On arrival the two forged blades seat together, the violet wing lifts outward along 45°, and the three trailing slats sweep across; hovering a `.mark-host` sweeps a single pearl glint across the slats into the wing.

## Where ScreenCut departs from Vellum, and why

| Surface | Vellum | ScreenCut | Reason |
|---|---|---|---|
| Capture overlay dim | none | `bg-well` at 46% | The frozen desktop must stay readable while the target is unmistakable. 46% keeps text under the dim legible and the lit window clearly brighter. |
| Window highlight | none | 2px `live-2` rim inside the window edge, `live` 7% wash, a 2px `live` 28% line outside | Targeting is live. A rim drawn inside never hides pixels outside the capture; the wash and outer line carry it on white pages where a thin line alone disappears. |
| Region edge | none | 1px `live-pale` just outside the selection; snapped edges `live-2` | Precision: the border never covers a captured pixel. |
| Guides | none | 1px white 30% beside 1px black 21% | A light-over-dark pair reads on white documents and black terminals alike. |
| Chrome over a capture | 4% fills, 8–11.5% rims | opaque `bg-menu` with a 12–22% white rim and the menu shadow (thumbnail buttons, editor chips, overlay pills, loupe, hint) | Vellum's translucent control fills vanish over a bright screenshot. |
| Selection handles | pearl | pearl with an ink keyline (white handles stroked `#09090b`, a white dash over a dark line) | Pearl alone disappears on a white page; the keyline holds it on both. |
| Thumbnail rim | `border` | hairline at rest, white 33% on hover, a `live-2` rim and `live` ring when an edit lands | The card is the one always-on-top thing; it should only call for attention when touched or changed. The edit landing is live. |
| Annotation inks | status colours; no green or teal anywhere | seven saturated inks, mint among them | Annotations sit on arbitrary screenshots and need full saturation; violet is the brand's own, rose leads because it is the convention for callouts. Mint stays because a green tick for "right" is a convention people annotate with: like a brand logo it colours content on someone else's interface, never ScreenCut's own state. (Open for the owner: Vellum 0.2.0 bans green outright.) |
| Editor stage | ink under the overhead light | `bg-well` with no light, edge to edge under the strips | The screenshot is the lit object; the stage is the deepest step, unlit, so the capture carries the light. |
| Top bar | the page's title only (the rail carries the brand) | the 20px mark, then the title | ScreenCut has no rail, so the mark identifies the app in the bar itself. |
| History | a list of dictations by day beside an inspector | the same split, but the list is a grid of thumbnails | A capture is recognised by its picture, not its first words. |
| Native toast | Vellum's toast in the webview | the same panel drawn natively (Direct2D), bottom centre of the pointer's monitor | Copy text, the colour picker and the self-timer finish with no window open. |

## Components

### Capture overlay (native, Direct2D)
- Frozen desktop, dimmed outside the focus rectangle. The highlight glides 90 ms (`--ease-out`) between windows on one monitor and jumps across monitors so it never streaks over a bezel.
- Badge on the highlighted window: name in `text`, size in `text-2`, on an opaque `bg-menu` tag (radius 7, a tooltip's soft rectangle) with a white 22% rim.
- Region: white corner brackets, a size tag under the bottom-right corner, snapped edges lit while they hold.
- Loupe: a 15 × 15 pixel grid at 8×, the pointer's pixel ringed white-in-black, an info strip with position, a colour swatch and its hex value. Radius 12px, `bg-menu`, white 13% rim.
- Opening hint: a `bg-menu` panel with a white 12% rim and top bevel, Vellum's sculpted keycaps (`#25252a` → `#1a1a1e`, white 13% rim, top light, dark lip) for Drag, Click, the full-screen key, copy text, pin and Esc (an unbound key is left out; the colour key lives on the loupe), bottom-centre, fading out after 2.6 s or on the first drag.
- Text is Geist, loaded by DirectWrite from the app's own font file as one typographic family (falls back to Segoe UI Variable).

### Thumbnail (native, layered window)
- At most 368 × 208 px, at least 160 × 104, radius 10px, a soft drop shadow. Bottom corner of the monitor captured on, 16px from the work area; up to three stack upward 10px apart.
- Enter: 240 ms, slides 24px from the edge, scales 0.94→1, fades in. Leave: 170 ms on `--ease-in`.
- Hover: 1.5% lift, a brighter white rim, a dark scrim at the foot with Copy and Save (opaque `bg-menu` buttons with a white rim and top lip; `bg-pressed` under the pointer) and Edit (the pearl cap's white top edge and shaded foot, drawn as solid lines because a gradient brush cost the process about 4 MB, and a dark keyline), and a 22px close button top-right, a soft rectangle (radius 5). The countdown is a white hairline on a dark track along the foot, as on Vellum's toasts; hovering pauses it and leaving gives back at least 3 s.
- Picked up: the card sinks to 94% and 45% opacity while the OS drag image follows the pointer from where it was grabbed. Dropped: a white check is drawn on with "Dropped" on a toast-shaped badge (radius 10), then the card leaves (hold Alt to keep it). Cancelled: it springs back on `--ease-tactile`.
- While the editor is open the card shows an "Editing" tag (radius 6; the main colour's wash and rim, `live-pale` label) and does not count down.

### Editor (webview)
- The window is ink under the overhead light. Vellum's 44px top bar, unfilled on it, with a `border-subtle` foot: the 20px mark, the title "Editor" (14px 600) and, a step back after a `/`, the capture's name, then grouped actions — Undo/Redo, Before/After Compare, Copy text and Pin to screen, Copy and Save (`.btn.sm`), Done (pearl cap) — a 1×16px divider and the caption buttons (Copy, Save and Compare collapse to icons below 960px so the caption buttons always fit).
- Below the top bar sits an 88px left tool rail (`bg-rail`, `border-subtle` right edge) beside the context strip and stage, matching Settings' rail architecture. Tools are organized into labeled recessed wells (`bg-well`, `border`, 2px padding): a full-width Select button at the top, then **Shapes** (Arrow, Line, Rectangle, Ellipse), **Markup** (Pen, Highlighter, Text, Numbered step), **Focus** (Spotlight, Redact) and **Canvas** (Crop, Background). The active tool takes the raised `bg-raised` thumb with a white 11% rim and top bevel; tooltips open to the right so they never obscure neighbouring tools. Every key comes from Settings → Shortcuts, and every tooltip shows the key as it is set.
- A 40px context strip sits above the stage: an active tool or selection pill, ink swatches (1–7, 22px soft rectangles, the chosen one ringed pearl in the same shape), three sizes in a recessed well, a live Next step preview badge for Numbered step, Filled / Label toggles, the Pixelate / Blur / Solid segmented control and "Find private details", Duplicate and Delete for a selection; crop instructions with Cancel and Crop while cropping; and a Split / Original / Edited toggle while comparing before and after. Chosen sizes and toggles are raised thumbs, as the tool rail.
- Coloured drawing tools (pen, arrow, line, rectangle, ellipse, highlighter, numbered step) leave finished marks unselected so you can immediately pick another ink or size and draw elsewhere without recolouring the previous mark; Delete, Arrow nudge, Duplicate, Esc and switching to Select still reach the mark just drawn. Pressing any mark's line selects it for moving, resizing or restyling; the pen draws over any mark it starts on (tapping selects) and curves smoothly through its points.
- Numbered steps count independently per ink colour: placing red 1–3 and switching to blue starts back at blue 1 while red 1–3 stay displayed; removing or recolouring a step renumbers each colour's sequence.
- Text notes support both quick click-to-type labels and drag-to-size note boxes, with eight directional resize handles available both while typing and when selected; resizing width wraps text cleanly and resizing height adjusts the box without clipping lines.
- Before & After comparison (`\` or Compare in the top bar) overlays a draggable split curtain (plus full Original / Edited toggles) directly over the stage using the already-loaded original bitmap with zero extra canvas allocation. Settings → After a capture → "Keep original when edited" optionally preserves the untouched original file in the save folder alongside a `(edited)` sibling copy.
- The highlighter keeps an ink of its own (Amber first) from five swatches: it multiplies, so White and Ink would leave no highlight. Going between it and the other tools needs no swap.
- The strip shows the selected mark's own ink, size and toggles, and the size keys step from there. The drawing tool, inks, size, toggles and redaction style last used are kept in the web view's storage (Select, Crop and Background are visits, not what a capture opens on), so the next capture opens as the last one was left (a first run opens on Arrow, Rose, Medium).
- Spotlight dims everything outside the boxes you draw (6% ink at 62%), computed as a grid of cells so overlapping boxes never dim twice. Annotations draw over the dimming; a highlighter multiplies, so outside the light it darkens with the image it marks.
- Background: a None swatch (an empty well, struck through) and six fills as 22px swatches (Ink, Pearl, Dusk, Ocean, Mint, Ember: two-stop 135° gradients, content colours like the inks), then Tight / Medium / Wide padding (4, 8, 12% of the longer side) and Rounded and Shadow toggles. The frame is part of the document, so it exports, undoes and can be removed like any edit.
- Find private details reads the capture with Windows' own text recognition, on the PC, and covers emails, phone and card numbers (Luhn-checked), API keys and IP addresses with ordinary redact boxes, each still adjustable. Copy text leaves out words that are cropped away or redacted.
- Floating chips on the stage: output size (bottom-left) and zoom (bottom-right), 28px opaque `bg-menu` panels.
- Toasts are Vellum's: radius 10 on `bg-menu`, a bare 14px glyph (white check, rose alert), the line, and a 1px life hairline that runs out over the toast's 1.8 s (one transform; hidden under Reduced motion).
- Tooltips are Vellum's bubble through `lib/tip.ts`: `title` names the control and `data-tip-keys` draws its key as keycaps.

### Settings (webview)
- Vellum's 44px top bar: the mark and the page's one title, "Settings", with "Try it" (the pearl cap, 28px) as the page's action; the close button reads "Close to tray".
- Vellum 0.2.0's settings layout in a 920 × 720 window: a 196px sub-nav (a "Find a setting" field, then six 30px section rows lit with `--rail-row-*`, the capture shortcut at its foot) beside one section, centred at 720px, which opens on Vellum's section head (20px 650 title, a `text-2` lede). The top bar's quiet second word is the section's name. Sections: Capturing, After a capture, Recording, Shortcuts, History, General.
- "Find a setting" matches every row by its label and other words; Enter or a click opens the section and lights the row with a pearl rim for 1.8 s. Ctrl+F or / focuses it.
- Groups are Vellum's panes: a `text-2` group title above one pane (the `--pane` gradient, a `border` rim with a `--border-lit` top edge) with `border-subtle` hairlines between 50px rows (44px for the three dozen key rows). The Print Screen tip and the fixed-keys row are recessed `bg-well` rows.
- Shortcuts: Anywhere in Windows (ten actions, five set by default), While capturing (six), In the editor (tools, editing, output, view). Every one can be changed or cleared; a clash (the same key twice in one place, a key fixed there, or a global shortcut that would take it first) shows under the field in rose. Reset all puts every key back.
- The shortcut recorder is the one live control: while it listens it takes the main colour's wash, a 75% rim and a 3px ring. A key inside ScreenCut shows one ghost key, since a single key is allowed there.

### History (webview)
- A 980 × 700 window, created when opened and destroyed when closed. Vellum's top bar with the count as its second word and Clear history (quiet; it asks once more as a rose solid button) as its action.
- Vellum's filter chips (All, Screenshots, Recordings with counts; the chosen chip is the pearl cap) and a search field over a split: the grid on the left in Vellum's sticky day groups, the inspector on the right.
- The grid: 16:10 wells holding the 480 × 300 thumbnails, fetched only as they scroll into view; a recording carries its length on a dark plate; the chosen one takes a pearl ring (the ink swatch's). Arrows walk the grid, Enter opens, Delete deletes with a 6 s Undo on Vellum's toast.
- The inspector: kind and time, an Edited / Original toggle for edited screenshots, the capture at full size on the stage well as a lit object, its name, size, format and state, then Edit (or Play), Copy, Pin, Copy text, Thumbnail (brings the card back to drag) and Show in folder.
- Empty states are Vellum's open-canvas empty state: the glyph's tile with two blank cards fanned behind it.

### Pins (native, layered window)
- A capture floats on top of every window with the thumbnail's radius (10px) and shadow, a white rim and a dark 1px keyline outside it, so its edge holds over a white page. Drag to move; the wheel zooms about the pointer (snapping at 100%); Ctrl+wheel sets opacity (20–100%); double-click toggles 100% and 50%. A close mark appears on hover, and a readout chip names the zoom or opacity while it changes.
- Its menu: Copy, Save to folder, Edit, Opacity, Actual size, Lock (clicks pass through; the tray's Unlock pins brings them back), Close, Close all pinned.

### Recording (native)
- The region is drawn on the capture overlay with a "Record" tag. While recording, four 2px `live-2` edges frame it and a 264 × 44 bar sits below it: the live square in the main colour (amber while paused), the elapsed time, Pause, Stop (the pearl cap) and Discard (a bin, since a × reads as closing the bar). Bar and edges are excluded from the recording itself.
- MP4 (H.264, 30 or 60 fps, AAC system sound if chosen) or GIF (15 fps, up to 960 px wide). Clicks draw a ring for 450 ms. The finished recording lands as a thumbnail with a play tag and its length; Copy puts the file on the clipboard.

### Native toast
- Vellum's toast drawn natively, bottom centre of the pointer's monitor, 72px above the foot: a bare glyph (check, alert, the picked colour as a swatch, or the timer's count), the line, a life hairline. Excluded from captures. It counts the self-timer down too; clicking it cancels.

## Motion

Vellum's thesis carries over as "capture becoming a thing you can hand on": the screen freezes in place (no open animation), the highlight glides, the card slides in from the edge, sinks when picked up and leaves after a drop. Every animation runs only while something is happening; the overlay redraws only on input, the card only while it animates or counts down. Durations are Vellum's (`--dur-fast` 120ms, `--dur-std` 160ms, `--dur-panel` 220ms). **A transition names its properties**: `app.css` sets `transition-property: none` on everything at zero specificity, as Vellum 0.2.0 does, so Reduced motion's 1ms rule never starts a transition on every element (in Vellum that cost the WebView's GPU process memory). Reduced motion (Windows' setting or Settings → Motion) turns glides, slides and fades into instant changes.

A capture lands with one sound: an SLR shutter's "ka-chk", two strikes 88 ms apart (mirror up as the shutter fires, then mirror return). Each strike is a hit and two bounces exciting a bright snap, the body's mid-range clack near 1.1–1.5 kHz and a short metallic resonance, all from filtered noise, plus a falling thump; a faint whirr runs between them and a few early reflections close it. About 200 ms in all, RMS -35.5 dBFS (peak -11.5). It is synthesised in `sound.rs` rather than shipped as a file, and Settings → Capture sound turns it off (turning it on plays it once).

## Do's and Don'ts

- **Do** keep every border of a selection outside the pixels being captured.
- **Do** give focus back to the app the user was in; the thumbnail never takes it.
- **Do** keep numbers tabular (sizes, positions, zoom).
- **Do** keep chrome that floats over a capture opaque.
- **Don't** add an animation that loops while nothing is happening.
- **Don't** use violet for annotation defaults that must read on violet-heavy screenshots; rose leads.
- **Don't** give a control the main colour: switches, focus rings, the current tool and selection stay pearl (the Pearl Rule).
- **Don't** draw a circle or a capsule for a mark or control (the Shape Rule); only annotations may be round.
- **Don't** give a page a second heading; its one title is in the top bar. Settings' section heads are Vellum's own and the one exception.
- **Don't** add halftone, a canvas or a blurred shadow to a working surface.
- **Don't** bring back Vellum's retired tokens (`--ink-*`, `--shell`, `--rule*`, `--tint-*`, `--menu-bg`, `--violet*`).
