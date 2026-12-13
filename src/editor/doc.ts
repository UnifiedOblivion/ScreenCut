// The editor's document: the original capture stays untouched and every annotation is a shape
// in image pixels, so each one can be moved, resized or restyled until the editor closes, and
// again the next time it opens (the document is kept with the capture). Crop is a rectangle, not
// a cut: widening it later brings the pixels back.

export type Pt = { x: number; y: number };
export type Box = { x: number; y: number; w: number; h: number };

export type Tool = "select" | "arrow" | "line" | "rect" | "ellipse" | "text" | "step" | "highlight" | "pen" | "spotlight" | "redact" | "crop" | "background";

type Base = { id: number; color: string };
export type Shape =
  | (Base & { kind: "arrow" | "line"; a: Pt; b: Pt; width: number })
  | (Base & { kind: "rect" | "ellipse"; box: Box; width: number; fill: boolean })
  | (Base & { kind: "highlight"; box: Box })
  | (Base & { kind: "spotlight"; box: Box })
  | (Base & { kind: "redact"; box: Box; mode: "pixelate" | "blur" | "solid" })
  | (Base & { kind: "pen"; pts: Pt[]; width: number })
  | (Base & { kind: "text"; at: Pt; text: string; size: number; bg: boolean; w?: number; h?: number })
  | (Base & { kind: "step"; at: Pt; n: number; size: number });

/** A backdrop around the finished image, for posting it: a fill, padding as a share of the
 *  image's longer side, rounded corners and a soft shadow. */
export type Frame = { fill: FillId; pad: 0.04 | 0.08 | 0.12; round: boolean; shadow: boolean };
export type FillId = "ink" | "pearl" | "dusk" | "ocean" | "mint" | "ember";

export type Doc = { v: 1; crop: Box | null; shapes: Shape[]; frame?: Frame | null };

export const FILLS: { id: FillId; name: string; stops: string[] }[] = [
  { id: "ink", name: "Ink", stops: ["#1c1c22", "#0e0e12"] },
  { id: "pearl", name: "Pearl", stops: ["#f7f7f9", "#e4e4ea"] },
  { id: "dusk", name: "Dusk", stops: ["#6d5dfc", "#e86fb0"] },
  { id: "ocean", name: "Ocean", stops: ["#1f6fff", "#22c7d6"] },
  { id: "mint", name: "Mint", stops: ["#1fbf8f", "#9be15d"] },
  { id: "ember", name: "Ember", stops: ["#ff8a3d", "#ff4d6d"] },
];
export const defaultFrame = (fill: FillId = "dusk"): Frame => ({ fill, pad: 0.08, round: true, shadow: true });

/** The image's area (its crop) and the frame's around it, in image pixels. */
export function frameGeom(doc: Doc, w: number, h: number) {
  const c = doc.crop ?? { x: 0, y: 0, w, h };
  const f = doc.frame;
  if (!f) return { c, outer: c, pad: 0, r: 0 };
  const pad = Math.round(Math.max(c.w, c.h) * f.pad);
  const r = f.round ? Math.round(Math.max(6, Math.min(c.w, c.h) * 0.018)) : 0;
  return { c, outer: { x: c.x - pad, y: c.y - pad, w: c.w + 2 * pad, h: c.h + 2 * pad }, pad, r };
}

/** A fill's look in a swatch, as CSS. */
export function fillCss(id: FillId) {
  const f = FILLS.find((x) => x.id === id) ?? FILLS[0];
  return `linear-gradient(135deg, ${f.stops[0]}, ${f.stops[1]})`;
}

export const emptyDoc = (): Doc => ({ v: 1, crop: null, shapes: [] });

export const INKS = [
  { name: "Rose", value: "#ff4d5e" },
  { name: "Amber", value: "#ffb224" },
  { name: "Mint", value: "#2fd47b" },
  { name: "Blue", value: "#3d8bff" },
  { name: "Violet", value: "#8b78ff" },
  { name: "White", value: "#ffffff" },
  { name: "Ink", value: "#111118" },
];
/** The highlighter's inks: it multiplies, so White leaves no mark and Ink has no highlight of its
 *  own. These are the first of INKS, so the keys 1 to 5 still pick them. */
export const HIGHLIGHT_INKS = INKS.slice(0, 5);

/** The tools that leave a mark. The editor opens on the one used last. */
export const DRAW_TOOLS: Tool[] = ["arrow", "line", "rect", "ellipse", "text", "step", "highlight", "pen", "spotlight", "redact"];

/** Stroke presets (S, M, L) in image pixels at 100%: chosen per capture size so a 4K capture
 *  does not get hairlines. */
export function widths(imgW: number, imgH: number): number[] {
  const k = Math.max(1, Math.min(2.5, Math.max(imgW, imgH) / 1600));
  return [2, 4, 7].map((w) => Math.round(w * k * 10) / 10);
}

export function normBox(a: Pt, b: Pt): Box {
  return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(b.x - a.x), h: Math.abs(b.y - a.y) };
}

export function boundsOf(s: Shape, ctx?: CanvasRenderingContext2D): Box {
  switch (s.kind) {
    case "arrow":
    case "line": {
      const p = s.width * 2;
      const b = normBox(s.a, s.b);
      return { x: b.x - p, y: b.y - p, w: b.w + 2 * p, h: b.h + 2 * p };
    }
    case "rect":
    case "ellipse":
    case "highlight":
    case "spotlight":
    case "redact":
      return s.box;
    case "pen": {
      if (!s.pts.length) return { x: 0, y: 0, w: 0, h: 0 };
      let minX = s.pts[0].x;
      let maxX = minX;
      let minY = s.pts[0].y;
      let maxY = minY;
      for (let i = 1; i < s.pts.length; i++) {
        const pt = s.pts[i];
        if (pt.x < minX) minX = pt.x;
        else if (pt.x > maxX) maxX = pt.x;
        if (pt.y < minY) minY = pt.y;
        else if (pt.y > maxY) maxY = pt.y;
      }
      const p = s.width;
      return { x: minX - p, y: minY - p, w: maxX - minX + 2 * p, h: maxY - minY + 2 * p };
    }
    case "text": {
      const m = measureText(s, ctx);
      return { x: s.at.x, y: s.at.y, w: m.w, h: m.h };
    }
    case "step": {
      const r = s.size / 2;
      return { x: s.at.x - r, y: s.at.y - r, w: s.size, h: s.size };
    }
  }
}

let measurer: CanvasRenderingContext2D | null = null;
const textMetricsCache = new Map<string, { w: number; h: number; contentH: number; lh: number; pad: number; lines: string[] }>();
export function textFont(size: number) {
  return `600 ${size}px "Geist Variable", "Segoe UI Variable Text", "Segoe UI", sans-serif`;
}
function wrapText(c: CanvasRenderingContext2D, text: string, maxW: number): string[] {
  const out: string[] = [];
  for (const para of text.split("\n")) {
    if (!para) {
      out.push("");
      continue;
    }
    const tokens = para.match(/\S+|\s+/g) ?? [para];
    let line = "";
    for (const tok of tokens) {
      const cand = line + tok;
      if (c.measureText(cand).width <= maxW) {
        line = cand;
        continue;
      }
      if (line) {
        out.push(line.trimEnd());
        line = "";
      }
      if (/^\s+$/.test(tok)) continue;
      if (c.measureText(tok).width <= maxW) {
        line = tok;
      } else {
        // Break an overly long single word at character boundaries so it never spills out.
        let chunk = "";
        for (const ch of tok) {
          if (chunk && c.measureText(chunk + ch).width > maxW) {
            out.push(chunk);
            chunk = ch;
          } else {
            chunk += ch;
          }
        }
        line = chunk;
      }
    }
    out.push(line);
  }
  return out.length ? out : [""];
}
export function measureText(s: Extract<Shape, { kind: "text" }>, ctx?: CanvasRenderingContext2D) {
  const rw = s.w !== undefined ? Math.round(s.w * 2) / 2 : "";
  const rh = s.h !== undefined ? Math.round(s.h * 2) / 2 : "";
  const key = `${s.size}:${s.bg ? 1 : 0}:${rw}:${rh}:${s.text}`;
  const cached = textMetricsCache.get(key);
  if (cached) return cached;
  const c = ctx ?? (measurer ??= document.createElement("canvas").getContext("2d")!);
  c.save();
  c.font = textFont(s.size);
  const lh = s.size * 1.25;
  const pad = s.bg ? s.size * 0.4 : 0;
  let w: number;
  let lines: string[];
  if (s.w !== undefined) {
    const minW = Math.max(s.size * 1.5, 24) + pad * 2;
    w = Math.max(s.w, minW);
    const innerW = Math.max(s.size, w - pad * 2);
    lines = s.text ? wrapText(c, s.text, innerW) : [""];
  } else {
    lines = (s.text || " ").split("\n");
    let maxW = 0;
    for (let i = 0; i < lines.length; i++) {
      const mw = c.measureText(lines[i] || " ").width;
      if (mw > maxW) maxW = mw;
    }
    w = maxW + pad * 2;
  }
  c.restore();
  const contentH = lines.length * lh + pad * 2;
  const h = Math.max(s.h ?? 0, contentH);
  const res = { w, h, contentH, lh, pad, lines: s.text ? lines : [""] };
  if (textMetricsCache.size >= 128) textMetricsCache.clear();
  textMetricsCache.set(key, res);
  return res;
}

function distToSeg(p: Pt, a: Pt, b: Pt) {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const l2 = dx * dx + dy * dy || 1;
  const t = Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2));
  return Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy));
}

/** Topmost shape under p; `tol` is the grab distance in image pixels. */
export function hitTest(doc: Doc, p: Pt, tol: number): Shape | null {
  for (let i = doc.shapes.length - 1; i >= 0; i--) {
    const s = doc.shapes[i];
    if (hits(s, p, tol)) return s;
  }
  return null;
}

function inBox(b: Box, p: Pt, tol = 0) {
  return p.x >= b.x - tol && p.x <= b.x + b.w + tol && p.y >= b.y - tol && p.y <= b.y + b.h + tol;
}

function hits(s: Shape, p: Pt, tol: number): boolean {
  switch (s.kind) {
    case "arrow":
    case "line":
      return distToSeg(p, s.a, s.b) <= tol + s.width / 2;
    case "rect":
      if (s.fill) return inBox(s.box, p, tol);
      return inBox(s.box, p, tol + s.width / 2) && !inBox({ x: s.box.x + tol + s.width, y: s.box.y + tol + s.width, w: s.box.w - 2 * (tol + s.width), h: s.box.h - 2 * (tol + s.width) }, p);
    case "ellipse": {
      const cx = s.box.x + s.box.w / 2;
      const cy = s.box.y + s.box.h / 2;
      const rx = s.box.w / 2;
      const ry = s.box.h / 2;
      const d = Math.hypot((p.x - cx) / (rx || 1), (p.y - cy) / (ry || 1));
      if (s.fill) return d <= 1 + tol / Math.max(rx, ry, 1);
      return Math.abs(d - 1) * Math.min(rx, ry) <= tol + s.width / 2;
    }
    case "highlight":
    case "spotlight":
    case "redact":
      return inBox(s.box, p, tol);
    case "pen":
      for (let i = 1; i < s.pts.length; i++) if (distToSeg(p, s.pts[i - 1], s.pts[i]) <= tol + s.width / 2) return true;
      return false;
    case "text":
      return inBox(boundsOf(s), p, tol);
    case "step":
      return Math.hypot(p.x - s.at.x, p.y - s.at.y) <= s.size / 2 + tol;
  }
}

export function moveShape(s: Shape, dx: number, dy: number): Shape {
  const mv = (p: Pt) => ({ x: p.x + dx, y: p.y + dy });
  switch (s.kind) {
    case "arrow":
    case "line":
      return { ...s, a: mv(s.a), b: mv(s.b) };
    case "rect":
    case "ellipse":
    case "highlight":
    case "spotlight":
    case "redact":
      return { ...s, box: { ...s.box, x: s.box.x + dx, y: s.box.y + dy } };
    case "pen":
      return { ...s, pts: s.pts.map(mv) };
    case "text":
    case "step":
      return { ...s, at: mv(s.at) };
  }
}

/** Steps are numbered per ink colour in the order they were placed: red 1–3, then switching to
 *  blue starts back at 1 while red 1–3 stay intact. Removing or recolouring renumbers each colour. */
export function renumber(doc: Doc): Doc {
  const counts = new Map<string, number>();
  return {
    ...doc,
    shapes: doc.shapes.map((s) => {
      if (s.kind !== "step") return s;
      const n = (counts.get(s.color) ?? 0) + 1;
      counts.set(s.color, n);
      return s.n === n ? s : { ...s, n };
    }),
  };
}

/** The next step number for a given ink colour. */
export function nextStepNumber(doc: Doc, color: string): number {
  let n = 0;
  for (const s of doc.shapes) if (s.kind === "step" && s.color === color) n++;
  return n + 1;
}

// ---------------------------------------------------------------------------------------------
// Rendering. The same code draws the live view and the exported PNG, so what you see is what
// lands in the other app.

type RedactEntry =
  | { kind: "pixelate"; c: HTMLCanvasElement; tw: number; th: number; block: number }
  | { kind: "blur"; c: HTMLCanvasElement };

const MAX_REDACT_CACHE = 24;
const redactCache = new Map<string, RedactEntry>();
let livePixelateCanvas: HTMLCanvasElement | null = null;
let liveBlurCanvas: HTMLCanvasElement | null = null;

function releaseCanvas(c: HTMLCanvasElement) {
  c.width = 0;
  c.height = 0;
}

/** Releases cached redaction canvases and text metrics (call when switching captures or closing). */
export function clearEditorCaches() {
  for (const e of redactCache.values()) releaseCanvas(e.c);
  redactCache.clear();
  if (livePixelateCanvas) {
    releaseCanvas(livePixelateCanvas);
    livePixelateCanvas = null;
  }
  if (liveBlurCanvas) {
    releaseCanvas(liveBlurCanvas);
    liveBlurCanvas = null;
  }
  textMetricsCache.clear();
}

function redactTile(img: CanvasImageSource, s: Extract<Shape, { kind: "redact" }>, imgW: number, imgH: number, live: boolean): { e: RedactEntry; b: Box } | null {
  const b = clampBox(s.box, imgW, imgH);
  if (!b) return null;
  const key = `${s.mode}:${Math.round(b.x)},${Math.round(b.y)},${Math.round(b.w)},${Math.round(b.h)}`;
  if (!live) {
    const hit = redactCache.get(key);
    if (hit) {
      // Refresh LRU position.
      redactCache.delete(key);
      redactCache.set(key, hit);
      return { e: hit, b };
    }
  }
  let entry: RedactEntry;
  if (s.mode === "pixelate") {
    // Blocks big enough that text cannot be read back, at least 10 px.
    // Only the tiny downscaled grid is kept (often <1 KB), drawn scaled up with smoothing off.
    const block = Math.max(10, Math.round(Math.min(b.w, b.h) / 8));
    const tw = Math.max(1, Math.ceil(b.w / block));
    const th = Math.max(1, Math.ceil(b.h / block));
    const t = live ? (livePixelateCanvas ??= document.createElement("canvas")) : document.createElement("canvas");
    if (t.width !== tw || t.height !== th) {
      t.width = tw;
      t.height = th;
    }
    const tx = t.getContext("2d")!;
    tx.clearRect(0, 0, tw, th);
    tx.imageSmoothingEnabled = true;
    tx.imageSmoothingQuality = "high";
    tx.drawImage(img, b.x, b.y, b.w, b.h, 0, 0, tw, th);
    entry = { kind: "pixelate", c: t, tw, th, block };
  } else {
    const cw = Math.max(1, Math.round(b.w));
    const ch = Math.max(1, Math.round(b.h));
    const c = live ? (liveBlurCanvas ??= document.createElement("canvas")) : document.createElement("canvas");
    if (c.width !== cw || c.height !== ch) {
      c.width = cw;
      c.height = ch;
    }
    const x = c.getContext("2d")!;
    x.clearRect(0, 0, cw, ch);
    const r = Math.max(6, Math.min(b.w, b.h) / 10);
    x.filter = `blur(${r}px)`;
    // Draw with a margin so the blur does not fade to transparent at the edges.
    x.drawImage(img, b.x - r * 2, b.y - r * 2, b.w + r * 4, b.h + r * 4, -r * 2, -r * 2, b.w + r * 4, b.h + r * 4);
    x.filter = "none";
    entry = { kind: "blur", c };
  }
  if (!live) {
    if (redactCache.size >= MAX_REDACT_CACHE) {
      const oldest = redactCache.keys().next().value;
      if (oldest !== undefined) {
        const old = redactCache.get(oldest)!;
        releaseCanvas(old.c);
        redactCache.delete(oldest);
      }
    }
    redactCache.set(key, entry);
  }
  return { e: entry, b };
}

function clampBox(b: Box, w: number, h: number): Box | null {
  const x0 = Math.max(0, b.x);
  const y0 = Math.max(0, b.y);
  const x1 = Math.min(w, b.x + b.w);
  const y1 = Math.min(h, b.y + b.h);
  return x1 - x0 >= 1 && y1 - y0 >= 1 ? { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } : null;
}

export function arrowHead(a: Pt, b: Pt, width: number) {
  const len = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  const head = Math.min(len * 0.6, Math.max(12, width * 4.2));
  const ux = (b.x - a.x) / len;
  const uy = (b.y - a.y) / len;
  const half = head * 0.55;
  const base = { x: b.x - ux * head, y: b.y - uy * head };
  return { tip: b, left: { x: base.x - uy * half, y: base.y + ux * half }, right: { x: base.x + uy * half, y: base.y - ux * half }, base, head };
}

/** Readable text colour on a fill. */
/** Text colour on an ink: whichever of white or near-black has more contrast (WCAG luminance;
 *  the two tie at L = 0.179). Mint, amber and white labels take dark text. */
export function onColor(c: string) {
  const n = parseInt(c.slice(1), 16);
  const lin = (v: number) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  const L = 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
  return L > 0.179 ? "#111118" : "#ffffff";
}

export function drawShape(ctx: CanvasRenderingContext2D, s: Shape, img: CanvasImageSource, imgW: number, imgH: number, live = false) {
  ctx.save();
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  switch (s.kind) {
    case "line":
      ctx.strokeStyle = s.color;
      ctx.lineWidth = s.width;
      ctx.beginPath();
      ctx.moveTo(s.a.x, s.a.y);
      ctx.lineTo(s.b.x, s.b.y);
      ctx.stroke();
      break;
    case "arrow": {
      const h = arrowHead(s.a, s.b, s.width);
      // A thin dark keyline under the arrow keeps it legible on busy or same-coloured pixels.
      ctx.strokeStyle = "rgba(0,0,0,0.28)";
      ctx.lineWidth = s.width + 2;
      ctx.beginPath();
      ctx.moveTo(s.a.x, s.a.y);
      ctx.lineTo(h.base.x, h.base.y);
      ctx.stroke();
      ctx.strokeStyle = s.color;
      ctx.lineWidth = s.width;
      ctx.beginPath();
      ctx.moveTo(s.a.x, s.a.y);
      ctx.lineTo(h.base.x + (h.tip.x - h.base.x) * 0.3, h.base.y + (h.tip.y - h.base.y) * 0.3);
      ctx.stroke();
      ctx.fillStyle = s.color;
      ctx.beginPath();
      ctx.moveTo(h.tip.x, h.tip.y);
      ctx.lineTo(h.left.x, h.left.y);
      ctx.lineTo(h.right.x, h.right.y);
      ctx.closePath();
      ctx.lineWidth = Math.max(1, s.width * 0.35);
      ctx.strokeStyle = s.color;
      ctx.fill();
      ctx.stroke();
      break;
    }
    case "rect":
    case "ellipse": {
      ctx.beginPath();
      if (s.kind === "rect") {
        const r = Math.min(s.width * 1.5, s.box.w / 2, s.box.h / 2);
        ctx.roundRect(s.box.x, s.box.y, s.box.w, s.box.h, r);
      } else {
        ctx.ellipse(s.box.x + s.box.w / 2, s.box.y + s.box.h / 2, s.box.w / 2, s.box.h / 2, 0, 0, Math.PI * 2);
      }
      if (s.fill) {
        ctx.fillStyle = s.color;
        ctx.fill();
      } else {
        ctx.strokeStyle = s.color;
        ctx.lineWidth = s.width;
        ctx.stroke();
      }
      break;
    }
    case "spotlight":
      // Drawn together by drawDoc (the dimming is everything outside every spotlight).
      break;
    case "highlight":
      ctx.globalCompositeOperation = "multiply";
      ctx.fillStyle = s.color === "#111118" ? "#ffe066" : s.color;
      ctx.globalAlpha = 0.42;
      ctx.fillRect(s.box.x, s.box.y, s.box.w, s.box.h);
      break;
    case "redact": {
      if (s.mode === "solid") {
        const b = clampBox(s.box, imgW, imgH);
        if (b) {
          ctx.fillStyle = "#111118";
          ctx.fillRect(b.x, b.y, b.w, b.h);
        }
        break;
      }
      const t = redactTile(img, s, imgW, imgH, live);
      if (t) {
        if (t.e.kind === "pixelate") {
          ctx.beginPath();
          ctx.rect(t.b.x, t.b.y, t.b.w, t.b.h);
          ctx.clip();
          ctx.imageSmoothingEnabled = false;
          ctx.drawImage(t.e.c, 0, 0, t.e.tw, t.e.th, t.b.x, t.b.y, t.e.tw * t.e.block, t.e.th * t.e.block);
        } else {
          ctx.drawImage(t.e.c, t.b.x, t.b.y, t.b.w, t.b.h);
        }
      }
      break;
    }
    case "pen": {
      const pts = s.pts;
      const n = pts.length;
      if (n < 2) break;
      ctx.strokeStyle = s.color;
      ctx.lineWidth = s.width;
      ctx.beginPath();
      ctx.moveTo(pts[0].x, pts[0].y);
      // Curves through the midpoints, each point as the control: a fast stroke reads as one line
      // rather than a chain of straight pieces. It still starts and ends on its own points.
      let p = pts[1];
      for (let i = 2; i < n; i++) {
        const q = pts[i];
        ctx.quadraticCurveTo(p.x, p.y, (p.x + q.x) / 2, (p.y + q.y) / 2);
        p = q;
      }
      ctx.lineTo(p.x, p.y);
      ctx.stroke();
      break;
    }
    case "text": {
      const m = measureText(s, ctx);
      ctx.font = textFont(s.size);
      ctx.textBaseline = "top";
      if (s.bg) {
        ctx.fillStyle = s.color;
        ctx.beginPath();
        ctx.roundRect(s.at.x, s.at.y, m.w, m.h, Math.min(s.size * 0.3, m.w / 2, m.h / 2));
        ctx.fill();
        ctx.fillStyle = onColor(s.color);
      } else {
        // An outline in the opposite tone keeps plain text readable over anything.
        ctx.lineWidth = Math.max(2, s.size * 0.14);
        ctx.strokeStyle = s.color === "#ffffff" ? "rgba(17,17,24,0.85)" : "rgba(255,255,255,0.92)";
        m.lines.forEach((l, i) => ctx.strokeText(l, s.at.x, s.at.y + i * m.lh + s.size * 0.08));
        ctx.fillStyle = s.color;
      }
      m.lines.forEach((l, i) => ctx.fillText(l, s.at.x + m.pad, s.at.y + m.pad + i * m.lh + s.size * 0.08));
      break;
    }
    case "step": {
      const r = s.size / 2;
      ctx.fillStyle = "rgba(0,0,0,0.25)";
      ctx.beginPath();
      ctx.arc(s.at.x, s.at.y + r * 0.08, r + r * 0.08, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = s.color;
      ctx.beginPath();
      ctx.arc(s.at.x, s.at.y, r, 0, Math.PI * 2);
      ctx.fill();
      ctx.lineWidth = Math.max(1.5, r * 0.12);
      ctx.strokeStyle = "rgba(255,255,255,0.9)";
      ctx.stroke();
      ctx.fillStyle = onColor(s.color);
      ctx.font = `700 ${Math.round(s.size * 0.52)}px "Geist Variable", "Segoe UI", sans-serif`;
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(String(s.n), s.at.x, s.at.y + s.size * 0.03);
      break;
    }
  }
  ctx.restore();
}

/** Draws the image and every shape into ctx, whose transform maps image pixels. */
export function drawDoc(ctx: CanvasRenderingContext2D, img: CanvasImageSource, w: number, h: number, doc: Doc, skip?: number, liveId?: number) {
  ctx.drawImage(img, 0, 0, w, h);
  // Redactions first, so arrows and labels can sit on top of a blurred area; then the spotlight's
  // dimming, so annotations stay bright over it.
  let spotlights: Box[] | null = null;
  for (const s of doc.shapes) {
    if (s.kind === "redact" && s.id !== skip) drawShape(ctx, s, img, w, h, s.id === liveId);
    else if (s.kind === "spotlight") (spotlights ??= []).push(s.box);
  }
  if (spotlights) dimOutside(ctx, spotlights, w, h);
  for (const s of doc.shapes) if (s.kind !== "redact" && s.kind !== "spotlight" && s.id !== skip) drawShape(ctx, s, img, w, h, s.id === liveId);
}

/** Dims the image everywhere outside the boxes. The edges of every box cut the image into a grid;
 *  each cell is either inside a box or dimmed whole, so overlapping spotlights never dim twice. */
function dimOutside(ctx: CanvasRenderingContext2D, boxes: Box[], w: number, h: number) {
  if (!boxes.length) return;
  const cl = (v: number, m: number) => Math.max(0, Math.min(m, v));
  const xs = [...new Set([0, w, ...boxes.flatMap((b) => [cl(b.x, w), cl(b.x + b.w, w)])])].sort((a, b) => a - b);
  const ys = [...new Set([0, h, ...boxes.flatMap((b) => [cl(b.y, h), cl(b.y + b.h, h)])])].sort((a, b) => a - b);
  ctx.save();
  ctx.fillStyle = "rgba(6,6,8,0.62)";
  ctx.beginPath();
  for (let i = 0; i < xs.length - 1; i++) {
    for (let j = 0; j < ys.length - 1; j++) {
      const cx = (xs[i] + xs[i + 1]) / 2;
      const cy = (ys[j] + ys[j + 1]) / 2;
      if (boxes.some((b) => cx > b.x && cx < b.x + b.w && cy > b.y && cy < b.y + b.h)) continue;
      ctx.rect(xs[i], ys[j], xs[i + 1] - xs[i], ys[j + 1] - ys[j]);
    }
  }
  ctx.fill();
  ctx.restore();
}

function fillFrame(ctx: CanvasRenderingContext2D, id: FillId, b: Box) {
  const f = FILLS.find((x) => x.id === id) ?? FILLS[0];
  const g = ctx.createLinearGradient(b.x, b.y, b.x + b.w, b.y + b.h);
  g.addColorStop(0, f.stops[0]);
  g.addColorStop(1, f.stops[1]);
  ctx.fillStyle = g;
  ctx.fillRect(b.x, b.y, b.w, b.h);
}

/** The image as it will be exported: with its frame when it has one, the image itself clipped to
 *  the crop (with rounded corners) over the frame's fill and shadow. */
export function drawFramed(ctx: CanvasRenderingContext2D, img: CanvasImageSource, w: number, h: number, doc: Doc, skip?: number, liveId?: number) {
  const f = doc.frame;
  if (!f) {
    drawDoc(ctx, img, w, h, doc, skip, liveId);
    return;
  }
  const { c, outer, pad, r } = frameGeom(doc, w, h);
  fillFrame(ctx, f.fill, outer);
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(c.x, c.y, c.w, c.h, r);
  if (f.shadow) {
    ctx.shadowColor = f.fill === "pearl" ? "rgba(20,20,40,0.28)" : "rgba(0,0,0,0.42)";
    ctx.shadowBlur = Math.max(12, pad * 0.55);
    ctx.shadowOffsetY = Math.max(4, pad * 0.16);
    ctx.fillStyle = "#000";
    ctx.fill();
    ctx.shadowColor = "transparent";
  }
  ctx.clip();
  drawDoc(ctx, img, w, h, doc, skip, liveId);
  ctx.restore();
}

/** The finished image: the crop of the image with every annotation, framed if it has a frame,
 *  as PNG bytes. */
export async function exportPng(img: CanvasImageSource, w: number, h: number, doc: Doc): Promise<Uint8Array> {
  const { outer } = frameGeom(doc, w, h);
  const cw = Math.max(1, Math.round(outer.w));
  const ch = Math.max(1, Math.round(outer.h));
  const canvas = new OffscreenCanvas(cw, ch);
  try {
    const ctx = canvas.getContext("2d")! as unknown as CanvasRenderingContext2D;
    ctx.translate(-Math.round(outer.x), -Math.round(outer.y));
    drawFramed(ctx, img, w, h, doc);
    const blob = await canvas.convertToBlob({ type: "image/png" });
    return new Uint8Array(await blob.arrayBuffer());
  } finally {
    // Release the full-resolution offscreen buffer immediately instead of waiting on GC.
    canvas.width = 0;
    canvas.height = 0;
  }
}

// ---------------------------------------------------------------------------------------------
// Private details, found in the words Windows read from the image: each match becomes a redact
// box over its words.

type Word = { text: string; x: number; y: number; w: number; h: number };
type Line = { text: string; words: Word[] };

const luhn = (digits: string) => {
  let sum = 0;
  for (let i = 0; i < digits.length; i++) {
    let d = Number(digits[digits.length - 1 - i]);
    if (i % 2) d = d * 2 > 9 ? d * 2 - 9 : d * 2;
    sum += d;
  }
  return sum % 10 === 0;
};
const PRIVATE: { re: RegExp; ok?: (m: string) => boolean }[] = [
  // email
  { re: /[A-Za-z0-9._%+-]+\s?@\s?[A-Za-z0-9.-]+\.[A-Za-z]{2,}/g },
  // card numbers: 13 to 19 digits in groups, passing the Luhn check
  { re: /\b(?:\d[ -]?){12,18}\d\b/g, ok: (m) => luhn(m.replace(/\D/g, "")) },
  // phone numbers: a + or a run of 9 or more digits with the usual separators
  { re: /(?:\+\d{1,3}[\s.-]?)?(?:\(\d{2,4}\)[\s.-]?)?\d{2,4}[\s.-]\d{3,4}[\s.-]\d{3,4}\b/g, ok: (m) => m.replace(/\D/g, "").length >= 9 },
  // IPv4
  { re: /\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b/g },
  // IPv6 (at least three groups)
  { re: /\b(?:[0-9a-fA-F]{1,4}:){3,7}[0-9a-fA-F]{1,4}\b/g },
  // API keys and tokens: well-known prefixes, then long mixed strings. After a key prefix a "+"
  // is recognition misreading an "f", so it stays part of the key.
  { re: /\b(?:sk|pk|rk)[-_](?:live|test|proj|ant)?[-_]?[A-Za-z0-9_+-]{16,}\b|\bgh[pousr]_[A-Za-z0-9]{20,}\b|\bxox[abposr]-[A-Za-z0-9-]{10,}\b|\bAKIA[0-9A-Z]{16}\b|\bAIza[0-9A-Za-z_-]{30,}\b|\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{8,}\b/g },
  { re: /\b(?=[A-Za-z0-9_-]*\d)(?=[A-Za-z0-9_-]*[A-Za-z])[A-Za-z0-9_-]{32,}\b/g },
];

/** Boxes (image pixels, padded a little) over every private detail in the lines. A second
 *  reading of the same image adds what the first missed; where both found a detail, its box
 *  grows to cover both. */
export function privateBoxes(lines: Line[], second: Line[] = []): Box[] {
  const out: Box[] = [];
  for (const b of [...boxesIn(lines), ...boxesIn(second)]) {
    const i = out.findIndex((o) => {
      const ix = Math.min(o.x + o.w, b.x + b.w) - Math.max(o.x, b.x);
      const iy = Math.min(o.y + o.h, b.y + b.h) - Math.max(o.y, b.y);
      return ix > 0 && iy > 0 && ix * iy > 0.4 * Math.min(o.w * o.h, b.w * b.h);
    });
    if (i < 0) {
      out.push(b);
      continue;
    }
    const o = out[i];
    const x = Math.min(o.x, b.x);
    const y = Math.min(o.y, b.y);
    out[i] = { x, y, w: Math.max(o.x + o.w, b.x + b.w) - x, h: Math.max(o.y + o.h, b.y + b.h) - y };
  }
  return out;
}

/** Characters recognition reads in place of the real ones: long dashes for hyphens, and the
 *  dotted zero of monospace fonts as "@" inside a number. One for one, so positions still match. */
const plain = (s: string) => s.replace(/[‐-―−]/g, "-").replace(/(?<=\d\.\d{0,2})@|(?<=\d)@(?=\.\d)/g, "0");

function boxesIn(lines: Line[]): Box[] {
  const out: Box[] = [];
  for (const line of lines) {
    // The line rebuilt from its words, with where each word starts, so a match maps back to the
    // words it covers. Text recognition splits tokens at punctuation ("sk-test_" "51Hx…"), so
    // words glued by . _ - @ or set tight together are joined without a space.
    let text = "";
    const at: number[] = [];
    line.words.forEach((w, i) => {
      const prev = line.words[i - 1];
      if (prev) {
        const tight = w.x - (prev.x + prev.w) < Math.min(w.h, prev.h) * 0.2;
        if (!(/[._@-]$/.test(prev.text) || /^[._@-]/.test(w.text) || tight)) text += " ";
      }
      at.push(text.length);
      text += w.text;
    });
    text = plain(text);
    const taken: [number, number][] = [];
    for (const p of PRIVATE) {
      for (const m of text.matchAll(p.re)) {
        const a = m.index ?? 0;
        const b = a + m[0].length;
        if (p.ok && !p.ok(m[0])) continue;
        if (taken.some(([x, y]) => a < y && b > x)) continue;
        taken.push([a, b]);
        const idx = line.words.map((_, i) => i).filter((i) => at[i] < b && at[i] + line.words[i].text.length > a);
        if (!idx.length) continue;
        // An email's name part can lose its dot to recognition ("jordan" "avery@example.com"):
        // the word just before it goes too, unless it is a label ("Email:").
        let first = idx[0];
        if (m[0].includes("@") && first > 0) {
          const p = line.words[first - 1];
          const w = line.words[first];
          if (/^[A-Za-z0-9._%+-]+$/.test(p.text) && w.x - (p.x + p.w) < w.h * 0.9) first--;
        }
        const ws = line.words.slice(first, idx[idx.length - 1] + 1);
        const x0 = Math.min(...ws.map((w) => w.x));
        const y0 = Math.min(...ws.map((w) => w.y));
        const x1 = Math.max(...ws.map((w) => w.x + w.w));
        const y1 = Math.max(...ws.map((w) => w.y + w.h));
        const pad = Math.max(2, (y1 - y0) * 0.18);
        out.push({ x: x0 - pad, y: y0 - pad, w: x1 - x0 + pad * 2, h: y1 - y0 + pad * 2 });
      }
    }
  }
  return out;
}

/** The text of the lines, leaving out words outside `crop` or under a redaction. */
export function visibleText(lines: Line[], crop: Box | null, hidden: Box[]): string {
  const inside = (w: Word, b: Box) => {
    const cx = w.x + w.w / 2;
    const cy = w.y + w.h / 2;
    return cx >= b.x && cx <= b.x + b.w && cy >= b.y && cy <= b.y + b.h;
  };
  return lines
    .map((l) =>
      l.words
        .filter((w) => (!crop || inside(w, crop)) && !hidden.some((b) => inside(w, b)))
        .map((w) => w.text)
        .join(" "),
    )
    .filter(Boolean)
    .join("\n");
}
