"""Round-2 and round-3 plates: real product pixels, graded, with sub-pixel camera moves.

Usage: py plates2.py STAGE [name ...]   (STAGE is the scratchpad that holds walk/raw.mp4 and shots/)

Each shot reads one or more segments of a take, plays them at a speed, frames them with a camera
(keyframes of centre and width in source pixels, eased between) and holds the last frame to fill
its running time. A segment is (in, out) at the shot's speed, (in, out, speed), or ('hold', seconds),
which repeats the last frame while the camera keeps moving. The camera resamples with Lanczos from
the source frame, so a push-in shows real detail instead of an enlarged plate.
"""
import math, subprocess as sp, sys
from pathlib import Path
import numpy as np
from PIL import Image
from scipy import ndimage

root = Path(__file__).resolve().parents[1]
stage = Path(sys.argv[1])
takes = root / 'footage/takes'
out = root / 'assets'
out.mkdir(exist_ok=True)
walk = stage / 'walk/raw.mp4'
result = takes / 'r2-record/ScreenCut Recording 2026-12-02 at 21.27.55.mp4'
gif = takes / 'r2-record/ScreenCut Recording 2026-12-02 at 22.20.06.gif'
GRADE = 'colorchannelmixer=rr=1.25:gg=1.305:bb=1.36'
# The evening takes need the same neutral-patch trim as the first cut's new footage: graded page
# whites measured (244,234,226) on #f6f7f9 and (231,218,201) on #e7e5dd. The round-3 hook take
# (r2-hook) measures the same: (231,218,201) graded, (231,229,221) with the trim, on #e7e5dd.
TRIM = 'colorchannelmixer=rr=1:gg=1.0505:bb=1.0995'
# ScreenCut's own MP4 decodes with its page white at (255,255,252) and its #2f6bff bars at (46,106,251):
# blue sits 1.5% low, which read as cream beside the graded footage. Its GIF decodes neutral (255,255,255).
MP4_TRIM = 'colorchannelmixer=bb=1.02'
# Round 4: one mixer per new take, measured on a known colour in that take so it comes out exact.
#  'hook4' (r2-hook, round 4): page #e7e5dd decodes (185,167,148); #f7f6f0 then lands at (245,244,237).
#  'spot4' (r2-spot): card #ffffff decodes (203,184,170); page #f6f7f9 (195,179,166) then lands at (245,248,249).
MIX = {
 'hook4': 'colorchannelmixer=rr=1.2486:gg=1.3713:bb=1.4932',
 'spot4': 'colorchannelmixer=rr=1.2562:gg=1.3859:bb=1.5',
}
FPS = 30
# Round 6: every plate runs TAIL seconds past its running time on its last picture, so the timeline can keep
# it on screen while it hands over to the next scene (compose.mjs overlaps the two by up to 0.3 s).
TAIL = 0.4
# Round 6: while the camera moves faster than this many output pixels a frame, each frame averages several
# camera positions across half a frame (a 180-degree shutter), so a fast eased move blurs instead of stepping.
BLUR_FROM = 6

# name: source, grade ('new', 'old', 'mp4' or None), segments, speed, size (W, H), running seconds,
# camera [(t, cx, cy, width)] in output seconds and source pixels, and optionally a post effect (see FX).
# Two camera keys 0.0001 s apart make a cut inside a plate. Round 6 keeps such a cut only where it falls on
# the app's own change (the edit plates' match cuts); the window, timer, History and shortcuts cuts are now
# eased moves of 0.24-0.3 s, and the hook hands over to the drop as one camera pan.
shots = {
 # Round 4 (take r2-hook, filmed again; round 3's is r2-hook-v2): the drag starts below the title at the
 # wave's left edge, so the loupe never crosses "Night tide". The tide stops dead as the shortcut freezes the
 # screen (2.95 s, 0.35 s in); 0.22 s of waiting is cut so the dim lands with the freeze (3.20 s).
 # Round 5: the voice gaps are closed, so the selection is drawn faster (1.21x) and completes (5.10 s) at
 # 1.93 s, on "need" (1.95 s); 0.24 s of holding before the release is cut, and the overlay closes on
 # release (5.467 s) at 2.07 s.
 'hook':   (takes/'r2-hook.mp4', 'hook4', [(2.60, 2.97), (3.19, 5.10, 1.2089), (5.10, 5.16), (5.40, 5.50)],
            1.0, (1000, 800), 2.1, [(0, 1229, 722, 960), (2.1, 1229, 722, 880)]),
 # The thumbnail is in the corner from the release (5.467 s). Round 5: the cursor's wait at the selection
 # corner (5.60-5.95 s) is cut and its trip to the thumbnail plays at 3x; 6.87-7.47 s, while Windows shows its
 # red no-drop badge over the thumbnail itself, is still cut out. The artwork lands at 7.733 s (0.63 s in).
 # Round 6: the plate opens on the hook's last framing (it continues the same take from 5.50 s), and the camera
 # pans with the cursor to the corner thumbnail, arriving at 0.4 s as the cursor picks it up (0.38 s), so the
 # scene change is one camera move instead of a cut.
 'drop':   (takes/'r2-hook.mp4', 'hook4', [(5.50, 5.60), (5.95, 6.86, 3.0), (7.50, 8.20)], 1.0, (1000, 800), 1.5,
            [(0, 1229, 722, 880), (0.4, 2100, 1080, 900)]),
 # Round 5: pushed in to 1.45x on the window (x 727-1415, y 400-950): its left and bottom edges, where the hover
 # outline meets the dimmed backdrop, "Night tide", the cursor and the loupe, with the frame's top in the gap
 # between "COASTAL SERIES" and the title. The click closes the overlay (7.30 s, 1.13 s in).
 # Round 6: the camera follows the capture to the screen's corner in 0.22 s (1.10-1.32 s) instead of cutting
 # there, arriving as the thumbnail of the captured window slides in (from 7.367 s, 1.17 s in).
 'window': (takes/'r2-window.mp4', 'new', [(5.0, 7.28, 2.0118), (7.32, 8.4, 1.0)], 1.0, (1000, 800), 1.85,
            [(0, 1071, 675, 688), (1.10, 1071, 675, 688), (1.32, 2360, 1280, 400)]),
 'edge':   (takes/'r2-window.mp4', 'new', [(11.2, 14.4)], 1.73, (1000, 800), 1.85,
            [(0, 1210, 606, 1100), (0.55, 1210, 606, 1100), (1.05, 1570, 915, 560)]),
 # The ticket capture only (its canvas is x 463-1713, y 357-1169, the plate shares its proportions): the
 # whole capture, then a push-in to steps 1 and 2 that stays inside it and starts below the paragraph.
 'mark':   (walk, 'old', [(16.0, 24.3)], 1.9, (1000, 650), 4.9,
            [(0, 1088, 761, 1228), (2.75, 1088, 761, 1228), (3.25, 860, 911, 760)]),
 # Round 5: a second camera on the same moments for the band below the plate, at 1.42x the source (1.75x the
 # plate): the annotated sentence up to the "stops at 99%" box (the crop ends in the 4 px between the box and
 # "and"), the second line, and the highlighted Steps line with its step 1, every line whole.
 'markin': (walk, 'old', [(16.0, 24.3)], 1.9, (1000, 228), 4.9,
            [(0, 849.5, 652, 705)]),
 # Centred on the capture's canvas (x 678-1498, y 432-1094) so no editor chrome or black shows.
 'note':   (takes/'r2-editor.mp4', 'new', [(7.9, 9.7)], 1.44, (1000, 844), 1.25,
            [(0, 1030, 730, 696)]),
 # Round 6: the crop tool is already open at the end of this segment, so the camera pulls back to the crop
 # plate's framing of the whole editor (1.30-1.62 s) and the cut to 'crop' is a match on the same framing.
 'pixelate': (takes/'r2-editor.mp4', 'new', [(10.9, 12.9)], 1.21, (1000, 844), 1.65,
            [(0, 1030, 730, 696), (1.30, 1030, 730, 696), (1.62, 1087.5, 719.5, 956)]),
 # Round 5: the editor window spans x 608-1567, y 316-1123; the frame now stops 1.5 px inside it on every
 # side, so neither the stage window beside it (x 1568 on) nor the backdrop shows at its edges.
 'crop':   (takes/'r2-editor.mp4', 'new', [(13.2, 15.7)], 1.92, (1000, 844), 1.3,
            [(0, 1087.5, 719.5, 956)]),
 'mat':    (takes/'r2-editor.mp4', 'new', [(18.6, 23.0)], 2.1, (1000, 844), 2.1,
            [(0, 1087.5, 719.5, 956)]),
 'redact': (walk, 'old', [(23.6, 27.4)], 1.0, (1000, 600), 3.8,
            [(0, 885, 963, 810)]),
 # Reels, round 4: the rows before Find private details blurs them (25.23 s, 0.63 s in), so the blur
 # happens on screen. Labels (x 503) to the blurred API key (x 1210), from below the rule above the rows
 # (y 738) to the buttons (y 1110), at 1.36x; 500 px tall so the feature line under it stays in the
 # platforms' safe area. Round 5: the beat is 4.0 s (the faster hook gives it 0.4 s), so the plate holds longer.
 'redactr': (walk, 'old', [(24.6, 27.4)], 1.0, (1000, 500), 4.0,
            [(0, 858, 940, 735)]),
 # Round 4 (take r2-spot): the redacted, annotated ticket; the spotlight's dim lands at 27.40 s (0.45 s in)
 # and the lit band (the "stops at 99%" sentence and the Steps line) is drawn by 27.93 s. The capture
 # (x 463-1713, y 357-1169) at 0.84x, so every line and the lit band are whole; the frame stops at y 1158,
 # above the editor's size and zoom chips (from y 1160), which sit over the capture's bottom margin.
 # Round 6: the beat is 2.0 s, so the lit ticket holds 0.35 s longer.
 'spot':   (takes/'r2-spot.mp4', 'spot4', [(26.95, 28.6)], 1.0, (1000, 672), 2.0,
            [(0, 1076, 757.5, 1190)]),
 # Round 5: the band below, framed as 'markin' (the take repeats the walkthrough's annotations at the same
 # place): the lit sentence and Steps line at 1.42x, with the spotlight's dim at the top and bottom edges.
 'spotin': (takes/'r2-spot.mp4', 'spot4', [(26.95, 28.6)], 1.0, (1000, 228), 2.0,
            [(0, 849.5, 652, 705)]),
 # The text selection at the card's full line length (x 64-1254), so no line is cut at the edge, in a
 # strip from below the tags to above the customer rows (round-2 fix 10: no data rows after redaction).
 # Round 5: the plate starts at 45.867 s, the first frame after the loupe has left the strip, with the
 # selection already across all three lines; it holds, then the release (46.15 s, 0.9 s in) brings the
 # toast. The strip is 180 px (was 190), so it stops at y 548, above the selection's size label.
 'text':   (walk, 'old', [(45.867, 45.95, 1.0), ('hold', 0.7), (45.95, 46.45)], 1.5, (1000, 180), 2.0,
            [(0, 659, 441, 1190)]),
 'colour': (walk, 'old', [(48.8, 50.8)], 1.05, (1000, 742), 1.9,
            [(0, 1846, 430, 552)]),
 # The list's subject column starts at x 202 and the pin ends at x 1640: both whole.
 # Round 5: the page under the pin is dimmed and the pin gets a deeper shadow (FX 'pin'), and the page's
 # scroll (10.15-12.70 s) plays at 6x, so it jumps a whole plate height under the pin in 0.43 s, on
 # "Pin a reference".
 'pin':    (takes/'r2-pin.mp4', 'new', [(9.6, 10.15, 1.0), (10.15, 12.70, 6.0), (12.70, 13.6, 1.0)], 1.0, (1000, 700), 2.2,
            [(0, 930, 650, 1520)], 'pin'),
 # Starts on the pill's "3" (it changes to 2 at 2.77 s) so the digit holds long enough to read.
 # Round 5: after the pill's "1" the plate cuts into the drag (6.80 s, the dim on, the cursor far enough down
 # that its size label and loupe are inside the frame), so the overlay's hint bar, which round 4's frame cut at
 # its right end, never shows; the frame takes in the whole loupe (to x 1432, y 1425) and the card's title
 # (from y 838). The release (8.00 s) closes the overlay and the thumbnail of the captured open menu arrives in
 # the corner (8.033 s). Round 6: the camera follows it there in 0.28 s (1.84-2.12 s) instead of cutting, and the
 # beat is 2.5 s, so the thumbnail holds 0.38 s once framed.
 'timer':  (takes/'r2-timer.mp4', 'new', [(1.85, 4.80, 2.125), (6.80, 7.60, 2.5), (7.60, 7.967, 2.5), (7.967, 8.6, 1.0)],
            1.0, (1000, 868), 2.5, [(0, 1110, 1126, 700), (1.84, 1110, 1126, 700), (2.12, 2360, 1266.5, 400)]),
 # From 4.9 s: the recording bar is on screen from 4.85 s, so the inset never opens on a blank frame.
 # Round 6: ScreenCut's own MP4 is the region x 660-1900, y 140-774 of this take (1240 x 634, found by matching
 # its frame against the take). Before the cut to it (1.75 s) the camera narrows onto that region with its top
 # edge at the plate's top (1.40-1.74 s), and compose.mjs clips the plate's foot to 512 px over the same time, so
 # the live recording becomes the saved MP4 in place.
 'record': (takes/'r2-record.mp4', 'new', [(4.9, 8.4)], 2.0, (1000, 576), 1.8,
            [(0, 1280, 480, 1320), (1.40, 1280, 480, 1320), (1.74, 1280, 497, 1240)]),
 'recbar': (takes/'r2-record.mp4', 'new', [(4.9, 8.4)], 2.0, (700, 150), 1.8,
            [(0, 1280, 808, 280)]),
 'result': (result, 'mp4', [(0.6, 1.7)], 1.0, (1000, 512), 1.1,
            [(0, 620, 317, 1240)]),
 'gif':    (gif, None, [(0.4, 2.0)], 1.0, (1000, 512), 1.6,
            [(0, 480, 245.5, 960)]),
 # Round 4: History (window x 798-1778, y 370-1070). The cursor clicks the newest recording (88.0 s, 0.4 s
 # in) and its preview fills the pane; then the camera pushes in 1.54x onto the third column, whose 0:05
 # recording tile shows, and the pane's preview with its play button and "0:06 · 915 x 820 · MP4 · Saved".
 # The frame (x 1140-1778, y 556-1008) stops between text lines: the column's labels end at 1002, the
 # pane's meta line at 992 and its buttons start at 1012; the second column's labels end at x 1135.
 # Round 5: the push-in is a cut (0.9 s in), since the eased move swept its edges across the labels and
 # buttons on its way. Round 6: a 0.3 s push-in (0.92-1.22 s), quick enough that the edges cross the labels
 # only in motion, with the shutter blur; both settled framings are round 5's. The beat is 1.9 s.
 'history': (walk, 'old', [(87.6, 89.4)], 1.0, (1000, 708), 2.0,
            [(0, 1288, 720, 980), (0.92, 1288, 720, 980), (1.22, 1459, 782.3, 638)]),
 # The shortcuts list card (x 1056-1709) from the Arrow row to the Pen clash, without the scrollbar.
 # Round 5: until the clash warnings insert (114.667 s, output frame 16) the frame stops at y 810, between the
 # Spotlight and Redact rows (round 4 cut the Redact row in half); from that frame it is the round-4 framing,
 # whose foot (y 831) falls between the Pen warning and the Spotlight row. The top stays at y 404.
 # Round 6: the reframe eases over 0.24 s from the insertion frame instead of cutting on it.
 'keys':   (walk, 'old', [(114.22, 116.96)], .83, (1000, 636), 2.7,
            [(0, 1382, 607.0, 638.8), (0.52, 1382, 607.0, 638.8), (0.76, 1382, 617.4, 672)]),
}


def ease(u):
    return 0.5 - 0.5 * math.cos(math.pi * min(max(u, 0.0), 1.0))


def camera(keys, t):
    if t <= keys[0][0]:
        return keys[0][1:]
    for a, b in zip(keys, keys[1:]):
        if t <= b[0]:
            k = ease((t - a[0]) / (b[0] - a[0]))
            return tuple(a[i] + (b[i] - a[i]) * k for i in (1, 2, 3))
    return keys[-1][1:]


def fit(box, size):
    """Shift a box that overhangs the decoded area by rounding back inside it (never resizes it)."""
    x0, y0, x1, y1 = box
    dx = -x0 if x0 < 0 else min(0, size[0] - x1)
    dy = -y0 if y0 < 0 else min(0, size[1] - y1)
    return (max(0, x0 + dx), max(0, y0 + dy), min(size[0], x1 + dx), min(size[1], y1 + dy))


def probe(file):
    s = sp.check_output(['ffprobe', '-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=width,height', '-of', 'csv=p=0', str(file)], text=True)
    return tuple(int(x) for x in s.strip().split(',')[:2])


def frames(file, grade, t0, t1, box):
    """Yield decoded frames of [t0, t1) at 30 fps, cropped to box (x, y, w, h)."""
    x, y, w, h = box
    vf = [f'fps={FPS}', f'crop={w}:{h}:{x}:{y}']
    if grade == 'mp4':
        vf.append(MP4_TRIM)
    elif grade in MIX:
        vf.append(MIX[grade])
    elif grade:
        vf.append(GRADE + (',' + TRIM if grade == 'new' else ''))
    p = sp.Popen(['ffmpeg', '-v', 'error', '-ss', f'{t0:.3f}', '-i', str(file), '-t', f'{t1 - t0:.3f}', '-vf', ','.join(vf),
                  '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-'], stdout=sp.PIPE)
    size = w * h * 3
    while True:
        buf = p.stdout.read(size)
        if len(buf) < size:
            break
        yield Image.frombuffer('RGB', (w, h), buf, 'raw', 'RGB', 0, 1)
    p.wait()


# Round 5: post effects, built once for the decoded region (x0, y0, w, h) and applied to each decoded frame.
# 'pin': the pinned capture (x 626-1641, y 409-951 in r2-pin, measured on its border) stays as filmed; the page
# around it is dimmed to 55% and darkened further by a soft shadow cast 22 px down from the pin, so it floats.
PIN = (626, 409, 1642, 952)


def pin_fx(region):
    x0, y0, w, h = region
    inside = np.zeros((h, w), bool)
    inside[PIN[1] - y0:PIN[3] - y0, PIN[0] - x0:PIN[2] - x0] = True
    cast = ndimage.shift(inside.astype(float), (22, 0), order=0)
    shade = ndimage.gaussian_filter(cast, 26)
    gain = np.where(inside, 1.0, 0.55 * (1 - 0.6 * np.clip(shade * 1.4, 0, 1)))[..., None]

    def apply(img):
        return Image.fromarray(np.clip(np.asarray(img).astype(np.float32) * gain + 0.5, 0, 255).astype(np.uint8))
    return apply


FX = {'pin': pin_fx}


def render(name, spec):
    src, grade, segs, speed, (W, H), length, cam = spec[:7]
    fx = FX[spec[7]] if len(spec) > 7 else None
    sw, sh = probe(src)
    # Decode only the area any camera position can see.
    boxes = []
    for t, cx, cy, cw in cam:
        ch = cw * H / W
        boxes.append((cx - cw / 2, cy - ch / 2, cx + cw / 2, cy + ch / 2))
    x0 = max(0, int(min(b[0] for b in boxes)) - 2); y0 = max(0, int(min(b[1] for b in boxes)) - 2)
    x1 = min(sw, math.ceil(max(b[2] for b in boxes)) + 2); y1 = min(sh, math.ceil(max(b[3] for b in boxes)) + 2)
    for b in boxes:
        assert b[0] >= -1 and b[1] >= -1 and b[2] <= sw + 1 and b[3] <= sh + 1, (name, 'camera leaves the frame', b)
    region = (x0, y0, (x1 - x0) // 2 * 2, (y1 - y0) // 2 * 2)
    post = fx(region) if fx else (lambda img: img)
    enc = sp.Popen(['ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', str(FPS), '-i', '-',
                    '-c:v', 'libx264', '-preset', 'fast', '-crf', '16', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', str(out / (name + '.mp4'))],
                   stdin=sp.PIPE)
    total = round((length + TAIL) * FPS)
    k = 0
    frame = None

    def view(img, t):
        cx, cy, cw = camera(cam, t)
        ch = cw * H / W
        box = fit((cx - cw / 2 - x0, cy - ch / 2 - y0, cx + cw / 2 - x0, cy + ch / 2 - y0), img.size)
        return img.resize((W, H), Image.LANCZOS, box=box)

    def emit(img):
        nonlocal k
        t = k / FPS
        # How far the picture moves in one frame, in output pixels (a pan, or the edges of a push-in).
        a, b = camera(cam, t - 0.5 / FPS), camera(cam, t + 0.5 / FPS)
        move = W / b[2] * (math.hypot(b[0] - a[0], b[1] - a[1]) + abs(b[2] - a[2]) / 2)
        if move > BLUR_FROM:
            n = min(12, math.ceil(move / 4))
            acc = np.zeros((H, W, 3), np.float32)
            for i in range(n):
                acc += np.asarray(view(img, t + (i / (n - 1) - 0.5) * 0.5 / FPS), np.float32)
            enc.stdin.write(np.clip(acc / n + 0.5, 0, 255).astype(np.uint8).tobytes())
        else:
            enc.stdin.write(view(img, t).tobytes())
        k += 1

    for seg in segs:
        if seg[0] == 'hold':
            for _ in range(round(seg[1] * FPS)):
                if k < total:
                    emit(frame)
            continue
        a, b = seg[0], seg[1]
        rate = seg[2] if len(seg) > 2 else speed
        decoded = frames(src, grade, a, b, region)
        have = -1
        n = round((b - a) / rate * FPS)
        for i in range(n):
            if k >= total:
                break
            want = min(round(i * rate), round((b - a) * FPS) - 1)
            while have < want:
                nxt = next(decoded, None)
                if nxt is None:
                    break
                frame, have = post(nxt), have + 1
            emit(frame)
        decoded.close()
    # Hold the last picture (with the camera still moving if it has keys left) to the running time.
    while k < total:
        emit(frame)
    enc.stdin.close()
    enc.wait()
    print(name, f'{W}x{H}', f'{length:.2f}s + {TAIL:.2f}s hold', 'scale', f'{W / max(c[3] for c in cam):.2f}-{W / min(c[3] for c in cam):.2f}x')


for name, spec in shots.items():
    if sys.argv[2:] and name not in sys.argv[2:]:
        continue
    render(name, spec)


def still(src, t):
    """One graded RGB frame of a video (t seconds) or a PNG (t None)."""
    args = ['ffmpeg', '-v', 'error'] + (['-ss', str(t)] if t is not None else []) + ['-i', str(src), '-frames:v', '1', '-vf', GRADE,
                                                                                     '-f', 'image2pipe', '-c:v', 'png', '-']
    import io
    return np.asarray(Image.open(io.BytesIO(sp.check_output(args))).convert('RGB'))


def pill(name, src, t, box, seed, lo=-1, dark=60):
    """Round 3: cut a toast out on its own rounded shape. The toast's fill (between `lo` and `dark`) is the
    region holding the seed point (box coordinates, on the fill); its text and swatch are the holes inside
    it. Everything else (the page, the toast's own shadow, the editor's near-black border) becomes
    transparent, so no backing slab shows in the film."""
    x, y, w, h = box
    rgb = still(src, t)[y:y + h, x:x + w]
    lum = rgb.mean(2)
    # The opening drops one- and two-pixel lines (such as an anti-aliased canvas edge) that touch the toast.
    labels, n = ndimage.label(ndimage.binary_opening((lum > lo) & (lum < dark), iterations=2))
    assert labels[seed[1], seed[0]], (name, 'seed is not on the toast fill')
    body = ndimage.binary_fill_holes(labels == labels[seed[1], seed[0]])
    ys, xs = np.where(body)
    assert xs.min() > 0 and ys.min() > 0 and xs.max() < w - 1 and ys.max() < h - 1, (name, 'toast touches the box edge')
    y0, y1, x0, x1 = ys.min() - 1, ys.max() + 2, xs.min() - 1, xs.max() + 2
    # A half-pixel soft edge keeps the rounded corners smooth once the inset is scaled up.
    alpha = np.clip(ndimage.gaussian_filter(body.astype(float), 0.5) * 1.1, 0, 1)[y0:y1, x0:x1]
    rgba = np.dstack([rgb[y0:y1, x0:x1], np.round(alpha * 255).astype(np.uint8)])
    Image.fromarray(rgba, 'RGBA').save(out / (name + '.png'))
    print(name, f'{x1 - x0}x{y1 - y0}')


pills = {
 # The editor's toast after Find private details: its fill grades to about 17, the editor border to 2-6.
 'redacted': (walk, 26.0, (870, 1120, 440, 90), (60, 34), 9),
 'copied': (stage / 'shots/06-toast-text.png', None, (215, 130, 370, 100), (100, 30), -1),
 'swatch': (stage / 'shots/08-toast-colour.png', None, (285, 130, 235, 95), (60, 28), -1),
}
for name, (src, t, box, seed, lo) in pills.items():
    if sys.argv[2:] and name not in sys.argv[2:]:
        continue
    pill(name, src, t, box, seed, lo)
