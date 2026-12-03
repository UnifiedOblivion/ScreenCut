# ScreenCut 0.1.0 launch trailer, round 6

Round 1 was made by GPT-6.2 Astra (high) on the pattern of the Vellum 0.2.0 trailer v5.3. Round 2 was made by the Opus 5.5 design sub-agent: it kept round 1's look (ink ground, halftone ridges, Geist, the score and the voice) and added the price and grid beats and the open-source end card. Rounds 3 to 5, by the same agent, fix the items of each blind review (12, 12 and 10; REVIEW.md) and keep what the owner approved: the look, the comparison chart's facts, the MIT/open-source end card with "Download v0.1.0" and the GitHub address, and the platform line.

Round 6 answers the owner's request to smooth the cuts and fix the pacing (REVIEW.md, Round 6). Scene changes now overlap for 0.34 s: the old footage drifts up and fades while the new footage rises in over it, headlines roll over inside their own line, and cards fade across their cut instead of leaving a blank frame. Four camera cuts inside plates are now eased moves, and the hook pans on into the drop. Two straight cuts on the score's beat stay. Scene times and narration are rebalanced so each of the five quick features has its own sentence on its own picture, and the proof card's second row shows the faster build's recording CPU. The section "Round 6 transitions" has the full table. The round-5 renders are kept in renders/r5/ (round 4's in renders/r4/).

Both edits are 1080 × 1920 at 30 fps, H.264 with AAC, rendered with HyperFrames 0.10.4 (`render --quality delivery --video-frame-format png`).

| Deliverable | File | Length |
| --- | --- | ---: |
| Main | renders/screencut-main.mp4 | 62.5 s |
| Reels | renders/screencut-reels.mp4 | 21.8 s |
| Cover | cover/screencut.png (built by footage/cover.mjs) | still |
| README trailer cover | ../../.github/assets/trailer-cover.jpg (540 × 960) | still |
| Upload | screencut-0.1.0-upload.zip (Instagram: Reels, cover, caption; X: main, cover, caption) | 6 files |
| Contact sheets | snaps/main-contact.png, snaps/reels-contact.png (frames at 360 px wide, phone size) | stills |

## How it is built

1. `footage/film2.ps1` films the takes against the release build with sample pages, after backing up `%APPDATA%\ScreenCut\settings.json` and `%LOCALAPPDATA%\ScreenCut\captures`; it restores both and verifies them by hash after every take. Round 3 added `-Take hook` (the print studio, `footage/stage.html#live`, with a drifting tide). Round 4 starts the hook's drag below the title and adds `-Take spot` and `-Take cover` on `footage/desk.html`, the walkthrough's ticket page: both repeat the walkthrough's annotations and Find private details; `spot` then spotlights the "stops at 99%" sentence and the Steps line, and `cover` adds the Dusk background and saves ScreenCut's own PNG. Round 5 films nothing new: every fix is cut from the existing takes.
2. `footage/plates2.py STAGE` cuts each shot into a plate at display size: graded, sped, and framed by an eased camera resampled with Lanczos from the source pixels. A segment can carry its own speed or hold a frame. Two camera keys 0.0001 s apart make a cut inside a plate; round 6 has none left (the window and timer beats now pan to the corner thumbnail, History pushes in, the shortcuts list eases as it reframes). While the camera moves faster than 6 output pixels a frame, each frame averages up to 12 camera positions across half a frame, a 180-degree shutter, so a fast move blurs instead of stepping. Every plate runs 0.4 s past its running time on its last picture, so the timeline can hold it during a handover. A shot can carry a post effect (round 5: `pin` dims the page around the pinned capture and casts a deeper shadow from it). STAGE is the scratchpad that holds the walkthrough (`walk/raw.mp4`, 120.4 s) and `shots/`. The grade is a colour mixer per source, measured on a known colour in it: the walkthrough and the round-2 takes use `rr=1.25:gg=1.305:bb=1.36` (plus the neutral-patch trim on the evening takes), the round-4 hook take `rr=1.2486:gg=1.3713:bb=1.4932` (page #e7e5dd exact), and the spotlight take `rr=1.2562:gg=1.3859:bb=1.5` (card #ffffff exact). ScreenCut's own GIF and PNG output is not graded; its MP4 gets a 2% blue trim to neutral (see Numbers). The payoff toasts are cut out on their own rounded shape (`pill()`). Round 4 also builds the History plate here (it was round 1's `plates.py`).
3. `npm run compose` writes both timelines and their scene compositions; `npm run mix` places the narration, score and Foley and masters to −14 LUFS (two-pass loudnorm, then a linear trim capped at −2 dBTP); `node footage/cover.mjs` builds the cover; `py footage/package.py` makes the contact sheets, the upload folders and the ZIP.

## Main cut (62.5 s)

| Seconds | Scene | Picture |
| --- | --- | --- |
| 0.0–2.1 | Freeze the screen | Headline on frame 0 over the live tide. The tide stops at 0.33 s as the screen freezes, with a single white flash over the footage that falls away in 0.3 s as the dim lands (0.37 s). The drag starts below the title at the wave's left edge, so the loupe only crosses the lines; the selection lights the wave against the dimmed title and page, is drawn at 1.21× and completes at 1.93 s on "need", and the overlay closes on release at 2.07 s. |
| 2.1–3.6 | Drop it here | Round 6: the camera pans on from the hook's last framing with the cursor to the corner thumbnail (2.1–2.5 s, with the shutter blur), so the scene change is one camera move. The cursor's trip plays at 3×; the thumbnail is picked up (2.48 s) and dragged onto the layout board, landing at 2.73 s. The 0.6 s in which Windows shows its red no-drop badge is cut out. |
| 3.6–5.3 | Name | The mark, "ScreenCut", "Screenshots and screen recording for Windows." The drop footage lifts away over the mark's first 0.26 s. |
| 5.3–7.15 | Click a window | Pushed in to 1.45× on the window: its left and bottom edges, where the hover outline meets the dimmed backdrop, "Night tide", the cursor and the loupe. The click closes the overlay (6.43 s) and the camera follows the capture to the screen's corner in 0.22 s (6.40–6.62 s), where the thumbnail of the captured window slides in and holds 0.53 s (2.5×). |
| 7.15–9.0 | Snap to its edge | The selection snaps to the window; push-in to 1.79× on the corner, loupe and hex label. |
| 9.0–13.9 | Show the problem | A straight cut on the beat (8.97 s). The whole ticket capture with every line whole (0.81×), then from 11.75 s a push-in to steps 1 and 2 (1.32×) that starts below the paragraph and stays inside the capture. Under it, a second camera on the same moments: the annotated sentence up to the "stops at 99%" box, the second line and the highlighted Steps line with step 1, at 1.42× the source (1.75× the plate), every line whole. |
| 13.9–19.97 | Make it yours | Note and pixelation centred on the capture's canvas (1.44×). As the crop tool opens, the camera pulls back to the whole editor (16.45–16.77 s), so the cut to the crop plate at 16.8 s is on the same framing. Crop and background on the editor window, framed 1.5 px inside its edges, so no other window or backdrop shows beside it; the background holds 1.6 s. The note, crop and background plates cut in on their settled framing, so the toolbar and border stay whole at 18.1 s. |
| 19.97–23.77 | Cover the details | Find private details redacts the rows; the "Redacted 5 private details" toast is pushed in, cut on its own shape. |
| 23.77–28.57 | Proof | "Native Rust core." 15.1 MB counts up under "Fifteen point one megabytes" and holds; "of memory at idle" and its scope line come with "megabytes"; "Screenshot ready in 14.6 ms, avg of 12" (26.12 s) and "Recording 720p 1.7% still · 8.5% in motion, of one core" (26.32 s) scale in on "idle"; footnote. The second row is readable for 2.2 s, above its 2.18 s floor. |
| 28.57–33.57 | Price ladder | Snagit $39 / year, PicPick Pro $36 / year, ScreenCut $0 landing at 29.62 s, just before "free" (29.75 s); "open source" turns green on "Open" (32.37 s); the card fades across its cut as "too" ends. |
| 33.57–37.97 | Feature grid | Five rows against ShareX, Greenshot, Flameshot and Snipping Tool, revealed one at a time every 0.3 s (33.82–35.02 s), each with its ScreenCut check, and the legend "– Not listed" beside the column names; the ScreenCut column lights on "all five" (36.07 s). The whole grid holds 2.5 s (35.48–37.97 s). |
| 37.97–39.97 | Spotlight a step | The redacted, annotated ticket whole at 0.84×; the spotlight's dim lands at 38.42 s and the lit band, the "stops at 99%" sentence and the Steps line, is drawn by 38.95 s. Under it, the lit lines at 1.42× the source, framed as in Show the problem. |
| 39.97–41.97 | Copy the words | The OCR selection across the paragraph's full line length, in a 180 px strip that stops above the selection's size label and the customer rows. The plate starts after the loupe has left the strip, on the selection already across all three lines, which holds until the release at 40.90 s brings "Copied 3 lines of text (40 words)", cut on its own shape. |
| 41.97–43.77 | Pick a colour | Loupe on the chart bar at 1.81×, then "Copied #FF5A5F" (42.82 s) cut on its own shape. |
| 43.77–45.97 | Pin a reference | The pinned chart stays put while the list jumps under it, a whole plate height in 0.43 s (44.30–44.74 s); the page around the pin is dimmed to 55% and the pin casts a deeper shadow, so it floats. The list subjects show from their left edge and the pin whole (0.66×). |
| 45.97–48.47 | Set a countdown | The menu opens during the app's 3-2-1 pill; a large 3, 2, 1 follows the pill, with 30 px between the "Self-timer" label and the numerals. At 47.37 s the plate cuts into the drag over the open menu as the dim lands (the hint bar never shows); the release closes the overlay and the camera follows the capture to the screen's corner in 0.28 s (47.81–48.09 s), where the thumbnail of the captured open menu slides in and holds 0.38 s (2.5×). |
| 48.47–52.57 | Record the motion | A straight cut on the beat, with the score's 'weight' hit. Live bars recording, with the recording bar pushed in 2.5× from the first frame. Before the result, the camera narrows onto the recorded region and the plate's foot closes to the MP4's 512 px (49.87–50.21 s), and the recording bar slips down and out; ScreenCut's own MP4 then cuts in on the same frame with "Saved as MP4" at 50.22 s, and its own GIF with "Saved as GIF" at 51.32 s as the MP4 chip lifts away. |
| 52.57–54.47 | Find it in History | The cursor clicks the newest recording (52.97 s) and its preview fills the pane; at 53.49–53.79 s the camera pushes in 1.54× onto the third column, whose 0:05 recording tile shows, and the pane's preview with its play button and "0:06 · 915 × 820 · MP4 · Saved". Both settled framings stop between text lines. |
| 54.47–57.15 | Your shortcuts | The shortcuts list from Arrow, whole rows, no scroll bar: until the clash warnings insert (54.99 s) the frame stops between the Spotlight and Redact rows (1.57×); from that frame it eases in 0.24 s to the round-4 framing to the Pen clash (1.49×). Both sides of the clash pushed in (55.47 s). |
| 57.15–62.5 | End card | Mark, "ScreenCut", "Free and open source", github.com/UnifiedOblivion/ScreenCut (48 px, the largest line under the logo, from 57.77 s), "Download v0.1.0", and "Windows 11 now. More platforms coming." from 59.1 s. |

## Reels cut (21.8 s)

| Seconds | Scene |
| --- | --- |
| 0.0–2.1 | Freeze the screen (as the main cut) |
| 2.1–3.6 | Drop it here |
| 3.6–5.3 | Name |
| 5.3–9.15 | "15.1 MB" as the headline, scaled in as a fixed figure and settled by 5.75 s, before the blur, with "at idle · native Rust core", over the customer rows. Find private details blurs them on screen at 5.93 s, with "Finds and covers private details." and the "Redacted 5 private details" toast (rows and buttons at 1.36×). |
| 9.15–13.55 | Price ladder ($0 at 10.20 s, before "free" at 10.33 s) |
| 13.55–15.7 | "Record the motion.": the live bars recording with the recording bar pushed in, which slips out at 14.33 s, then ScreenCut's own GIF with "Saved as GIF" at 14.55 s, on "motion" (2.15 s; round 5 2.0 s) |
| 15.7–21.8 | End card |

The Reels use the same handovers as the main cut (round 6): the hook pans on into the drop, footage crossfades and rises, headlines roll, and cards fade across their cut. Its recording-to-GIF change stays a straight cut: the GIF is a different recording, so there is no region to match.

## Round 6 transitions

Watched on the round-5 renders frame by frame at 0.1 s round every scene change and in-plate cut, with the speech-to-text words and the score's beats beside each frame (footage/local/r6-steps/r5-*.png), then on the round-6 drafts at 0.05 s (r6-steps/d2-*.png, final-*.png) and the final renders (r6-steps/r6-*.png). The score is the felt-piano 120 BPM bed with no strong hits; its beats fall on x.47 and x.97 s in both cuts.

How the handovers work now (footage/compose.mjs): every scene stays on screen 0.34 s into the next. Between two footage scenes, the old plate holds its last picture, drifts up 40 px and fades, while the new plate fades in over it in 0.16 s and rises 48 px into place in 0.5 s; the headline and subline roll up through their own line, old out and new in, in step (0.3 s), and the green rule stays put. Before a card, the headline clears in the 0.2 s before the cut and the footage lifts away over the card's first 0.26 s. A card fades up across its cut (0.14 s before to 0.1 s after). Toasts and chips lift away across the cut, ahead of their footage.

| Boundary (round 5 → round 6 time) | Round 5 | Jars? Why | Round 6 |
| --- | --- | --- | --- |
| Freeze → Drop it here (2.1) | Straight cut between two plates of the same take; the camera jumps 870 px right to the corner; the headline pops. | Yes: the same screen jumps position on "need." | One camera move: the drop plate opens on the hook's last framing and pans with the cursor to the corner thumbnail in 0.4 s, with shutter blur. Headline rolls. |
| Drop → Name (3.6) | Straight cut; the name card's first frame shows only the mark's corner. | Yes: a near-empty frame. | Headline clears ahead of the cut; the footage lifts away while the mark builds. |
| Name → Click a window (5.3) | The card ends; the footage opens with a 0.32 s clip reveal. | Mildly: the card vanishes. | The card fades across the cut; the footage rises in; the headline rolls in. |
| Window click → corner thumbnail (6.42, in-plate) | 0.0001 s camera cut onto an empty grey corner for two frames before the thumbnail arrives. | Yes: blank frames and a jump. | A 0.22 s eased pan with blur (6.40–6.62 s) that arrives as the thumbnail slides in. |
| Window → Snap to its edge (7.15) | Straight cut from the corner thumbnail to the wide view of the same take. | Mildly: the same screen at a new framing. | Crossfade and rise; headline roll. |
| Snap → Show the problem (9.0) | Straight cut; new subject; on the beat (8.97 s). | No: on the beat, and the voice starts 0.28 s later. | Kept as a straight cut; the headline rolls in 0.22 s, so it changes with the picture. |
| Show the problem → Make it yours (13.9) | Straight cut; the well goes from 650 px plus inset to 844 px. | Yes: the frame's edges jump. | Crossfade and rise. |
| Note → Pixelate (15.15, in-plate) | Straight cut on the same framing; the note becomes pixelation. | No: a match cut. | Unchanged. |
| Pixelate → Crop (16.8, in-plate) | Straight cut from the canvas at 1.44× to the whole editor at 1.05×. | Yes: a scale jump. | The pixelate plate pulls back to the editor as the crop tool opens (16.45–16.77 s); the cut is now on the same framing. |
| Crop → Background (18.1, in-plate) | Straight cut on the same framing. | No: a match cut. | Unchanged. |
| Make it yours → Cover the details (20.2 → 19.97) | Straight cut; the well goes from 844 to 600 px; off the beat. | Yes. | Crossfade and rise, on the beat (19.97 s). |
| Cover the details → Proof (24.0 → 23.77) | Straight cut to an empty frame; the title builds from 0.03 s. | Yes: a blank frame. | Headline clears ahead; the footage and its toast lift away over the card's first 0.26 s. |
| Proof → Price (29.0 → 28.57) | The card fades up in 0.16 s ending before the cut; the price card's first frame is empty; 2.7 s of silence before it. | Yes: a blank frame and a lull. | Crossfade across the cut; rows land on "idle", so the silence is reading time, 0.3 s shorter. |
| Price → Grid (34.15 → 33.57) | As above. | Yes: a blank frame. | Crossfade across the cut. |
| Grid → Spotlight (38.8 → 37.97) | The grid fades up, then the footage pops in. | Mildly. | The grid fades across the cut; the footage rises in; on the beat (37.97 s). |
| Spotlight → Copy the words (40.45 → 39.97) | The well collapses from 672 px plus inset to a 180 px strip in one frame. | Yes. | Crossfade and rise: the ticket drifts up and fades behind the strip; on the beat. |
| Copy → Pick a colour (42.2 → 41.97) | The strip becomes a 742 px plate in one frame. | Yes. | Crossfade and rise; the toast lifts away first; on the beat. |
| Colour → Pin (44.0 → 43.77) | Straight cut. | Mildly. | Crossfade and rise. |
| Pin → Countdown (46.0 → 45.97) | Straight cut. | Mildly. | Crossfade and rise, on the beat. |
| Countdown → drag over the open menu (47.4 → 47.37, in-plate) | Time cut on the same framing as the dim lands. | No: the dim is the event. | Unchanged. |
| Drag → corner thumbnail (47.86, in-plate) | 0.0001 s camera cut onto an empty corner. | Yes. | A 0.28 s eased pan with blur (47.81–48.09 s). |
| Countdown → Record (48.4 → 48.47) | Straight cut with the score's 'weight' hit. | No: a hard cut that marks the new section. | Kept as a straight cut, moved onto the beat (48.47 s); the headline rolls in 0.22 s. |
| Recording → MP4 (50.15 → 50.22, in-scene) | Straight cut; the well shrinks from 576 to 512 px and the recording-bar inset vanishes. | Yes: the edges and scale jump. | The camera narrows onto the recorded region (found by matching the MP4's frame against the take) and the plate's foot closes to 512 px (49.87–50.21 s); the bar inset slips out; the MP4 cuts in on the same frame. |
| MP4 → GIF (51.25 → 51.32, in-scene) | Same frame size; the chip is swapped on one frame. | Mildly. | The MP4 chip lifts away as the GIF chip rises. |
| Record → History (52.65 → 52.57) | Straight cut. | Mildly. | Crossfade and rise. |
| History push-in (53.55, in-plate) | A 1.54× cut-in. | Yes: a jump cut on still UI. | A 0.3 s eased push with blur (53.49–53.79 s), on "History". |
| History → Your shortcuts (54.45 → 54.47) | Straight cut; "Make" began on the cut. | Mildly. | Crossfade and rise, on the beat; the line now starts 0.28 s in. |
| Shortcuts reframe (54.98 → 54.99, in-plate) | 0.0001 s reframe from 1.57× to 1.49× on the insertion frame. | Mildly: a small jump. | Eased over 0.24 s from the insertion frame. |
| Shortcuts → End card (57.15) | Straight cut to a near-empty frame (the mark fades in from nothing). | Yes. | Headline clears ahead; the footage lifts away while the mark builds. |

Pacing, round 5 → round 6 (main): the background beat 6.3 → 6.07 s (the background still holds 1.6 s); proof 5.0 → 4.8 s; price 5.15 → 5.0 s; grid 4.65 → 4.4 s (rows every 0.3 s instead of 0.36 s, so the whole grid still holds 2.5 s); Spotlight 1.65 → 2.0 s; Copy 1.75 → 2.0 s; Colour 1.8 s; Pin 2.0 → 2.2 s; countdown 2.4 → 2.5 s; Record 4.25 → 4.1 s; History 1.8 → 1.9 s; shortcuts 2.7 → 2.68 s. The time comes from the lulls (the background hold, the proof card's silent hold, the grid's reveal) and goes to the five quick features, which now get one sentence each on their own picture. The cut stays 62.5 s and the end card starts at 57.15 s, so the score's cadence still enters 1.35 s into it. Reels: memory 4.0 → 3.85 s, price 4.4 s, recording 2.0 → 2.15 s; the end card stays at 15.7 s and the cut 21.8 s.

## Narration

ElevenLabs `eleven_v4` on the voice Vellum used (EST9Ui6982FZPSi7gCHi). Round 6 ran no speech-to-text (the project's credit cap is close). Its times are the round-5 speech-to-text times (footage/main-transcript.json, footage/reels-transcript.json, checked on the round-5 renders) moved with each take's new placement in footage/voice.mjs; the takes are unchanged and mix.py places them to the sample, so the shift is exact. "Placed" is the take's start in the mix; a part of a take is cut in its pause.

| Main | Line | Take, placed (round 5 → round 6) |
| --- | --- | --- |
| 0.12–2.24 | Freeze the screen. Frame what you need. | frame2 (round 2), split in its pause: 0.12–0.96 and 1.28–2.24 (unchanged) |
| 2.46–3.58 | Drop it into your work. | dropin (round 3), 2.35 (unchanged) |
| 3.84–4.92 | Meet ScreenCut. | name2 (round 2), 3.70 (unchanged) |
| 5.90–8.30 | Click a window. Snap to its edge. | window2 (round 2), 5.8 (unchanged) |
| 9.28–13.26 | Draw an arrow. Highlight the problem. Number the steps. | mark (round 1), 9.15 (unchanged) |
| 14.20–18.82 | Add a note. Pixelate a detail. Crop it, and give it a background. | edit2 (round 2), 14.05 (unchanged) |
| 20.37–23.43 | Find and cover private details before you share. | private (round 1), 20.45 → 20.22, with its scene |
| 24.23–26.53 | Fifteen point one megabytes at idle. | memory (round 1), 24.35 → 24.12, with its scene |
| 28.95–31.85 | ScreenCut is free, at home and at work. | price (round 2), 29.35 → 28.82: 0.25 s into the card (was 0.35 s) |
| 32.37–33.45 | Open source too. | open (round 2), 32.9 → 32.25 |
| 35.01–36.79 | ScreenCut does all five. | grid (round 3), 35.5 → 34.87 |
| 38.48–39.60 | Spotlight a step. | look (round 2), its first 1.40 s, 39.1 → 38.32 |
| 40.42–41.30 | Copy the words. | look, 1.40–2.92 s of the take, placed 40.02 (new split) |
| 42.30–43.00 | Pick a colour. | look, from 2.92 s, placed 42.02 (new split) |
| 44.33–45.35 | Pin a reference. | pin2 (round 4), its first 1.38 s, 44.45 → 44.22 |
| 46.14–47.00 | Set a countdown. | pin2, from 1.38 s, placed 45.83 (new split; "Set" unchanged at 46.14) |
| 48.70–51.60 | Record the motion. Keep a video or a GIF. | record (round 1), 48.5 → 48.6 |
| 52.84–53.90 | Find it in History. | history (round 1), its first 1.42 s, 52.8 → 52.70 |
| 54.75–56.57 | Make every shortcut yours. | history, from 1.42 s, placed 54.53 (new split; was 54.44, on the cut) |
| 57.80–61.70 | Free on GitHub. Windows eleven now. More platforms coming. | close3 (round 3), 57.65 (unchanged) |

| Reels | Line | Take, placed (round 5 → round 6) |
| --- | --- | --- |
| 0.12–3.58 | Freeze the screen. Frame what you need. Drop it into your work. | frame2 (split as in the main cut), dropin (unchanged) |
| 3.84–4.92 | Meet ScreenCut. | name2 (unchanged) |
| 5.68–7.96 | Fifteen point one megabytes at idle. | memory, 5.55 (unchanged) |
| 9.53–12.43 | ScreenCut is free, at home and at work. | price, 9.65 → 9.40 |
| 13.75–14.75 | Record the motion. | record, its first 1.36 s (cut in the pause before "Keep"), 13.8 → 13.65 |
| 16.34–20.24 | Free on GitHub. Windows eleven now. More platforms coming. | close3, 16.2 (unchanged) |

The opening gaps, by speech-to-text: 0.32 s after "screen." (0.6 s in round 4) and 0.22 s after "need." (0.3 s). The silence measured on the mix is 0.17 s and 0.11 s.

Silences over a second (main), round 5 → round 6: after the background line 1.78 → 1.55 s; after the memory line 2.72 → 2.42 s (the reading time for the proof card's two rows, which now land on "idle"); before the grid line 1.54 → 1.56 s; after it 1.84 → 1.69 s; after "Pick a colour." 1.56 → 1.33 s; after "Set a countdown." 1.60 → 1.70 s; after the GIF 1.44 → 1.24 s; after "shortcut yours" 1.54 → 1.23 s. In the five quick features (38.48–47.00 s, round 5 39.26–47.00 s) the gaps between sentences are 0.82, 1.00, 1.33 and 0.79 s (round 5: 0.52, 0.52, 1.56 and 0.56 s).

Picture against words (main): the freeze and its flash at 0.33 s inside "Freeze" (0.12–0.40 s); the selection completes at 1.93 s on "need" (1.96 s); the drop lands at 2.73 s on "Drop it" (2.46–2.68 s); the window click at 6.43 s on "window." (6.22–6.62 s), its corner thumbnail from 6.5 s; 15.1 counts up from 24.17 s under "15.1" (24.23 s); the two rows at 26.12 and 26.32 s on "idle" (26.23–26.53 s); $0 at 29.62 s before "free" (29.75 s); "open source" green at 32.37 s on "Open" (32.37 s); the ScreenCut column at 36.07 s on "all" (36.09 s); the spotlight's dim at 38.42 s on "Spotlight" (38.48 s); the OCR release at 40.90 s, after "Copy" (40.42 s); the colour toast at 42.82 s on "colour" (42.60–43.00 s); the pin's page jump at 44.30 s on "Pin" (44.33 s); "Set" at 46.14 s, just after the timer cut (45.97 s), and the timer's capture lands at 47.89 s; the MP4 result at 50.22 s before "video" (50.48 s) and the GIF at 51.32 s on "GIF" (51.28 s); History pushes in at 53.49 s on "History" (53.42 s); the clash inset at 55.47 s on "shortcut"; the address at 57.77 s before "GitHub" (58.34 s). Reels: the 15.1 figure settles at 5.75 s with "15.1" (5.68 s) and the blur follows at 5.93 s under "Fifteen point one" (5.68–6.70 s); $0 at 10.20 s before "free" (10.33 s); "Record" at 13.75 s after the recording cut (13.55 s); the GIF at 14.55 s on "motion" (14.31–14.75 s).

Speech-to-text (`scribe_v3`) returned the script word for word on both round-5 mixes, apart from spelling normalisation ("15.1", "color", "11", "history" and dropped commas). Round 6 changes only where each take sits, not the takes, so it was not run again.

## Numbers and facts on screen

| On screen | Evidence |
| --- | --- |
| 15.1 MB of memory at idle; "Working set of ScreenCut and its WebView2 processes, just started." (Reels: "Working set, all processes, just started.") | docs/premium.html, Measurements: "Idle, just started … 0% CPU, 15.1 MB", and "Memory is the working set summed over ScreenCut and its WebView2 processes". |
| Screenshot ready in 14.6 ms, avg of 12 | docs/premium.html, Measurements: "Release to thumbnail, 12 runs … 14.6 ms avg": the time from releasing the mouse to the thumbnail, the screenshot ready to use. |
| Recording 720p 1.7% still · 8.5% in motion, of one core (round 6; was "Recording a still screen 2.2%"); "CPU is the average over 20 seconds." | docs/premium.html, Measurements, the faster build (commit b485830): "Recording, still screen, the same runs … 1.7% avg, 5.7% peak" and "Recording, fast pointer, before and after the faster conversion … 8.5% avg, 17.1% peak"; How measured: those two rows are "1280 × 720 at 30 fps", and "CPU is a share of one core over 20 seconds". |
| "ScreenCut 0.1.0 on Windows 11." | package.json and tauri.conf.json version 0.1.0; measured on this Windows 11 PC. |
| Snagit $39 / year, PicPick Pro $36 / year, ScreenCut $0 | COMPARISON.md, Price ladder (vendor pages, 2 Dec 2026). |
| The five grid rows and every cell; "ScreenCut does all five." | COMPARISON.md, Feature grid (each project's README or docs, 2 Dec 2026). ScreenCut's own five are in CHANGELOG.md v0.1.0. |
| "Free and open source", "MIT licence" | LICENSE at the repository root. |
| "Download v0.1.0", github.com/UnifiedOblivion/ScreenCut | package.json and tauri.conf.json version 0.1.0; the repository URL in Cargo.toml. The link resolves only once the repository is public (PUBLISH.md). |
| "Saved as MP4" and the MP4 result | The take's own output, takes/r2-record/ScreenCut Recording 2026-12-02 at 21.27.55.mp4 (1240 × 634, 6.3 s). It decodes with page white (255, 255, 252) and its #2f6bff bars at (46, 106, 251); a 2% blue gain brings the white to neutral. In the render its white measures (254.5, 254.6, 254.6), against (253, 253, 246) in round 2. |
| "Saved as GIF" and the GIF result (both cuts) | ScreenCut's own GIF from the release build with commit 33755d7, takes/r2-record/ScreenCut Recording 2026-12-02 at 22.20.06.gif (960 × 491, 6.7 s, 68 frames), shown ungraded. |
| "Redacted 5 private details. Each one stays adjustable.", "Copied 3 lines of text (40 words)", "Copied #FF5A5F" | The app's own toasts, cut from the takes (walk 26.0 s; shots 06 and 08). |
| "Finds and covers private details." (Reels) | README.md Overview: "find and cover private details"; the blur on screen is the app's own Find private details (walk 25.23 s). |
| The cover's marked-up ticket | ScreenCut's own PNG from the release build, takes/r2-cover/ScreenCut 2026-12-02 at 23.48.36.png (1450 × 1012), shown ungraded. |

## Audio

The score and the Foley clips are reused from the Vellum v5.3 trailer (music-B.mp3, 120 BPM, and its clip-*.wav). The main cut runs the score's 25.5–31 s phrase three times (loops at 31 s and 36.5 s), so the score reaches its cadence at 58.5 s without another cut and ends on the 47.5–51.5 s close; round 5's end card starts at 57.15 s, so the cadence enters 1.35 s into it. The Reels joins four phrases; round 4 runs the third one bar (2 s) longer under the recording beat, so the cadence still enters 2.3 s into the end card (18 s). Foley sits on the visible actions, timed from frame-change peaks measured in each plate; round 5 moves each cue with its new frame, and round 6 moves each with its rebalanced scene (footage/mix.py). Round 6 keeps the end card at 57.15 s and the Reels' at 15.7 s, so both cadences land as before.

| Edit | Integrated loudness | Loudness range | True peak |
| --- | ---: | ---: | ---: |
| Main | −14.2 LUFS | 2.3 LU | −1.4 dBTP |
| Reels | −14.0 LUFS | 1.8 LU | −1.9 dBTP |

Measured on the rendered MP4s with ffmpeg `ebur128=peak=true` (footage/local/r6-loud-*.txt). Round 6 adds a last linear trim to the master (footage/mix.py). The narration's peaks rule out a linear gain, so loudnorm runs in dynamic mode and landed 0.5–0.6 LU under its target; the AAC encode then took the main cut to −14.6 LUFS, outside the ±0.5 band (round 5 sat on its edge at −14.5). The trim raises the master toward −14 LUFS and stops where its true peak reaches −2 dBTP: +0.34 dB on the main cut (master −14.2 LUFS, −2.0 dBTP) and +0.39 dB on the Reels (−14.0 LUFS, −2.0 dBTP). The encode raises each true peak by 0.1–0.6 dB, so both stay under −1 dBTP.

## ElevenLabs credits

footage/calls.jsonl logs every call twice (reserved, then the reported credits).

| | Credits |
| --- | ---: |
| Spent before round 4 (rounds 1 to 3) | 559 |
| Round 4 text to speech: pin2 | 15 |
| Round 4 speech-to-text: main 19, reels 7 | 26 |
| Round 5 speech-to-text: main 19, reels 7, and one superseded reels check 7 | 33 |
| Round 6: no text to speech, no speech-to-text | 0 |
| **Total of the 1,000 allowed** | **633** (367 left) |

Rounds 5 and 6 recorded no new takes: they move existing ones (round 6 also splits 'look', 'pin2' and 'history' in their pauses). Reused unchanged: frame2, name2, window2, edit2, price, open, look (round 2); dropin, grid, close3 (round 3); pin2 (round 4); mark, private, memory, record, history (round 1). The superseded reels check ran before "Drop it" moved 0.05 s earlier (2.40 to 2.35 s). No sound effects were generated; no purchase, plan change or top-up.

## Checks

- `npx --yes hyperframes@0.10.4 check`: both cuts pass (`ok: true`, 0 errors; lint, runtime, motion, contrast and audio 0 findings; footage/local/r6-check-*.json). Warnings kept:
  - Platform safe zones (main 25, Reels 23; round 5: 34 and 20): the same kinds as in rounds 1 to 5, the 80 px side margins inside TikTok's side insets and the Reels' footnote and 15.1 figure near the top and bottom insets. The count moves with the sample times; round 6 adds no new element near an inset.
  - Two short lines, as in round 3 to 5: "Drag the corner thumbnail into another app." (1.30 s, floor 1.95 s; see "Not done") and the name card's subtitle (1.44 s main, 1.43 s Reels; floor 1.72 s).
  - Reels: two info notes on the end card's and name card's marks, whose animated slats start outside their boxes.
- Snapshots: every beat of both cuts at phone size (360 px wide), from the renders (snaps/main-contact.png, snaps/reels-contact.png, snaps/*-phone/).
- Frame by frame at 0.1 s on the final renders, with the expected word under each frame (footage/local/r6-steps/): every scene change and every in-plate move in both cuts (r6-main-1.png to r6-main-4.png, r6-reels-1.png); the same instants on the round-5 renders for comparison (r5-*.png); drafts on the way (d2-*, final-*, final2-*).
- Speech-to-text: not run (it bills ElevenLabs credits). The narration is checked by placement instead: each take's round-5 word times, shifted by its new placement (SPEC's narration table), give the expected word under every strip frame (footage/local/r6-expected-*.json, written by footage/local/expected.mjs; the strips by footage/local/strips.py).
- Loudness and true peak as above.
- Filming: none in round 6; every change is cut from the takes and plates on disk.
- The cover was not rebuilt: frame 0 and the cover's sources are unchanged. The upload ZIP, contact sheets and phone snapshots were rebuilt from the round-6 renders (footage/package.py). The round-5 renders are kept in renders/r5/.

## Not done, with the reason

- **Thicker selection outline (round-1 fix 3).** Still declined: it would misrepresent the app's UI. Round 4 raises the contrast through the app's own dim instead (REVIEW.md, round 4 item 1).
- **The drop lands at 2.73 s, not 2.6 s (round-4 review item 1).** The voice's gaps are closed to 0.17 s and 0.11 s of silence and the selection still finishes on "need" (1.93 s); the landing comes with "Drop it".
- **The pin's page makes one jump, not several (round-4 review item 4).** The take scrolls the page once; that scroll plays at 6× as one jump of a whole plate height. More jumps would need a new take.
- **The line insets are 1.75× and 1.69× the plates, not 2× (round-4 review item 3).** At 2× the sentence and the Steps line no longer fit whole in 1,000 px.
- **"Your shortcuts." stays** although the voice says "Make every shortcut yours.": the round-3 review's item 5 lists six headlines and not this one, and the spoken phrase does not fit on one headline line.
- **The silence after the memory line is still the longest (2.42 s, was 2.72 s; round 6).** The proof card's second row now carries two figures, and its reading floor (2.18 s for 8 words) sets how soon the card can cut; the rows land on "idle", so the silence is their reading time.
- **The drop beat's subline reads for 1.30 s (was 1.50 s; round 6).** It is the round-3 short-line warning: the beat is 1.5 s, and the headline now clears 0.2 s before the name card so it never sits under the mark.
- **The Reels' recording-to-GIF change stays a straight cut (round 6).** The GIF is a different recording from the live take, so there is no region to narrow onto as the main cut does for the MP4.
