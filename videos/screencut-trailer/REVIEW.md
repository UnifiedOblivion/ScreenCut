# Review of the first cut (commit 11fee0e)

One blind reviewer (Opus 5.5, high) watched both cuts against the Vellum v5.3 trailer. Verdict: below the bar. The GPT-6.2 Sol seat was skipped because the Codex plan hit its usage limit, and the Gemini seat was not run. The frames it extracted are in footage/review1/.

## To fix in round 2

1. **Product leaves the screen for 13 s after the hook (5.0 to 17.7 s; Reels 5.5 to 13.3 s).** Cut the name card to about 1.5 s. Move the 15.1 MB and 14.6 ms cards after the editor run, or lay them over live footage as badges. In the Reels, put the stat over the annotation footage.
2. **Recording shows nothing moving and no result (43.5 to 48.0 s).** Record visible motion, such as the chart bars animating or a window being dragged. Then show the result playing as a GIF tile and the MP4/GIF choice. Keep 2.2% CPU but label it as a side fact.
3. **Hook frame 0 reads "ht tide" and the action is too small (0 to 2 s).** Start the loupe below the title, or trim 0.3 s. Push in 1.4 to 1.6x so the selection fills the width, and thicken the outline. Bring the corner thumbnail in before 2 s.
4. **Annotations lag the narration (23.5 to 27.0 s; Reels 14 to 18 s).** Land each annotation on or just before its word. Show steps 1 and 2 and push in about 2x for 0.8 s. Reframe so the ticket title isn't cropped.
5. **"Make it yours" is a beat behind (28.1 to 32.2 s).** Name pixelation in the line or move it. Start the crop on "crop". Hold the background on "background" for at least 1.5 s.
6. **Clipped editor chrome and a muddy background shot (29.4 to 31.8 s).** Fit the whole toolbar or crop to the canvas cleanly; no half words ("e Blur", "rag the frame"). Film the background beat on a capture with no spotlight applied.
7. **The bottom third is empty and UI text can't be read on a phone (17.5 to 52.5 s).** Crop each capture to the part being acted on, scale it 1.4 to 1.6x, and push in on each payoff: the copy toast, the hex chip, the clash warning.
8. **Window snap doesn't read (18.6 to 22.0 s).** Use one window on a plain backdrop with no duplicate artwork behind it. Frame so the window border and selection visibly meet on the snap, with the whole loupe and its hex label in frame.
9. **Pin and self-timer don't read (39.5 to 44.0 s).** Pin: give the pinned capture a visible edge and move or scroll the window under it. Timer: a large 3 → 2 → 1 over a menu that would vanish without it, then the capture fires.
10. **Private sample data appears unredacted after the redaction beat (36 to 41.5 s).** After 34.5 s, film on the redacted capture or crop those rows out.
11. **Weak cover.** Build it on one clear payoff (the thumbnail drag, or the ticket on its background) with "Free · Windows 11 · GitHub". Remove the white sliver and the overhanging size badge.
12. **Small fixes.**
    - Mask the white sliver at the right edge of the frozen-screen panel (0 to 2.5 s).
    - Remove the red no-drop cursor badge from the drag (3.6 to 4.0 s).
    - Set the footnotes at 28 px or larger at 1080 width.
    - Add a version pill ("v0.1.0") to the end card.

## Declined

- **Loop the drag behind the end logo.** Declined as extra motion; the end card gets the version pill instead.
- **A "sample data" tag on the ticket.** Declined because example.com and the 4242 test card already mark the data as sample, and fix 10 keeps the real-looking rows off screen after the redaction beat.

## For the owner

- The score and the Foley clips are reused from the Vellum v5.3 trailer, so the two launches share music. A new ScreenCut score is a suggestion, not part of round 2.
- The GitHub address github.com/UnifiedOblivion/ScreenCut is provisional, and the trailer says "Free on GitHub" rather than "open source" because the repo has no LICENSE yet.

## Round 2: what was done (Opus 5.5 design sub-agent, 2 Dec 2026)

Times are in the round-2 main cut (57.0 s); SPEC.md has the full timeline.

1. **Product on screen after the hook.** The name card is 1.6 s (5.5–7.1 s) and footage follows at once. 14.6 ms and 15.1 MB ride as chips over the drop and annotation footage; in the Reels, 15.1 MB sits over the annotation footage.
2. **Recording shows motion and a result.** New take: the chart's bars animate while recording, the recording bar is pushed in 2.5×, then ScreenCut's own MP4 plays with "Saved as MP4". 2.2% CPU is a small side line. **Partly done:** no GIF tile or MP4/GIF choice, because GIF output failed twice in 0.1.0 (see below); the narration now says "Save it as a video".
3. **Hook.** The plate starts with "Night tide" clear of the loupe, shows the take at 1.11× (round 1: 0.83×) so the selection fills 91% of the width on release, and pans to the corner thumbnail by 1.85 s. **Declined:** thickening the outline, which would misrepresent the UI.
4. **Annotations on their words.** Arrow at 10.4 s, highlight at 11.9 s, step 1 at 13.1 s and step 2 at 14.4 s, against "arrow", "highlight" (12.1 s) and "number" (13.7 s); a 1.3× push-in onto steps 1 and 2 from 13.15 s; the ticket title is whole.
5. **"Make it yours" on the beat.** New line "Add a note. Pixelate a detail. Crop it, and give it a background." Each plate cuts in on its word; the background holds 2.1 s.
6. **Clean editor framing.** The note and pixelate plates are framed on the canvas below the toolbar; crop and background show the whole editor window; the background beat was filmed on a capture with no spotlight.
7. **Bottom third and phone legibility.** Captures are cropped to the part acted on (OCR 1.32×, colour 1.81×, timer 1.47×, edge up to 1.79×) and payoffs are pushed in below them: the copy toast, the hex chip, the redaction toast, the clash warning and the recording bar.
8. **Window snap.** One window on a plain backdrop; the snap is framed so the border and selection meet, with the whole loupe and hex label in frame.
9. **Pin and self-timer.** The page scrolls under the pinned capture. The menu opens during the app's own 3-2-1 pill, a large 3, 2, 1 follows the pill, and the capture fires.
10. **No unredacted data after the redaction beat.** From 21.6 s on, spotlight works on the redacted ticket, the OCR crop stops above the data rows, and the colour beat shows only the chart.
11. **Cover.** Rebuilt on the thumbnail drag with "Free and open source · Windows 11 · GitHub", all inside the 4:5 feed crop; no sliver, no size badge.
12. **Small fixes.** The sliver and the no-drop badge are cut out; every footnote is 28 px or larger; the end card has a "Download v0.1.0" pill.

**Found while filming:** ScreenCut 0.1.0's GIF recording failed twice ("The GIF encoder failed (The codec is in the wrong state.)", a 0-byte file); MP4 recording worked. The code is the WIC GIF encoder in `src-tauri/src/record.rs`. The README still offers GIF; CHANGELOG lists it as a known issue.

**Fixed since (main session):** the GIF's height was truncated while the downscale rounded, so frames came out 958 × 490 for a 960 × 490 GIF. Commit 33755d7 fixes it and adds a test. A real recording on the rebuilt release build saved a 960 × 491 GIF of 6.7 s (footage/takes/r2-record/), and CHANGELOG no longer lists GIF as a known issue.

## Round 2 review (Opus 5.5 blind reviewer, high, 2 Dec 2026)

Verdict: below the Vellum bar. Every one of the 25 grid cells and both prices match COMPARISON.md. The frames the reviewer checked are in footage/review2/.

### To fix in round 3

1. **Reels shows unredacted sample data and never covers it (Reels 8.5–10.4 s).** Use the redacted state from main 23.8–25 s, with the blurred rows and "Redacted 5 private details". That also adds the private-details feature to the Reels.
2. **The hook still doesn't land in 2 s (0–2 s, both cuts).** Put the headline on frame 0. Open on something moving that visibly stops on "Freeze", with the dim overlay snapping on, or open cold on the drop and come back to the freeze. The drop payoff should land inside about 2 s.
3. **Picture misses its words in three places.**
   - Main 1.7–3.2 s: the selection should finish on "need", and the headline should change to "Drop it here." at the cut.
   - Main 30.3 s: end the price card on "Open source too" and start the grid at about 31.4 s. Give the grid its own short line and reveal its rows one by one.
   - Reels 7.5–9.7 s: make "15.1 MB at idle." the headline while the voice says it.
4. **The proof numbers are footers nobody names.** Say the 15.1 MB figure in the main narration (for example "…in a 15-megabyte app"), or count it up and hold it, as Vellum's 72 MB beat does. Do the same, more lightly, for 14.6 ms.
5. **The cover reads as a glitch.** Use the landed drop with one cursor, or the mid-drag frame with the "Drop artwork here" text and the ghost thumbnail removed.
6. **Stray backing slabs behind the pushed-in toasts (36.6–37.6 s, 23.8–25.4 s).** Mask each inset to the toast's own rounded shape with a soft shadow.
7. **A blank white box flashes and the headline drops out at the cut to Record (about 43.5–43.7 s).** Start the inset on its first rendered frame, and bring the headline in with the footage.
8. **Push-ins cut words mid-way and show black bands (13.0, 16.0, 36.8, 40.5 and 50.8 s).** Crop to whole lines, centre the 16.0 s zoom on the canvas, and shift the Pin crop so whole list items show.
9. **Cramped grid headers (29.8–34.0 s).** Set them in the normal-width face one step smaller, or angle them, so "Greenshot" and "Flameshot" don't run together.
10. **The countdown "1" touches its "Self-timer" label (41.4–42.4 s).** Add space, or move the numeral into the panel's empty area.
11. **The saved-MP4 playback is cream (45.9–47.5 s).** Tag or correct the clip to BT.709 so it matches the footage around it.
12. **GIF now works (main session fix).** Restore the GIF half of review fix 2: show MP4 or GIF as the result, and narrate it, for example "Save it as a video or a GIF". Real GIF output is in footage/takes/r2-record/.

### Declined

- **Swap "Download v0.1.0" for "Star on GitHub".** Declined to keep Vellum's close, which the owner asked to match. Instead, the GitHub address becomes the largest line under the logo, and the narration says "Free on GitHub" before the platform line.
- **Bring the Reels end card in 1.5 s later.** Declined because it matches the reference. It is optional if the other Reels fixes free the time.

## Round 3: what was done (Opus 5.5 design sub-agent, 2 Dec 2026)

Times are in the round-3 cuts (main 62.5 s, Reels 19.8 s); SPEC.md has the full timeline, the narration with speech-to-text times and the evidence for every number.

1. **Reels shows the redacted state.** Reels 5.7–9.3 s runs on the ticket after Find private details (plate `redactr`, from walk 25.3 s, after the rows blur at 25.23 s), with the "Redacted 5 private details" toast pushed in. No unredacted row appears in the Reels.
2. **The hook lands from frame 0.** A new take (`film2.ps1 -Take hook`, `stage.html#live`): "Freeze the screen." is on frame 0 over a drifting tide, which stops dead at 0.35 s, inside the word "Freeze", as the screen freezes and the dim lands. **Partly done:** the drop lands at 3.62 s on "work" (round 2: about 4.9 s), not by 2 s; the voice needs 2.5 s for "Freeze the screen. Frame what you need." and item 3 asks for the selection to finish on "need".
3. **Picture on its words.**
   - The selection completes at 2.25 s on "need" (2.26 s), and the headline changes to "Drop it here." at the 2.55 s cut.
   - The price card holds through "Open source too" (ends 34.10 s), marking "open source" in green on "Open"; the grid starts at 34.15 s with its own line, "ScreenCut does all five." (35.64 s), reveals its rows one at a time and lights the ScreenCut column on "all five".
   - In the Reels, "15.1 MB" is the headline from 5.7 s, counting up under "Fifteen point one megabytes at idle" (6.06 s).
4. **The proof numbers are named.** A Vellum-style proof card (24.0–29.0 s): "Native Rust core.", 15.1 MB counting up and held under "Fifteen point one megabytes at idle", then "Release to thumbnail 14.6 ms" counting up and held, and "Recording a still screen 2.2% of one core" (moved here from the Record beat). The footer chips are gone.
5. **Cover.** Rebuilt on the landed drop: the artwork placed on the board, one cursor, no drag ghost and no corner thumbnail (cover/screencut.png and the README cover).
6. **No backing slabs.** The three toasts are cut out on their own rounded shape (`pill()` in plates2.py: the toast's fill, its text as holes, everything else transparent) and float with a soft drop shadow.
7. **No blank box or missing headline at the cut to Record (47.15 s).** The record and recording-bar plates start at 4.9 s in the take, when the bar is already on screen (it appears at 4.85 s). Every scene's headline is now on screen from the first frame of its cut and settles with the footage, instead of fading in.
8. **Whole lines in every push-in.**
   - Show the problem (was 13.0 s): the plate takes the capture's proportions, so every line is whole; the push-in starts below the paragraph.
   - Make it yours (was 16.0 s): note and pixelation centred on the capture's canvas, no black.
   - Copy the words (was 36.8 s): the selection at the paragraph's full line length, in a strip that stops above the customer rows.
   - Keep it in view (was 40.5 s): the list subjects show from their left edge and the pin whole.
   - Your shortcuts (was 50.8 s): re-cut from the source with whole rows from Arrow to the Pen clash and no scroll bar.
9. **Grid headers.** Normal-width Geist at 28 px (the type floor) on 150 px column centres: Greenshot and Flameshot keep 18 px apart (measured widths 131 and 133 px).
10. **Countdown.** The "Self-timer" label sits 30 px above the numerals, clear of the "1".
11. **The MP4 result is neutral.** A measured 2% blue gain on ScreenCut's own MP4: its page white renders (254.5, 254.6, 254.6), against (253, 253, 246) in round 2 and (251, 250, 251) in the recording footage beside it.
12. **GIF is back.** The round-1 take "Record the motion. Keep a video or a GIF." returns. ScreenCut's own MP4 lands with "Saved as MP4" before "video", then its own GIF (takes/r2-record, 960 × 491, from the release build with commit 33755d7) with "Saved as GIF" on "GIF". The recording subline reads "Record a region of the screen to MP4 or GIF."

**Declined list, as asked:** "Download v0.1.0" stays; the GitHub address is now the largest line under the logo (48 px against 40 px for "Free and open source"); the narration says "Free on GitHub." before "Windows eleven now. More platforms coming." in both cuts.

**Also in this round:** publish-prep findings 6 (no account name in film.ps1 or mix.mjs; film2.ps1 already used `%USERPROFILE%`), 11 (Geist's OFL.txt beside the font) and 12 (DESIGN.md links Vellum's design file on GitHub); README trailer line and SOCIAL.md updated to the 62.5 s cut. Voice: 72 credits (559 of 1,000 in all).

## Round 3 review (Opus 5.5 blind reviewer, high, 3 Dec 2026)

Verdict: narrowly below the Vellum bar. The structure, the claims and the chart are level with it: both prices, the footnotes and all 25 grid cells match COMPARISON.md, and "ScreenCut does all five" stays within the grid's footnote. The reviewer's frames are in footage/review3/.

### To fix in round 4

1. **The loupe covers the title in the hook (0.33–0.75 s, both cuts).** Start the drag below the title, at the wave's left edge, so the loupe crosses the lines and not the words. Raise the contrast between the selection and the dimmed area through the take's own dim, not a drawn outline.
2. **The editor loses its toolbar and border for 3–4 frames (main 18.10–18.20 s).** Start the background plate after the toolbar has redrawn, or hold the last crop frame.
3. **The Reels redaction never says what it is (Reels 5.7–9.3 s).** Start the plate before the blur lands so the blur happens on screen, and add a line naming the feature, such as "Finds and covers private details."
4. **The spotlight frames blurred rows, and the top line is cut (main 37.55–39.45 s).** Spotlight the "stops at 99%" sentence and the "Steps:" line, and crop to whole lines.
5. **Headlines and voice say different things.** Use the spoken phrase as the headline, so a sound-off viewer reads the feature: "Spotlight a step.", "Pick a colour.", "Pin a reference.", "Set a countdown.", "Snap to the edge.", "Find it in History." Keep the sublines. Change the voice only where a headline cannot match it.
6. **History doesn't read at phone size (main 51.4–53.2 s).** Push in about 1.5× on one recording tile and the preview pane.
7. **The Reels cut promises recording but never shows it.** Bring the end card in 1.5–2 s later and use that time for the recording bar, then "Saved as GIF", using the existing plates.
8. **The cover doesn't say "screenshot tool".** Build it on the annotated ticket with its background, or keep the drop and add the selection frame round the source. On the README cover, move the play button off the title.
9. **The OCR action isn't visible (main 39.45–40.95 s).** Let the selection finish across all three lines and hold that frame for 0.3 s before the toast.
10. **A speed figure counts up (main 26.95–27.8 s).** Scale 14.6 ms in instead of counting up, and relabel it "Screenshot ready in".
11. **The GIF inset enters mis-cropped for 2 frames (main 49.97–50.05 s).** Start it on its settled framing.
12. **COMPARISON.md line 3 has stale timecodes.** Update it to SPEC.md's times.

### Declined

None.

## Round 4: what was done (Opus 5.5 design sub-agent, 3 Dec 2026)

Times are in the round-4 cuts (main 62.5 s, Reels 21.8 s); SPEC.md has the full timeline, the narration with speech-to-text times and the evidence for every number. Nothing outside these 12 items changed, apart from the knock-on edits each one needed (listed under the item).

1. **The loupe stays off the title.** The hook was filmed again (`film2.ps1 -Take hook`; round 3's take is kept as takes/r2-hook-v2.mp4). The drag now starts below the title at the wave's left edge (x 825, y 605 on the 2560 × 1440 screen; the title ends near y 562), so the loupe, which sits below and right of the cursor, only ever crosses the lines. The selection now lights the wave's bright lines against the dimmed title and page, so the app's own dim carries the contrast; no outline is drawn. Timings hold: the tide stops at 0.35 s inside "Freeze", the selection completes at 2.25 s on "need" (2.26 s), the overlay closes at 2.40 s, and the drop lands at 3.58 s on "work". Knock-on: the drop plate and its Foley come from the new take (lift 3.28 s, landing 3.58 s), and the grade is a mixer measured on the take's page colour (below).
2. **The editor keeps its toolbar at 18.10–18.20 s.** The cause was the cut-in reveal (a 9% top and bottom inset and a 1.8% scale) running on a plate that changes inside its scene. Plates that change inside a scene now cut in on their settled framing. The same rule covers the pixelate and crop cuts in the same scene and the MP4 result at 48.9 s, which had the identical reveal.
3. **The Reels redaction happens on screen and is named.** The Reels plate now starts on the unredacted rows (walk 24.6 s) and Find private details blurs them at 6.33 s, with "Finds and covers private details." landing with the blur and the "Redacted 5 private details" toast after it. To keep the new line inside the platforms' safe area, the plate is 500 px tall (was 600) and frames the rows and buttons at 1.36× (was 1.23×).
4. **The spotlight lights the sentence and the Steps line, on whole lines.** A new take (`film2.ps1 -Take spot`, on footage/desk.html, the walkthrough's ticket page) repeats the walkthrough's annotations and redaction, then spotlights the "stops at 99%" sentence and the Steps line. The plate shows the whole capture at 0.84×, so every line and the lit band are whole, and stops above the editor's size and zoom chips. The dim lands at 37.95 s, on "Spotlight", and the band is drawn by 38.5 s.
5. **Headlines are the spoken phrases.** "Snap to its edge.", "Spotlight a step.", "Pick a colour.", "Pin a reference.", "Set a countdown." and "Find it in History." The sublines are unchanged. "Give yourself a countdown." does not fit on one headline line at the headline size, so that is the one voice change: a new take, "Pin a reference. Set a countdown." (15 credits), with "Set" on the timer cut. "Snap to its edge." follows the voice ("its"), not the review's "the". Every other line reuses its take unchanged.
6. **History reads at phone size.** A new plate from the walkthrough: the cursor clicks the newest recording and its preview fills the pane (51.8 s), then the camera pushes in 1.54× onto the third column, whose 0:05 recording tile shows, and the pane's preview with its play button and "0:06 · 915 × 820 · MP4 · Saved" (settled at 52.7 s). The frame stops between text lines on all four sides.
7. **The Reels shows recording.** The end card comes in 2 s later (15.7 s). The 13.7–15.7 s beat uses the existing plates: the live bars recording with the recording bar pushed in, then ScreenCut's own GIF with "Saved as GIF" at 14.55 s. The voice says "Record the motion." from the existing 'record' take, cut in its pause before "Keep". The score's third phrase runs one bar longer, so its cadence still enters 2.3 s into the end card. The beat's subline is the shorter "Record a region of the screen.", so it can be read in 2 s.
8. **The cover reads as a screenshot tool.** It is now built on ScreenCut's own saved PNG of the sample ticket (`film2.ps1 -Take cover`): the box, the arrow, the highlighted Steps line with numbered steps, the private details covered, on the Dusk background, under "Capture it. Mark it up. Share it." On the README cover the play button sits on the ticket's empty space right of the covered rows, clear of every title and line of text.
9. **The OCR action is visible.** The selection covers all three lines at 39.67 s and that frame holds 0.3 s; the release (40.13 s) brings the toast. Knock-on: the spotlight beat ends 0.25 s earlier (39.2 s, after "step" ends at 39.14 s) to make room.
10. **14.6 ms scales in.** The row reads "Screenshot ready in 14.6 ms, avg of 12" and the figure scales in at 26.95 s; only 15.1 MB counts up.
11. **The GIF enters on its settled framing** at 50.0 s (the rule in item 2).
12. **COMPARISON.md line 3** now gives the round-4 times (price ladder main 29.0–34.15 s, Reels 9.3–13.7 s; grid main 34.15–37.55 s) and points to SPEC.md.

**Colour:** the night filter measured stronger in the spotlight and cover takes: the card's #ffffff decoded at (203, 184, 170), so their mixer is rr=1.2562:gg=1.3859:bb=1.5 (white exact; the page's #f6f7f9 lands at 245, 248, 249). The new hook take decoded its page #e7e5dd at (185, 167, 148), the same as round 3's take, so its mixer is rr=1.2486:gg=1.3713:bb=1.4932 (page exact; #f7f6f0 lands at 245, 244, 237). ScreenCut's own MP4, GIF and the cover PNG are not graded.

**Filming:** three takes (hook, spot, cover), each with settings.json and the History folder backed up, restored and verified by hash; no take shows an Unreal console or any of the owner's windows; only the app and Chrome window each take started were closed.

**Checks:** `hyperframes check` passes on both cuts (0 errors; the safe-zone and short-line warnings are the round-3 set, Reels 20 against 21). The review snapshot set and the frame-by-frame sheets (first second, 17.95–18.35 s, the GIF entrance, five frames round every cut in both cuts, the Reels' recording beat) are in footage/local/r4-snap-* and r4-steps. Speech-to-text returns the script word for word on both final mixes. Main −14.5 LUFS, −2.2 dBTP; Reels −14.4 LUFS, −2.2 dBTP.

**Voice:** 41 credits (pin2 15; speech-to-text 19 and 7), 600 of 1,000 in all.

**Not changed:** "Your shortcuts." stays as the keys headline (not in item 5's list; "Make every shortcut yours." does not fit one headline line).

## Round 4 review (Opus 5.5 blind reviewer, high, 3 Dec 2026)

Verdict: narrowly below the Vellum bar. The structure, the claims and the close are level with it. The cover now works: it reads as a screenshot tool at thumbnail size, and the README play button is clear of the text. The hook is weaker than Vellum's, and the window, pin and ticket beats don't read on a phone. The round-4 renders are kept in renders/r4/ and the reviewer's frames in footage/review4/.

### To fix in round 5

1. **The hook has no payoff by 2 s.** Close the voice gaps (0.6 s after "screen.", 0.3 s after "need.") so the drop lands at about 2.6 s. Make the freeze an event at 0.35 s, for example the app's own shutter or a single white flash with the dim.
2. **"Click a window" and "Set a countdown" end before their result (5.9–7.15 s, 46.0–47.15 s).** Hold 0.4 s on the corner thumbnail arriving with the captured window or the open menu. Push in on the window so its hover outline reads.
3. **The ticket annotations can't be read on a phone (9.3–13.6 s, 38.2–39.2 s).** Add a 2× inset of the annotated sentence and the Steps line in the empty band below the plate.
4. **The pin doesn't stand out (43.0–44.8 s).** Make the pin read as floating: dim the page under it, give it a stronger shadow, and scroll the page in larger jumps.
5. **Another window shows down the editor's right edge (16.9–20.1 s).** Crop about 6 px narrower, or mask the plate to the editor.
6. **The full grid holds for only about 1.5 s (34.15–37.55 s).** Hold it for 2.5–3 s, taking the time from the proof card's silent hold or the end card. Show "Dash: not listed" as a legend beside the headers.
7. **The Instagram caption link can't be tapped.** Add "Link in bio" and keep the address. Note in SOCIAL.md that the repository must be the bio link before posting.
8. **The Reels memory counter runs in step with the redaction (Reels 5.7–9.3 s).** Scale 15.1 MB in as a fixed number, or start the count after the blur lands.
9. **Text cut at plate edges (46.2–47.2 s, 52.4–53.0 s, 53.0–53.6 s).** Adjust the crops to stop between whole words and rows.
10. **The OCR loupe is clipped by the strip (39.2–39.6 s).** Start after the loupe has left, or make the strip tall enough to hold it.

### Declined

None. After round 5 the cut goes to the owner whatever the verdict, with this review's dissent recorded. Four review rounds have each found smaller issues, and the owner has already said they like the cut.

## Round 5: what was done (Opus 5.5 design sub-agent, 3 Dec 2026)

Times are in the round-5 cuts (main 62.5 s, Reels 21.8 s); SPEC.md has the full timeline, the narration with speech-to-text times and the evidence for every number. Round 5 records no new voice and films no new take: every fix is cut from the existing takes. Nothing outside these 10 items changed, apart from the knock-on edits each one needed (listed under the item).

1. **The hook pays off by 2.7 s.** The 'frame2' take is split in its pause, so "Frame what you need." follows "screen." after 0.17 s of silence (was 0.46 s), and "Drop it into your work." follows "need." after 0.11 s (was 0.17 s, which speech-to-text reads as the review's 0.3 s). The selection is drawn at 1.21× and completes at 1.93 s on "need"; 0.24 s of holding before the release and the cursor's 0.35 s wait at the selection corner are cut, its trip to the thumbnail plays at 3×, and the artwork lands at 2.73 s (round 4: 3.58 s), with "Drop it". The freeze is an event: a single white flash over the footage on the frame the tide stops (0.33 s), falling away in 0.3 s as the dim lands (0.37 s), with the round-4 key Foley. The app's own shutter sound plays when a capture lands, not when the screen freezes, so the flash is used instead. Knock-on: the hook scene is 2.1 s (was 2.55 s), the drop 1.5 s and the name card 1.7 s (was 1.6 s); the Foley moves with the release (2.07 s), the lift (2.48 s) and the landing (2.73 s).
2. **"Click a window" and "Set a countdown" end on their result.** Window (5.3–7.15 s, 0.4 s longer, paid by the faster hook): pushed in to 1.45× on the window, so its left and bottom edges, where the hover outline meets the dimmed backdrop, read alongside "Night tide", the cursor and the loupe; the click closes the overlay at 6.43 s and the camera cuts to the screen's corner, where the thumbnail of the captured window arrives at 6.5 s and holds 0.65 s. Timer (46.0–48.4 s, length unchanged): after the pill's "1" the plate cuts into the drag over the open menu as the dim lands (47.4 s); the release closes the overlay and the camera cuts to the corner, where the thumbnail of the captured open menu arrives at 47.9 s and holds 0.5 s. Both thumbnails are the app's own, from the takes, at 2.5×. Knock-on: these two plates cut in without the 9% reveal inset, which would have sliced "Night tide" and "Monthly report" at their new framing.
3. **The ticket annotations read on a phone.** A second camera on the same take runs in the band under the ticket in both beats (main 9.0–13.9 s and 38.8–40.45 s): the annotated sentence up to the "stops at 99%" box, the second line and the highlighted Steps line with step 1, at 1.42× the source, which is 1.75× the Show-the-problem plate and 1.69× the spotlight plate. That is the largest scale at which all three lines stay whole in 1,000 px: the crop ends in the 4 px between the box and "and". In the spotlight beat it also shows the dim landing and the lit band's edges.
4. **The pin floats.** The page around the pinned chart is dimmed to 55% and the pin casts a deeper shadow (22 px down, 26 px soft), applied in plates2.py to the take's pixels outside the pin's measured border; the pin itself is untouched. The list's scroll plays at 6×, so it jumps a whole plate height under the pin in 0.43 s (44.53–44.97 s) on "Pin a reference", where round 4 crept for 1.3 s. It is one jump, the take's whole scroll; more jumps would need a new take.
5. **No other window beside the editor (16.8–20.2 s).** The crop and background plates are framed 1.5 px inside the editor window (x 608–1567, y 316–1123) instead of 4–5 px outside it, 12 px narrower: no green stage window on the right and no backdrop on the other three sides. Measured on the plates: every edge column and row is the editor's own near-black.
6. **The full grid holds 2.54 s (36.08–38.62 s; round 4 about 1.3 s),** and a legend, "– Not listed", sits beside the column names; the footnote is unchanged. The grid is 1.25 s longer, taken from the end card (57.15–62.5 s, now 5.35 s), whose line now starts 0.5 s in, as the Reels' does. The proof card keeps its 5 s: shortened by 0.5 s it put three of its lines under the check's reading floor. Knock-on: every scene from the spotlight on is 1.25 s later; COMPARISON.md gives the new times.
7. **Instagram caption.** It now reads "Link in bio: github.com/UnifiedOblivion/ScreenCut", and SOCIAL.md says the Instagram profile's bio link must be set to the repository before posting. The upload ZIP carries the new caption.
8. **The Reels figure no longer counts with the blur.** "15.1 MB" scales in whole from the cut and is settled by 5.75 s, before Find private details blurs the rows (5.93 s). Knock-on: the faster hook gives the Reels beat 0.4 s (5.3–9.3 s), so the toast holds longer; price, recording and end card keep their round-4 times.
9. **Plate edges stop between words and rows.** Timer: the overlay's hint bar, which the frame cut at its right end, no longer appears (the plate cuts from the countdown straight into the drag), and the frame now takes in the whole loupe and its label. History: the 1.54× push-in is a cut at 53.55 s, since the eased move swept its edges across the times and buttons; both framings stop between lines. Shortcuts: until the clash warnings insert (54.98 s) the frame stops between the Spotlight and Redact rows, where round 4 cut the Redact row in half; on the insertion frame it becomes round 4's framing, whose foot falls between the Pen warning and the Spotlight row.
10. **The OCR loupe never shows in the strip.** The plate starts on the first frame after the loupe has left (walk 45.867 s), with the selection already across all three lines; it holds until the release (41.38 s) brings the toast. The strip is 180 px (was 190), so it stops above the selection's size label, which round 4 cut at the strip's edge.

**Met in part, with the reason.**

- Item 1 asks for the drop by about 2.6 s; it lands at 2.73 s. Closing the gaps further would run "need." into "Drop", and the selection must still finish on "need".
- Item 4 asks for the page to scroll under the pin; it makes one jump, because the take scrolls once. Several jumps need a new take.
- Item 3 asks for about 2×; the insets are 1.75× and 1.69× the plates, the largest at which the sentence and the Steps line stay whole.

**Voice and credits.** No text to speech in round 5: the existing takes moved (footage/voice.mjs). Speech-to-text on both final mixes returns the script word for word, apart from spelling normalisation ("15.1", "color", "11", "history", dropped commas). Round 5 used 33 credits, all speech-to-text: main 19, Reels 7, and one superseded Reels check 7, which ran before "Drop it" moved from 2.40 s to 2.35 s. The total is 633 of the 1,000 allowed (footage/calls.jsonl, attempts 37–39).

**Checks.** `hyperframes@0.10.4 check` passes on both cuts with 0 errors and the same kinds of warnings as round 4 (side safe zones, the two round-3 short lines). Every beat was looked at in phone-size snapshots; the first 3 s of the main cut were stepped frame by frame, and five frames round every cut in both cuts (footage/local/r5-steps/). Loudness: main −14.5 LUFS, 2.1 LU, true peak −1.7 dBTP; Reels −14.4 LUFS, 1.9 LU, −2.3 dBTP. The cover was not rebuilt (no source changed); the contact sheets and the upload ZIP were.

**Seen and left as is.** On one frame of the spotlight's arrival (39.6 s) the lit band's edge crosses the Steps line before the band completes at 39.75 s; it is the app's own animation. The pin plate's top-left corner crops the page's subtitle as in round 4; the review did not list it.

## Round 6: the owner's request (3 Dec 2026)

The owner: "Also smooth some of the cuts or transitions from one thing to another in the trailer, i feel some of the pacing is not ideal." With it, the proof card's second row changes to the faster build's recording CPU (commit b485830).

**What was done (Opus 5.5 design sub-agent).** SPEC.md, "Round 6 transitions", has every boundary with its round-5 treatment, whether it jarred and why, and the change.

1. **Scene changes overlap.** Every scene stays 0.34 s into the next: the old footage drifts up and fades while the new footage rises in over it, headlines roll over inside their line, cards fade across their cut, and toasts lift away first. No scene change shows a blank frame any more (round 5 had them at the name card, the proof, price and grid cards, and the end card).
2. **Camera cuts inside plates are moves.** The hook pans on into the drop; the window and timer beats pan to the corner thumbnail instead of cutting to an empty corner; History pushes in; the shortcuts list eases as it reframes; the edit pulls back to the whole editor before the crop; the live recording narrows onto the region its MP4 shows, so the saved file cuts in on the same frame. Fast moves carry a shutter blur.
3. **Two straight cuts stay**, on the score's beat where the subject changes: the window to the annotated ticket (9.0 s) and the countdown to the recording (48.47 s, with its hit).
4. **Pacing.** Time comes from the lulls (the background hold, the proof card's silent hold, the grid's reveal) and goes to the five quick features. 'look', 'pin2' and 'history' are split in their pauses, so each sentence starts 0.3–0.5 s into its own picture; the gaps between those five sentences are 0.8–1.3 s (round 5: 0.5–1.6 s). Both cuts keep their lengths (62.5 s and 21.8 s) and the score's cadence.
5. **Proof row.** "Recording 720p 1.7% still · 8.5% in motion, of one core", sourced to the two faster-conversion rows of docs/premium.html. The two rows now land on "idle", so the second is readable for 2.2 s, above its 2.18 s floor.

6. **Loudness.** The main render measured −14.6 LUFS, just outside −14 ±0.5 (round 5 sat on the edge at −14.5), because loudnorm runs in dynamic mode on the narration's peaks. A last linear trim, capped at −2 dBTP on the master, brings the renders to main −14.2 LUFS / −1.4 dBTP and Reels −14.0 LUFS / −1.9 dBTP.

No new voice, no speech-to-text and no filming: every change is cut from the takes and plates on disk. `hyperframes check` passes on both cuts with the round-5 warning kinds.
