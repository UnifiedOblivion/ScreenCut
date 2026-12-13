<script lang="ts">
  import { onMount, tick } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { api, on, type OcrLine } from "../lib/api";
  import { icons, type IconName } from "../lib/icons";
  import { applyMotion, isCalm } from "../lib/motion";
  import { matches, norm, tipKeys } from "../lib/keymap";
  import Mark from "../components/Mark.svelte";
  import Icon from "../components/Icon.svelte";
  import Segmented from "../components/Segmented.svelte";
  import {
    type Doc,
    type Shape,
    type Tool,
    type Pt,
    type Box,
    type Frame,
    type FillId,
    emptyDoc,
    INKS,
    HIGHLIGHT_INKS,
    DRAW_TOOLS,
    FILLS,
    defaultFrame,
    frameGeom,
    fillCss,
    drawFramed,
    privateBoxes,
    visibleText,
    widths,
    normBox,
    boundsOf,
    hitTest,
    moveShape,
    renumber,
    nextStepNumber,
    drawShape,
    exportPng,
    measureText,
    textFont,
    onColor,
    clearEditorCaches,
  } from "./doc";

  const win = getCurrentWindow();

  // ---- the capture ----
  let id = $state<number | null>(null);
  let name = $state("");
  let img: ImageBitmap | null = null;
  let W = $state(0);
  let H = $state(0);

  // ---- the document and its history ----
  let doc = $state<Doc>(emptyDoc());
  let past: string[] = [];
  let future: string[] = [];
  let canUndo = $state(false);
  let canRedo = $state(false);
  let dirty = $state(false);
  let nextId = 1;

  // ---- tools and style ----
  type RedactMode = "pixelate" | "blur" | "solid";
  /** The tool, inks, size and toggles last used. The editor's window is destroyed when it closes,
   *  so they are kept in the web view's own storage and the next capture opens as the last one
   *  was left. Anything missing or unknown falls back to the default. */
  const STYLE_KEY = "screencut.editor.style";
  function loadStyle() {
    const d = { tool: "arrow" as Tool, color: INKS[0].value, hl: INKS[1].value, wi: 1, fill: false, label: true, redact: "pixelate" as RedactMode };
    try {
      const s = JSON.parse(localStorage.getItem(STYLE_KEY) ?? "null");
      if (s && typeof s === "object") {
        if (DRAW_TOOLS.includes(s.tool)) d.tool = s.tool;
        if (INKS.some((k) => k.value === s.color)) d.color = s.color;
        if (HIGHLIGHT_INKS.some((k) => k.value === s.hl)) d.hl = s.hl;
        if (s.wi === 0 || s.wi === 1 || s.wi === 2) d.wi = s.wi;
        if (typeof s.fill === "boolean") d.fill = s.fill;
        if (typeof s.label === "boolean") d.label = s.label;
        if (s.redact === "pixelate" || s.redact === "blur" || s.redact === "solid") d.redact = s.redact;
      }
    } catch {}
    return d;
  }
  const kept = loadStyle();
  let tool = $state<Tool>(kept.tool);
  /** The drawing tool used last: what a capture opens on (Select, Crop and Background are visits). */
  let homeTool = $state<Tool>(kept.tool);
  let color = $state(kept.color);
  /** The highlighter keeps an ink of its own, so going between it and the pen never needs a swap. */
  let hlColor = $state(kept.hl);
  let wi = $state(kept.wi);
  let fill = $state(kept.fill);
  let textBg = $state(kept.label);
  let redactMode = $state<RedactMode>(kept.redact);
  $effect(() => {
    const s = JSON.stringify({ tool: homeTool, color, hl: hlColor, wi, fill, label: textBg, redact: redactMode });
    try {
      localStorage.setItem(STYLE_KEY, s);
    } catch {}
  });
  let selected = $state<number | null>(null);
  let cropDraft = $state<Box | null>(null);
  let editing = $state<{ id: number } | null>(null);
  let editBefore: string | null = null;
  let editIsNew = false;
  let textResize: { idx: number; orig: Extract<Shape, { kind: "text" }>; origBox: Box } | null = null;
  let textEl = $state<HTMLTextAreaElement>();
  let compare = $state<null | "split" | "original" | "edited">(null);
  let splitRatio = $state(0.5);

  // ---- view ----
  let stage = $state<HTMLDivElement>();
  let canvas = $state<HTMLCanvasElement>();
  let sw = $state(800);
  let sh = $state(600);
  let zoom = $state(1);
  let fitMode = $state(true);
  let pan = $state({ x: 0, y: 0 });
  let spaceHeld = false;
  let busy = $state<"" | "copy" | "save" | "done" | "pin" | "text" | "redact">("");
  let toast = $state<{ text: string; kind: "ok" | "err" | "info"; t: number } | null>(null);
  /** The editor's keys, from Settings → Shortcuts ("editor.undo" -> "Ctrl+Z"). */
  let keys = $state<Record<string, string>>({});
  const key = (id: string) => keys[`editor.${id}`] ?? "";
  /** The words Windows read from the capture, kept while it stays open. */
  let ocr: { id: number; lines: OcrLine[] } | null = null;
  let ocr2: { id: number; lines: OcrLine[] } | null = null;

  const toolList: { id: Tool; icon: IconName; label: string; desc?: string }[] = [
    { id: "select", icon: "select", label: "Select and move", desc: "Pick, move, resize or restyle any annotation." },
    { id: "arrow", icon: "arrow", label: "Arrow", desc: "Point to an element. Hold Shift to snap to 45°." },
    { id: "line", icon: "line", label: "Line", desc: "Straight line. Hold Shift to snap to 45°." },
    { id: "rect", icon: "rect", label: "Rectangle", desc: "Box outline or filled card. Hold Shift for a square." },
    { id: "ellipse", icon: "ellipse", label: "Ellipse", desc: "Circle or oval callout. Hold Shift for a circle." },
    { id: "text", icon: "text", label: "Text", desc: "Click to type a label, or drag a box for a resizable note." },
    { id: "step", icon: "step", label: "Numbered step", desc: "Color-coded counters: each ink colour counts from 1." },
    { id: "highlight", icon: "highlight", label: "Highlighter", desc: "Translucent marker with its own ink palette." },
    { id: "pen", icon: "pen", label: "Pen", desc: "Freehand ink. Switch colours freely between strokes." },
    { id: "spotlight", icon: "spotlight", label: "Spotlight", desc: "Dims everything outside the areas you draw." },
    { id: "redact", icon: "redact", label: "Redact", desc: "Pixelate, blur or block out private details." },
    { id: "crop", icon: "crop", label: "Crop", desc: "Trim the capture. Non-destructive — reopen anytime." },
    { id: "background", icon: "background", label: "Background", desc: "Backdrop, padding, rounded corners and shadow, for posting." },
  ];
  const toolSections: { id: string; title: string; tools: Tool[] }[] = [
    { id: "shapes", title: "Shapes", tools: ["arrow", "line", "rect", "ellipse"] },
    { id: "markup", title: "Markup", tools: ["pen", "highlight", "text", "step"] },
    { id: "focus", title: "Focus", tools: ["spotlight", "redact"] },
    { id: "canvas", title: "Canvas", tools: ["crop", "background"] },
  ];
  const toolById = (id: Tool | Shape["kind"]) => toolList.find((x) => x.id === id)!;
  const selectTool = toolById("select");

  const presets = $derived(widths(W || 1, H || 1));
  const hasEdits = $derived(doc.shapes.length > 0 || doc.crop !== null || !!doc.frame);
  const view = $derived<Box>(tool === "crop" || compare !== null || !doc.crop ? { x: 0, y: 0, w: W, h: H } : doc.crop);
  /** The frame shows around the view except while cropping. It grows the view evenly, so the
   *  view's centre (and with it every image-to-screen mapping) stays where it was. */
  const pad = $derived(tool !== "crop" && doc.frame ? frameGeom(doc, W || 1, H || 1).pad : 0);
  const outer = $derived<Box>(
    compare !== null && doc.frame && doc.crop
      ? (() => {
          const g = frameGeom(doc, W || 1, H || 1).outer;
          const x0 = Math.min(0, g.x);
          const y0 = Math.min(0, g.y);
          const x1 = Math.max(W, g.x + g.w);
          const y1 = Math.max(H, g.y + g.h);
          return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
        })()
      : { x: view.x - pad, y: view.y - pad, w: view.w + 2 * pad, h: view.h + 2 * pad },
  );
  const outSize = $derived.by(() => {
    const g = frameGeom(doc, W || 1, H || 1);
    return { w: Math.round(g.outer.w), h: Math.round(g.outer.h) };
  });
  const sel = $derived(doc.shapes.find((s) => s.id === selected) ?? null);
  const styleTarget = $derived<Shape["kind"] | Tool>(sel ? sel.kind : tool);
  /** The inks on offer, and the one the next mark takes. */
  const inkList = $derived(styleTarget === "highlight" ? HIGHLIGHT_INKS : INKS);
  const toolInk = $derived(styleTarget === "highlight" ? hlColor : color);
  const nextStep = $derived(nextStepNumber(doc, color));

  // ---- loading ----
  let settingsBooted = false;
  async function load(capId: number) {
    if (id !== null && dirty) await apply();
    const info = await api.captureInfo(capId);
    const bytes = await api.capturePng(capId, "original");
    // Keys may have changed in Settings since the editor last opened.
    if (settingsBooted) api.getSettings().then((s) => (keys = s.keys));
    ocr = null;
    ocr2 = null;
    clearEditorCaches();
    invalidateScene();
    const bmp = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    img?.close();
    img = bmp;
    W = bmp.width;
    H = bmp.height;
    id = capId;
    name = info.name;
    let d = emptyDoc();
    if (info.doc) {
      try {
        d = JSON.parse(info.doc);
      } catch {}
    }
    doc = d;
    nextId = Math.max(0, ...d.shapes.map((s) => s.id)) + 1;
    past = [];
    future = [];
    canUndo = canRedo = false;
    dirty = false;
    selected = null;
    fresh = null;
    editing = null;
    editBefore = null;
    editIsNew = false;
    textResize = null;
    cropDraft = null;
    compare = null;
    splitRatio = 0.5;
    tool = homeTool;
    fitMode = true;
    pan = { x: 0, y: 0 };
    await tick();
    measure();
    draw();
    requestAnimationFrame(() => api.editorReady(capId));
  }

  onMount(() => {
    applyMotion("system");
    api.getSettings().then((s) => {
      settingsBooted = true;
      applyMotion(s.motion);
      keys = s.keys;
    });
    const h = Number(location.hash.slice(1));
    if (h) load(h);
    const un = on<number>("screencut://load", (capId) => load(capId));
    const onResize = () => {
      measure();
      draw();
    };
    const ro = new ResizeObserver(onResize);
    if (stage) ro.observe(stage);
    window.addEventListener("resize", onResize);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", onResize);
      ro.disconnect();
      un.then((f) => f());
      img?.close();
      img = null;
      clearEditorCaches();
      releaseSceneCaches();
      if (canvas) {
        canvas.width = 0;
        canvas.height = 0;
      }
    };
  });

  let canvasCtx: CanvasRenderingContext2D | null = null;
  let canvasLeft = 0;
  let canvasTop = 0;
  let stageBg = "#060607";
  let lastCursor = "";

  function measure() {
    if (!stage) return;
    sw = stage.clientWidth;
    sh = stage.clientHeight;
    const r = (canvas ?? stage).getBoundingClientRect();
    canvasLeft = r.left;
    canvasTop = r.top;
    stageBg = getComputedStyle(stage).backgroundColor || "#060607";
    if (fitMode) zoom = fitZoom();
  }
  function fitZoom() {
    if (!outer.w || !outer.h) return 1;
    const m = 32;
    const z = Math.min((sw - m * 2) / outer.w, (sh - m * 2) / outer.h);
    const cap = Math.max(outer.w, outer.h) < 480 ? 2 : 1;
    return Math.max(0.05, Math.min(z, cap));
  }

  // image px -> stage px
  const origin = $derived({ x: sw / 2 - (view.x + view.w / 2) * zoom + pan.x, y: sh / 2 - (view.y + view.h / 2) * zoom + pan.y });
  function toImg(e: PointerEvent | MouseEvent): Pt {
    return { x: (e.clientX - canvasLeft - origin.x) / zoom, y: (e.clientY - canvasTop - origin.y) / zoom };
  }
  function toScreen(p: Pt): Pt {
    return { x: origin.x + p.x * zoom, y: origin.y + p.y * zoom };
  }

  // ---- drawing the view ----
  // 9-slice pre-baked Gaussian drop shadow (matches shadowBlur: 40, shadowOffsetY: 14 exactly for
  // any card >= 136x136 px, avoiding a ~10 ms full-stage blur on every pan/zoom frame).
  const SHADOW_PAD = 68;
  const SHADOW_OY = 14;
  const SHADOW_CORE = 160;
  const SHADOW_INSET = 68;
  let shadowPatch: { dpr: number; c: HTMLCanvasElement } | null = null;

  function getShadowPatch(dpr: number): HTMLCanvasElement {
    if (shadowPatch && shadowPatch.dpr === dpr) return shadowPatch.c;
    if (shadowPatch) {
      shadowPatch.c.width = 0;
      shadowPatch.c.height = 0;
    }
    const pw = SHADOW_CORE + SHADOW_PAD * 2;
    const ph = SHADOW_CORE + SHADOW_PAD * 2 + SHADOW_OY;
    const c = document.createElement("canvas");
    c.width = Math.round(pw * dpr);
    c.height = Math.round(ph * dpr);
    const sctx = c.getContext("2d")!;
    sctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    sctx.shadowColor = "rgba(0,0,0,0.7)";
    sctx.shadowBlur = 40;
    sctx.shadowOffsetY = SHADOW_OY;
    sctx.fillStyle = "#0a0a0b";
    sctx.fillRect(SHADOW_PAD, SHADOW_PAD, SHADOW_CORE, SHADOW_CORE);
    shadowPatch = { dpr, c };
    return c;
  }

  function drawStageShadow(ctx: CanvasRenderingContext2D, dpr: number, sx: number, sy: number, rw: number, rh: number) {
    if (rw < SHADOW_INSET * 2 || rh < SHADOW_INSET * 2) {
      ctx.save();
      ctx.shadowColor = "rgba(0,0,0,0.7)";
      ctx.shadowBlur = 40;
      ctx.shadowOffsetY = SHADOW_OY;
      ctx.fillStyle = "#0a0a0b";
      ctx.fillRect(sx, sy, rw, rh);
      ctx.restore();
      return;
    }
    const patch = getShadowPatch(dpr);
    const P = SHADOW_PAD;
    const I = SHADOW_INSET;
    const C = SHADOW_CORE;
    const OY = SHADOW_OY;
    const pw = C + P * 2;
    const ph = C + P * 2 + OY;
    const lSrc = P + I;
    const rSrc = P + C - I;
    const midSrc = rSrc - lSrc;
    const tSrc = P + I;
    const bSrc = P + C - I;
    const rightSrcW = pw - rSrc;
    const botSrcH = ph - bSrc;
    const midDstW = rw - I * 2;
    const midDstH = rh - I * 2;
    const dx0 = sx - P;
    const dy0 = sy - P;
    const dx1 = sx + I;
    const dy1 = sy + I;
    const dx2 = sx + rw - I;
    const dy2 = sy + rh - I;
    const s = (v: number) => v * dpr;

    ctx.drawImage(patch, 0, 0, s(lSrc), s(tSrc), dx0, dy0, lSrc, tSrc);
    ctx.drawImage(patch, s(lSrc), 0, s(midSrc), s(tSrc), dx1, dy0, midDstW, tSrc);
    ctx.drawImage(patch, s(rSrc), 0, s(rightSrcW), s(tSrc), dx2, dy0, rightSrcW, tSrc);

    ctx.drawImage(patch, 0, s(tSrc), s(lSrc), s(midSrc), dx0, dy1, lSrc, midDstH);
    ctx.drawImage(patch, s(rSrc), s(tSrc), s(rightSrcW), s(midSrc), dx2, dy1, rightSrcW, midDstH);

    ctx.drawImage(patch, 0, s(bSrc), s(lSrc), s(botSrcH), dx0, dy2, lSrc, botSrcH);
    ctx.drawImage(patch, s(lSrc), s(bSrc), s(midSrc), s(botSrcH), dx1, dy2, midDstW, botSrcH);
    ctx.drawImage(patch, s(rSrc), s(bSrc), s(rightSrcW), s(botSrcH), dx2, dy2, rightSrcW, botSrcH);

    ctx.fillStyle = "#0a0a0b";
    ctx.fillRect(dx1, dy1, midDstW, midDstH);
  }

  // Static scene cache: holds stage fill + shadow + framed image + all non-dragged shapes.
  // Selecting shapes, dragging crop handles, or drawing/moving/resizing the topmost annotation
  // blits this cached backdrop in ~0.1 ms instead of re-rasterising the full screenshot.
  type SceneKey = {
    img: ImageBitmap;
    cw: number;
    ch: number;
    dpr: number;
    zoom: number;
    px: number;
    py: number;
    cropping: boolean;
    comparing: boolean;
    skipId: number | undefined;
    bg: string;
    crop: Box | null;
    frame: Frame | null | undefined;
    shapes: Shape[];
  };
  let sceneCanvas: HTMLCanvasElement | null = null;
  let sceneCtx: CanvasRenderingContext2D | null = null;
  let sceneKey: SceneKey | null = null;

  function invalidateScene() {
    sceneKey = null;
  }
  function releaseSceneCaches() {
    sceneKey = null;
    if (sceneCanvas) {
      sceneCanvas.width = 0;
      sceneCanvas.height = 0;
      sceneCanvas = null;
      sceneCtx = null;
    }
    if (shadowPatch) {
      shadowPatch.c.width = 0;
      shadowPatch.c.height = 0;
      shadowPatch = null;
    }
  }

  function shapesMatch(cached: Shape[], current: Shape[], skipId: number | undefined): boolean {
    let ci = 0;
    for (let i = 0; i < current.length; i++) {
      const s = current[i];
      if (s.id === skipId) continue;
      if (ci >= cached.length || cached[ci] !== s) return false;
      ci++;
    }
    return ci === cached.length;
  }

  function overlayDragShape(): Shape | null {
    if (!drag || editing) return null;
    if (drag.kind === "draw") {
      if (drag.shape.kind === "redact" || drag.shape.kind === "spotlight") return null;
      return drag.shape;
    }
    if (drag.kind === "move" || drag.kind === "handle") {
      const top = doc.shapes[doc.shapes.length - 1];
      if (!top || top.id !== drag.orig.id) return null;
      if (top.kind === "redact" || top.kind === "spotlight") return null;
      return top;
    }
    return null;
  }

  function liveRedactId(): number | undefined {
    if (!drag) return undefined;
    if (drag.kind === "draw" && drag.shape.kind === "redact") return drag.shape.id;
    if ((drag.kind === "move" || drag.kind === "handle") && drag.orig.kind === "redact") return drag.orig.id;
    return undefined;
  }

  let raf = 0;
  function draw() {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(paint);
  }
  $effect(() => {
    if (compare && !hasEdits) compare = null;
  });
  $effect(() => {
    // Redraw whenever anything visible changes.
    void [doc, selected, cropDraft, zoom, pan, sw, sh, tool, editing, compare, splitRatio];
    draw();
  });
  $effect(() => {
    void outer;
    if (fitMode) zoom = fitZoom();
  });

  function paintCompareBadge(ctx: CanvasRenderingContext2D, text: string, x: number, y: number, alignRight = false) {
    ctx.save();
    ctx.font = '600 11px "Geist Variable", "Segoe UI Variable Text", "Segoe UI", sans-serif';
    const tw = ctx.measureText(text).width;
    const bw = Math.round(tw + 14);
    const bh = 22;
    const bx = alignRight ? Math.round(x - bw) : Math.round(x);
    const by = Math.round(y);
    ctx.fillStyle = "rgba(22, 22, 26, 0.92)";
    ctx.strokeStyle = "rgba(255, 255, 255, 0.16)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.roundRect(bx + 0.5, by + 0.5, bw, bh, 5);
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = "#f4f4f6";
    ctx.textBaseline = "middle";
    ctx.textAlign = "center";
    ctx.fillText(text, bx + bw / 2, by + bh / 2 + 0.5);
    ctx.restore();
  }

  function paint() {
    if (!canvas || !img) return;
    const dpr = devicePixelRatio || 1;
    const cw = Math.round(sw * dpr);
    const ch = Math.round(sh * dpr);
    if (!cw || !ch) return;
    if (canvas.width !== cw || canvas.height !== ch) {
      canvas.width = cw;
      canvas.height = ch;
    }
    const ctx = (canvasCtx ??= canvas.getContext("2d", { alpha: false })!);
    const o = origin;
    const v = outer;
    const sx = o.x + v.x * zoom;
    const sy = o.y + v.y * zoom;
    const rw = v.w * zoom;
    const rh = v.h * zoom;
    const cropping = tool === "crop";
    const comparing = compare !== null;
    const edOuter = comparing ? frameGeom(doc, W, H).outer : v;
    const edSx = comparing ? o.x + edOuter.x * zoom : sx;
    const edSy = comparing ? o.y + edOuter.y * zoom : sy;
    const edRw = comparing ? edOuter.w * zoom : rw;
    const edRh = comparing ? edOuter.h * zoom : rh;
    const overlayShape = comparing ? null : overlayDragShape();
    const skipId = comparing ? undefined : overlayShape ? overlayShape.id : editing?.id;
    const liveId = comparing ? undefined : liveRedactId();
    const useCache = liveId === undefined && compare !== "original";

    if (compare === "original") {
      const origSx = o.x;
      const origSy = o.y;
      const origRw = W * zoom;
      const origRh = H * zoom;
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.fillStyle = stageBg;
      ctx.fillRect(0, 0, cw, ch);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      drawStageShadow(ctx, dpr, origSx, origSy, origRw, origRh);
      ctx.save();
      ctx.beginPath();
      ctx.rect(origSx, origSy, origRw, origRh);
      ctx.clip();
      ctx.setTransform(dpr * zoom, 0, 0, dpr * zoom, dpr * o.x, dpr * o.y);
      ctx.imageSmoothingEnabled = zoom < 1.5;
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(img, 0, 0, W, H);
      ctx.restore();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.strokeStyle = "rgba(255,255,255,0.08)";
      ctx.lineWidth = 1;
      ctx.strokeRect(Math.round(origSx) - 0.5, Math.round(origSy) - 0.5, Math.round(origRw) + 1, Math.round(origRh) + 1);
      paintCompareBadge(ctx, "Original", origSx + 10, origSy + 10);
      return;
    }

    if (useCache) {
      const hit =
        sceneCanvas !== null &&
        sceneKey !== null &&
        sceneKey.img === img &&
        sceneKey.cw === cw &&
        sceneKey.ch === ch &&
        sceneKey.dpr === dpr &&
        sceneKey.zoom === zoom &&
        sceneKey.px === pan.x &&
        sceneKey.py === pan.y &&
        sceneKey.cropping === cropping &&
        sceneKey.comparing === comparing &&
        sceneKey.skipId === skipId &&
        sceneKey.bg === stageBg &&
        sceneKey.crop === doc.crop &&
        sceneKey.frame === doc.frame &&
        shapesMatch(sceneKey.shapes, doc.shapes, skipId);

      if (!hit) {
        sceneCanvas ??= document.createElement("canvas");
        if (sceneCanvas.width !== cw || sceneCanvas.height !== ch) {
          sceneCanvas.width = cw;
          sceneCanvas.height = ch;
        }
        const bctx = (sceneCtx ??= sceneCanvas.getContext("2d", { alpha: false })!);
        renderScene(bctx, cw, ch, dpr, o, edSx, edSy, edRw, edRh, cropping, skipId, undefined);
        sceneKey = {
          img,
          cw,
          ch,
          dpr,
          zoom,
          px: pan.x,
          py: pan.y,
          cropping,
          comparing,
          skipId,
          bg: stageBg,
          crop: doc.crop,
          frame: doc.frame,
          shapes: skipId === undefined ? doc.shapes.slice() : doc.shapes.filter((s) => s.id !== skipId),
        };
      }
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.drawImage(sceneCanvas!, 0, 0);
      if (overlayShape) {
        ctx.save();
        if (!cropping && doc.frame) {
          const { c, r } = frameGeom(doc, W, H);
          ctx.setTransform(dpr * zoom, 0, 0, dpr * zoom, dpr * o.x, dpr * o.y);
          ctx.beginPath();
          ctx.roundRect(c.x, c.y, c.w, c.h, r);
          ctx.clip();
        } else {
          ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
          ctx.beginPath();
          ctx.rect(sx, sy, rw, rh);
          ctx.clip();
          ctx.setTransform(dpr * zoom, 0, 0, dpr * zoom, dpr * o.x, dpr * o.y);
        }
        drawShape(ctx, overlayShape, img, W, H);
        ctx.restore();
      }
    } else {
      renderScene(ctx, cw, ch, dpr, o, edSx, edSy, edRw, edRh, cropping, skipId, liveId);
    }

    if (compare === "split") {
      const splitX = sx + rw * splitRatio;
      const origSx = o.x;
      const origSy = o.y;
      const origRw = W * zoom;
      const origRh = H * zoom;
      // Right edge hairline for edited half
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.beginPath();
      ctx.rect(splitX, 0, sw - splitX, sh);
      ctx.clip();
      ctx.strokeStyle = "rgba(255,255,255,0.08)";
      ctx.lineWidth = 1;
      ctx.strokeRect(Math.round(edSx) - 0.5, Math.round(edSy) - 0.5, Math.round(edRw) + 1, Math.round(edRh) + 1);
      ctx.restore();

      // Left half: original untouched image
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.beginPath();
      ctx.rect(0, 0, splitX, sh);
      ctx.clip();
      ctx.fillStyle = stageBg;
      ctx.fillRect(0, 0, splitX, sh);
      drawStageShadow(ctx, dpr, origSx, origSy, origRw, origRh);
      ctx.save();
      ctx.beginPath();
      ctx.rect(origSx, origSy, origRw, origRh);
      ctx.clip();
      ctx.setTransform(dpr * zoom, 0, 0, dpr * zoom, dpr * o.x, dpr * o.y);
      ctx.imageSmoothingEnabled = zoom < 1.5;
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(img, 0, 0, W, H);
      ctx.restore();
      ctx.strokeStyle = "rgba(255,255,255,0.08)";
      ctx.lineWidth = 1;
      ctx.strokeRect(Math.round(origSx) - 0.5, Math.round(origSy) - 0.5, Math.round(origRw) + 1, Math.round(origRh) + 1);
      ctx.restore();

      // Divider hairline + pearl grip handle + badges
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      const dx = Math.round(splitX) + 0.5;
      const y0 = Math.max(8, sy - 6);
      const y1 = Math.min(sh - 8, sy + rh + 6);
      ctx.strokeStyle = "rgba(6,6,7,0.75)";
      ctx.lineWidth = 3;
      ctx.beginPath();
      ctx.moveTo(dx, y0);
      ctx.lineTo(dx, y1);
      ctx.stroke();
      ctx.strokeStyle = "rgba(255,255,255,0.92)";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.moveTo(dx, y0);
      ctx.lineTo(dx, y1);
      ctx.stroke();

      const cy = Math.max(y0 + 24, Math.min(y1 - 24, sy + rh / 2));
      const gw = 22;
      const gh = 34;
      ctx.fillStyle = "#16161a";
      ctx.strokeStyle = "rgba(255,255,255,0.88)";
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.roundRect(dx - gw / 2, cy - gh / 2, gw, gh, 5);
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = "#f4f4f6";
      ctx.lineWidth = 1.4;
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      ctx.beginPath();
      ctx.moveTo(dx - 3, cy - 4);
      ctx.lineTo(dx - 6.5, cy);
      ctx.lineTo(dx - 3, cy + 4);
      ctx.moveTo(dx + 3, cy - 4);
      ctx.lineTo(dx + 6.5, cy);
      ctx.lineTo(dx + 3, cy + 4);
      ctx.stroke();

      if (splitX - sx > 82) paintCompareBadge(ctx, "Original", sx + 10, sy + 10);
      if (sx + rw - splitX > 76) paintCompareBadge(ctx, "Edited", sx + rw - 10, sy + 10, true);
      ctx.restore();
      return;
    }

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.strokeStyle = "rgba(255,255,255,0.08)";
    ctx.lineWidth = 1;
    ctx.strokeRect(Math.round(edSx) - 0.5, Math.round(edSy) - 0.5, Math.round(edRw) + 1, Math.round(edRh) + 1);

    if (compare === "edited") {
      paintCompareBadge(ctx, "Edited", edSx + edRw - 10, edSy + 10, true);
      return;
    }

    if (drag?.kind === "textNew") {
      const b = normBox(drag.start, drag.cur);
      if (b.w * zoom >= 8 || b.h * zoom >= 8) {
        const p0 = toScreen({ x: b.x, y: b.y });
        const r = [Math.round(p0.x) + 0.5, Math.round(p0.y) + 0.5, Math.round(b.w * zoom), Math.round(b.h * zoom)] as const;
        ctx.save();
        if (textBg) {
          ctx.fillStyle = color;
          ctx.globalAlpha = 0.22;
          ctx.beginPath();
          ctx.roundRect(r[0], r[1], r[2], r[3], Math.min(textSize() * 0.3 * zoom, r[2] / 2, r[3] / 2));
          ctx.fill();
          ctx.globalAlpha = 1;
        }
        ctx.lineWidth = 1;
        ctx.strokeStyle = "rgba(9,9,11,0.7)";
        ctx.strokeRect(...r);
        ctx.setLineDash([4, 3]);
        ctx.strokeStyle = "rgba(255,255,255,0.92)";
        ctx.strokeRect(...r);
        ctx.restore();
      }
    } else if (cropping && cropDraft) paintCrop(ctx, cropDraft);
    else if (sel && !editing) paintSelection(ctx, sel);
  }

  function renderScene(
    ctx: CanvasRenderingContext2D,
    cw: number,
    ch: number,
    dpr: number,
    o: Pt,
    sx: number,
    sy: number,
    rw: number,
    rh: number,
    cropping: boolean,
    skipId: number | undefined,
    liveId: number | undefined,
  ) {
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = stageBg;
    ctx.fillRect(0, 0, cw, ch);

    // The capture as a lit object: a soft shadow and a hairline rim under it (around its frame,
    // when it has one).
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    drawStageShadow(ctx, dpr, sx, sy, rw, rh);

    ctx.save();
    ctx.beginPath();
    ctx.rect(sx, sy, rw, rh);
    ctx.clip();
    ctx.setTransform(dpr * zoom, 0, 0, dpr * zoom, dpr * o.x, dpr * o.y);
    ctx.imageSmoothingEnabled = zoom < 1.5;
    ctx.imageSmoothingQuality = "high";
    drawFramed(ctx, img!, W, H, cropping ? { ...doc, frame: null } : doc, skipId, liveId);
    ctx.restore();
  }

  const INK = "#09090b";
  const BOX_CURSORS = ["nwse-resize", "ns-resize", "nesw-resize", "ew-resize", "nwse-resize", "ns-resize", "nesw-resize", "ew-resize"] as const;
  function handlePts(s: Shape): Pt[] {
    if (s.kind === "arrow" || s.kind === "line") return [s.a, s.b];
    if (s.kind === "rect" || s.kind === "ellipse" || s.kind === "highlight" || s.kind === "spotlight" || s.kind === "redact") return boxHandles(s.box);
    if (s.kind === "text") return boxHandles(boundsOf(s));
    return [];
  }
  function boxHandles(b: Box): Pt[] {
    const { x, y, w, h } = b;
    return [
      { x, y },
      { x: x + w / 2, y },
      { x: x + w, y },
      { x: x + w, y: y + h / 2 },
      { x: x + w, y: y + h },
      { x: x + w / 2, y: y + h },
      { x, y: y + h },
      { x, y: y + h / 2 },
    ];
  }
  function paintSelection(ctx: CanvasRenderingContext2D, s: Shape) {
    const b = boundsOf(s, ctx);
    const p0 = toScreen({ x: b.x, y: b.y });
    ctx.save();
    // Selection is pearl (Vellum's Pearl Rule), keyed with ink so it reads on white pages too.
    if (s.kind !== "arrow" && s.kind !== "line") {
      const r = [Math.round(p0.x - 4) + 0.5, Math.round(p0.y - 4) + 0.5, Math.round(b.w * zoom + 8), Math.round(b.h * zoom + 8)] as const;
      ctx.lineWidth = 1;
      ctx.strokeStyle = "rgba(9,9,11,0.7)";
      ctx.strokeRect(...r);
      ctx.setLineDash([4, 3]);
      ctx.strokeStyle = "rgba(255,255,255,0.92)";
      ctx.strokeRect(...r);
      ctx.setLineDash([]);
    }
    for (const p of handlePts(s)) {
      const q = toScreen(p);
      ctx.fillStyle = "#ffffff";
      ctx.strokeStyle = INK;
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.roundRect(Math.round(q.x) - 4.5, Math.round(q.y) - 4.5, 9, 9, 2.5);
      ctx.fill();
      ctx.stroke();
    }
    ctx.restore();
  }
  function paintCrop(ctx: CanvasRenderingContext2D, c: Box) {
    const a = toScreen({ x: c.x, y: c.y });
    const w = c.w * zoom;
    const h = c.h * zoom;
    const full = toScreen({ x: 0, y: 0 });
    ctx.save();
    ctx.fillStyle = "rgba(6,6,7,0.62)";
    ctx.beginPath();
    ctx.rect(full.x, full.y, W * zoom, H * zoom);
    ctx.rect(a.x + w, a.y, -w, h); // a hole, wound the other way
    ctx.fill("evenodd");
    ctx.strokeStyle = "rgba(255,255,255,0.9)";
    ctx.lineWidth = 1;
    ctx.strokeRect(Math.round(a.x) + 0.5, Math.round(a.y) + 0.5, Math.round(w) - 1, Math.round(h) - 1);
    // thirds
    ctx.strokeStyle = "rgba(255,255,255,0.22)";
    for (const t of [1 / 3, 2 / 3]) {
      ctx.beginPath();
      ctx.moveTo(a.x + w * t, a.y);
      ctx.lineTo(a.x + w * t, a.y + h);
      ctx.moveTo(a.x, a.y + h * t);
      ctx.lineTo(a.x + w, a.y + h * t);
      ctx.stroke();
    }
    // The mark's crop brackets on the corners.
    ctx.fillStyle = "#ffffff";
    const k = Math.min(16, w / 3, h / 3);
    const th = 3;
    for (const [cx, cy, dx, dy] of [
      [a.x, a.y, 1, 1],
      [a.x + w, a.y, -1, 1],
      [a.x, a.y + h, 1, -1],
      [a.x + w, a.y + h, -1, -1],
    ]) {
      ctx.fillRect(Math.min(cx - dx * th, cx + dx * k), Math.min(cy - dy * th, cy), Math.abs(k + th), th);
      ctx.fillRect(Math.min(cx - dx * th, cx), Math.min(cy - dy * th, cy + dy * k), th, Math.abs(k + th));
    }
    ctx.restore();
  }

  // ---- history ----
  function commit(next: Doc) {
    past.push(JSON.stringify($state.snapshot(doc)));
    if (past.length > 200) past.shift();
    future = [];
    doc = next;
    dirty = true;
    canUndo = true;
    canRedo = false;
  }
  function undo() {
    const p = past.pop();
    if (!p) return;
    future.push(JSON.stringify($state.snapshot(doc)));
    doc = JSON.parse(p);
    selected = null;
    fresh = null;
    dirty = true;
    canUndo = past.length > 0;
    canRedo = true;
  }
  function redo() {
    const f = future.pop();
    if (!f) return;
    past.push(JSON.stringify($state.snapshot(doc)));
    doc = JSON.parse(f);
    selected = null;
    fresh = null;
    dirty = true;
    canUndo = true;
    canRedo = future.length > 0;
  }
  function replaceShape(s: Shape, record = true) {
    const next = { ...doc, shapes: doc.shapes.map((x) => (x.id === s.id ? s : x)) };
    if (record) commit(next);
    else doc = next;
  }

  // ---- pointer ----
  type Drag =
    | { kind: "draw"; start: Pt; shape: Shape; before: string; tap: number | null }
    | { kind: "move"; start: Pt; orig: Shape; before: string; moved: boolean }
    | { kind: "handle"; idx: number; orig: Shape; origBox?: Box; before: string }
    | { kind: "textNew"; start: Pt; cur: Pt }
    | { kind: "split" }
    | { kind: "pan"; sx: number; sy: number; px: number; py: number }
    | { kind: "crop"; mode: "new" | "move" | number; start: Pt; orig: Box };
  let drag: Drag | null = null;

  function tol() {
    return 6 / zoom;
  }
  function handleAt(p: Pt, pts: Pt[]) {
    const r = 7 / zoom;
    return pts.findIndex((h) => Math.abs(h.x - p.x) <= r && Math.abs(h.y - p.y) <= r);
  }
  function strokeHittable(s: Shape) {
    return !(s.kind === "highlight" || s.kind === "spotlight" || s.kind === "redact" || ((s.kind === "rect" || s.kind === "ellipse") && s.fill));
  }
  /** True when a press on this mark picks it up rather than drawing. Select and Background pick
   *  anything; pen draws over everything (picking only what is already selected); step and text
   *  can be placed right over boxes or arrows without grabbing them, while still grabbing existing
   *  steps or text; other drawing tools pick a mark by its stroke. */
  function grabs(hit: Shape) {
    if (tool === "select" || tool === "background") return true;
    if (tool === "pen") return strokeHittable(hit) && hit.id === selected;
    if (tool === "step") return hit.kind === "step" || hit.id === selected;
    if (tool === "text") return hit.kind === "text" || hit.id === selected;
    return strokeHittable(hit);
  }
  /** Pen points to a hundredth of an image pixel: far finer than a stroke shows, and it halves
   *  what every undo step keeps of a long stroke. */
  const fine = (p: Pt): Pt => ({ x: Math.round(p.x * 100) / 100, y: Math.round(p.y * 100) / 100 });
  /** How far a pen stroke got from where it began, in image pixels. */
  function reach(pts: Pt[]) {
    let r = 0;
    for (let i = 1; i < pts.length; i++) r = Math.max(r, Math.hypot(pts[i].x - pts[0].x, pts[i].y - pts[0].y));
    return r;
  }
  function snap45(a: Pt, b: Pt): Pt {
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const ang = Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) * (Math.PI / 4);
    const len = Math.hypot(dx, dy);
    return { x: a.x + Math.cos(ang) * len, y: a.y + Math.sin(ang) * len };
  }
  function square(a: Pt, b: Pt): Pt {
    const s = Math.max(Math.abs(b.x - a.x), Math.abs(b.y - a.y));
    return { x: a.x + s * Math.sign(b.x - a.x || 1), y: a.y + s * Math.sign(b.y - a.y || 1) };
  }

  function stepSize() {
    return Math.round(Math.max(26, Math.min(64, Math.max(W, H) / 40)));
  }
  const TEXT_K = [0.8, 1, 1.4];
  const STEP_K = [0.75, 1, 1.35];
  function textSize(i = wi) {
    return Math.round(Math.max(16, Math.min(48, Math.max(W, H) / 60)) * TEXT_K[i]);
  }
  /** The size (S, M, L) the strip shows: the selected mark's own, else the one the next mark takes. */
  const sizeIdx = $derived.by(() => {
    const s = sel;
    if (!s) return wi;
    const nearest = (opts: number[], v: number) => opts.reduce((best, o, i) => (Math.abs(o - v) < Math.abs(opts[best] - v) ? i : best), 0);
    if ("width" in s) return nearest(presets, s.width);
    if (s.kind === "text") return nearest(TEXT_K.map((_, i) => textSize(i)), s.size);
    if (s.kind === "step") return nearest(STEP_K.map((k) => stepSize() * k), s.size);
    return wi;
  });

  function newShape(p: Pt): Shape | null {
    const base = { id: nextId++, color };
    const w = presets[wi];
    const box = { x: p.x, y: p.y, w: 0, h: 0 };
    switch (tool) {
      case "arrow":
      case "line":
        return { ...base, kind: tool, a: p, b: p, width: w };
      case "rect":
      case "ellipse":
        return { ...base, kind: tool, box, width: w, fill };
      case "highlight":
        return { ...base, kind: "highlight", box, color: hlColor };
      case "redact":
        return { ...base, kind: "redact", box, mode: redactMode };
      case "spotlight":
        return { ...base, kind: "spotlight", box };
      case "pen":
        return { ...base, kind: "pen", pts: [fine(p)], width: w };
      default:
        return null;
    }
  }

  function updateSplit(e: PointerEvent) {
    const sx = origin.x + outer.x * zoom;
    const rw = outer.w * zoom;
    if (rw <= 0) return;
    splitRatio = Math.max(0, Math.min(1, (e.clientX - canvasLeft - sx) / rw));
  }

  function onDown(e: PointerEvent) {
    if (!img || e.button === 2) return;
    // No compatibility mousedown: its default focus change would blur a text box opened here.
    e.preventDefault();
    canvas!.setPointerCapture(e.pointerId);
    const p = toImg(e);
    if (e.button === 1 || spaceHeld) {
      drag = { kind: "pan", sx: e.clientX, sy: e.clientY, px: pan.x, py: pan.y };
      return;
    }
    if (compare !== null) {
      if (compare === "split") {
        drag = { kind: "split" };
        updateSplit(e);
      }
      return;
    }
    if (editing) {
      finishText();
      selected = null;
      return;
    }
    if (tool === "crop") {
      const c = cropDraft!;
      const hi = handleAt(p, boxHandles(c));
      const inside = p.x > c.x && p.x < c.x + c.w && p.y > c.y && p.y < c.y + c.h;
      drag = { kind: "crop", mode: hi >= 0 ? hi : inside ? "move" : "new", start: p, orig: { ...c } };
      return;
    }
    // Grab a handle of the selected shape with any tool: adjusting never needs a tool switch.
    if (sel) {
      const hi = handleAt(p, handlePts(sel));
      if (hi >= 0) {
        drag = { kind: "handle", idx: hi, orig: sel, origBox: sel.kind === "text" ? boundsOf(sel) : undefined, before: JSON.stringify($state.snapshot(doc)) };
        return;
      }
    }
    fresh = null;
    const hit = hitTest(doc, p, tol());
    // The background tool draws nothing, so it picks and moves annotations as Select does.
    const picks = tool === "select" || tool === "background";
    if (hit && grabs(hit)) {
      selected = hit.id;
      if (e.detail === 2 && hit.kind === "text") {
        startText(hit.id, false);
        return;
      }
      drag = { kind: "move", start: p, orig: hit, before: JSON.stringify($state.snapshot(doc)), moved: false };
      return;
    }
    if (picks) {
      selected = null;
      return;
    }
    if (tool === "step") {
      const n = nextStepNumber(doc, color);
      const s: Shape = { id: nextId++, color, kind: "step", at: p, n, size: Math.round(stepSize() * STEP_K[wi]) };
      commit({ ...doc, shapes: [...doc.shapes, s] });
      // Leave unselected so switching ink starts a new colour sequence at 1 without recolouring this step.
      selected = null;
      fresh = s.id;
      return;
    }
    if (tool === "text") {
      selected = null;
      drag = { kind: "textNew", start: p, cur: p };
      return;
    }
    const s = newShape(p);
    if (!s) return;
    const before = JSON.stringify($state.snapshot(doc));
    selected = null;
    // A mark under the press that the tool did not pick up (only the pen leaves one): if the press
    // never becomes a stroke, it selects that mark (onUp).
    drag = { kind: "draw", start: p, shape: s, before, tap: hit && strokeHittable(hit) ? hit.id : null };
    doc = { ...doc, shapes: [...doc.shapes, s] };
  }

  function onMove(e: PointerEvent) {
    if (!drag) {
      updateCursor(e);
      return;
    }
    if (drag.kind === "split") {
      updateSplit(e);
      return;
    }
    const p = toImg(e);
    const shift = e.shiftKey;
    if (drag.kind === "pan") {
      fitMode = false;
      pan = { x: drag.px + e.clientX - drag.sx, y: drag.py + e.clientY - drag.sy };
      return;
    }
    if (drag.kind === "textNew") {
      drag.cur = p;
      draw();
      return;
    }
    if (drag.kind === "crop") {
      const o = drag.orig;
      const clampC = (b: Box): Box => {
        const x = Math.max(0, Math.min(b.x, W - 1));
        const y = Math.max(0, Math.min(b.y, H - 1));
        return { x, y, w: Math.max(1, Math.min(b.w, W - x)), h: Math.max(1, Math.min(b.h, H - y)) };
      };
      const r = (b: Box): Box => ({ x: Math.round(b.x), y: Math.round(b.y), w: Math.round(b.w), h: Math.round(b.h) });
      if (drag.mode === "new") cropDraft = r(clampC(normBox(drag.start, { x: Math.max(0, Math.min(W, p.x)), y: Math.max(0, Math.min(H, p.y)) })));
      else if (drag.mode === "move") {
        const dx = Math.max(-o.x, Math.min(W - o.x - o.w, p.x - drag.start.x));
        const dy = Math.max(-o.y, Math.min(H - o.y - o.h, p.y - drag.start.y));
        cropDraft = r({ ...o, x: o.x + dx, y: o.y + dy });
      } else cropDraft = r(clampC(resizeBox(o, drag.mode, { x: Math.max(0, Math.min(W, p.x)), y: Math.max(0, Math.min(H, p.y)) })));
      return;
    }
    if (drag.kind === "move") {
      const dx = p.x - drag.start.x;
      const dy = p.y - drag.start.y;
      if (!drag.moved && Math.hypot(dx, dy) * zoom < 2) return;
      drag.moved = true;
      replaceShape(moveShape(drag.orig, dx, dy), false);
      return;
    }
    if (drag.kind === "handle") {
      const o = drag.orig;
      if (o.kind === "arrow" || o.kind === "line") {
        const fixed = drag.idx === 0 ? o.b : o.a;
        const q = shift ? snap45(fixed, p) : p;
        replaceShape(drag.idx === 0 ? { ...o, a: q } : { ...o, b: q }, false);
      } else if (o.kind === "text" && drag.origBox) {
        replaceShape(resizeTextBox(drag.origBox, o, drag.idx, p), false);
      } else if ("box" in o) {
        replaceShape({ ...o, box: resizeBox(o.box, drag.idx, p) } as Shape, false);
      }
      return;
    }
    if (drag.kind === "draw") {
      const s = drag.shape;
      let next: Shape = s;
      if (s.kind === "arrow" || s.kind === "line") next = { ...s, b: shift ? snap45(s.a, p) : p };
      else if ("box" in s) next = { ...s, box: normBox(drag.start, shift ? square(drag.start, p) : p) } as Shape;
      else if (s.kind === "pen") {
        // Every position the pointer reported since the last frame, not only the latest: a fast
        // stroke keeps its shape.
        const all = e.getCoalescedEvents?.() ?? [];
        let pts = s.pts;
        let last = pts[pts.length - 1];
        for (const ev of all.length ? all : [e]) {
          const q = fine(toImg(ev));
          if (Math.hypot(q.x - last.x, q.y - last.y) * zoom < 1.5) continue;
          if (pts === s.pts) pts = s.pts.slice();
          pts.push(q);
          last = q;
        }
        if (pts === s.pts) return;
        next = { ...s, pts };
      }
      drag.shape = next;
      replaceShape(next, false);
    }
  }

  function resizeBox(b: Box, idx: number, p: Pt): Box {
    let x0 = b.x;
    let y0 = b.y;
    let x1 = b.x + b.w;
    let y1 = b.y + b.h;
    if ([0, 6, 7].includes(idx)) x0 = p.x;
    if ([2, 3, 4].includes(idx)) x1 = p.x;
    if ([0, 1, 2].includes(idx)) y0 = p.y;
    if ([4, 5, 6].includes(idx)) y1 = p.y;
    return normBox({ x: x0, y: y0 }, { x: x1, y: y1 });
  }

  /** Resizes a text/note box fluidly without flipping inside-out or clipping wrapped lines. */
  function resizeTextBox(orig: Box, s: Extract<Shape, { kind: "text" }>, idx: number, p: Pt): Extract<Shape, { kind: "text" }> {
    const pad = s.bg ? s.size * 0.4 : 0;
    const minW = Math.max(s.size * 2, 48) + pad * 2;
    let x0 = orig.x;
    let w = s.w;
    if (idx === 0 || idx === 6 || idx === 7) {
      const right = orig.x + orig.w;
      x0 = Math.min(p.x, right - minW);
      w = Math.max(minW, right - x0);
    } else if (idx === 2 || idx === 3 || idx === 4) {
      w = Math.max(minW, p.x - orig.x);
    }
    const r1 = (v: number) => Math.round(v * 10) / 10;
    const nextW = w !== undefined ? r1(w) : undefined;
    const measured = measureText({ ...s, w: nextW, h: undefined });
    const minH = measured.contentH;
    let y0 = orig.y;
    let h = s.h;
    if (idx === 0 || idx === 1 || idx === 2) {
      const bottom = orig.y + orig.h;
      y0 = Math.min(p.y, bottom - minH);
      h = Math.max(minH, bottom - y0);
    } else if (idx === 4 || idx === 5 || idx === 6) {
      h = Math.max(minH, p.y - orig.y);
    } else if (h !== undefined && h < minH) {
      h = minH;
    }
    return { ...s, at: { x: r1(x0), y: r1(y0) }, w: nextW, h: h !== undefined ? r1(h) : undefined };
  }

  function onUp() {
    const d = drag;
    drag = null;
    if (!d) return;
    if (d.kind === "textNew") {
      const b = normBox(d.start, d.cur);
      const sized = b.w * zoom >= 12 && b.h * zoom >= 12;
      const sz = textSize();
      const pad = textBg ? sz * 0.4 : 0;
      const minW = Math.max(sz * 2, 48) + pad * 2;
      const minH = sz * 1.25 + pad * 2;
      const r1 = (v: number) => Math.round(v * 10) / 10;
      const s: Shape = sized
        ? { id: nextId++, color, kind: "text", at: { x: r1(b.x), y: r1(b.y) }, text: "", size: sz, bg: textBg, w: r1(Math.max(b.w, minW)), h: r1(Math.max(b.h, minH)) }
        : { id: nextId++, color, kind: "text", at: d.start, text: "", size: sz, bg: textBg };
      commit({ ...doc, shapes: [...doc.shapes, s] });
      selected = s.id;
      startText(s.id, true);
      return;
    }
    if (d.kind === "draw") {
      const s = d.shape;
      const b = boundsOf(s);
      const tiny = s.kind === "arrow" || s.kind === "line" ? Math.hypot(s.b.x - s.a.x, s.b.y - s.a.y) * zoom < 4 : s.kind === "pen" ? s.pts.length < 2 : b.w * zoom < 3 || b.h * zoom < 3;
      // A press on a mark that never became a stroke selects the mark, as pressing it always has.
      const tapped = d.tap !== null && s.kind === "pen" && reach(s.pts) * zoom < 4;
      if (tiny || tapped) {
        doc = JSON.parse(d.before);
        if (d.tap !== null) selected = d.tap;
        return;
      }
      past.push(d.before);
      future = [];
      dirty = canUndo = true;
      canRedo = false;
      // Coloured drawing tools leave the finished mark unselected so you can immediately pick
      // another ink or size and draw elsewhere without recolouring the mark you just placed.
      // Redact and spotlight stay selected so you can adjust their boxes right away.
      const leaveUnselected = s.kind !== "redact" && s.kind !== "spotlight";
      selected = leaveUnselected ? null : s.id;
      if (leaveUnselected) fresh = s.id;
    } else if ((d.kind === "move" && d.moved) || d.kind === "handle") {
      past.push(d.before);
      future = [];
      dirty = canUndo = true;
      canRedo = false;
    }
  }

  function updateCursor(e: PointerEvent) {
    if (!canvas) return;
    const p = toImg(e);
    const picks = tool === "select" || tool === "background";
    let c = picks ? "default" : tool === "text" ? "text" : "crosshair";
    if (spaceHeld) c = "grab";
    else if (compare !== null) c = compare === "split" ? "ew-resize" : "default";
    else if (tool === "crop" && cropDraft) {
      const hi = handleAt(p, boxHandles(cropDraft));
      c = hi >= 0 ? BOX_CURSORS[hi] : "move";
    } else if (sel) {
      const hi = handleAt(p, handlePts(sel));
      if (hi >= 0) c = sel.kind === "arrow" || sel.kind === "line" ? "pointer" : BOX_CURSORS[hi];
      else {
        const hit = hitTest(doc, p, tol());
        if (hit && grabs(hit)) c = "move";
      }
    } else {
      const hit = hitTest(doc, p, tol());
      if (hit && grabs(hit)) c = "move";
    }
    if (c !== lastCursor) {
      lastCursor = c;
      canvas.style.cursor = c;
    }
  }

  function onWheel(e: WheelEvent) {
    if (!e.ctrlKey) {
      fitMode = false;
      pan = { x: pan.x - e.deltaX, y: pan.y - e.deltaY };
      return;
    }
    e.preventDefault();
    const mx = e.clientX - canvasLeft;
    const my = e.clientY - canvasTop;
    const before = toImg(e);
    const z = Math.max(0.05, Math.min(8, zoom * Math.exp(-e.deltaY * 0.0015)));
    setZoom(z, before, mx, my);
  }
  function setZoom(z: number, anchor?: Pt, mx?: number, my?: number) {
    fitMode = false;
    const a = anchor ?? { x: view.x + view.w / 2, y: view.y + view.h / 2 };
    const sx = mx ?? sw / 2;
    const sy = my ?? sh / 2;
    zoom = z;
    // keep the anchor under the same screen point
    pan = { x: sx - sw / 2 + (view.x + view.w / 2 - a.x) * z, y: sy - sh / 2 + (view.y + view.h / 2 - a.y) * z };
  }
  function fit() {
    fitMode = true;
    pan = { x: 0, y: 0 };
    zoom = fitZoom();
  }

  // ---- text ----
  async function startText(sid: number, isNew = false) {
    editIsNew = isNew;
    editBefore = isNew ? null : JSON.stringify($state.snapshot(doc));
    editing = { id: sid };
    await tick();
    textEl?.focus();
    if (!isNew) textEl?.select();
  }
  function finishText() {
    if (!editing) return;
    const s = doc.shapes.find((x) => x.id === editing!.id);
    const wasNew = editIsNew;
    const before = editBefore;
    editing = null;
    editBefore = null;
    editIsNew = false;
    textResize = null;
    if (s && s.kind === "text" && !s.text.trim()) {
      doc = { ...doc, shapes: doc.shapes.filter((x) => x.id !== s.id) };
      if (wasNew) past.pop();
      else if (before !== null) {
        past.push(before);
        future = [];
        dirty = true;
      }
      selected = null;
      canUndo = past.length > 0;
      canRedo = future.length > 0;
      return;
    }
    if (!wasNew && before !== null && JSON.stringify($state.snapshot(doc)) !== before) {
      past.push(before);
      future = [];
      canUndo = true;
      canRedo = false;
      dirty = true;
    }
  }
  function startTextResize(e: PointerEvent, idx: number) {
    const s = editShape;
    if (!s) return;
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    textResize = { idx, orig: $state.snapshot(s) as Extract<Shape, { kind: "text" }>, origBox: boundsOf(s) };
  }
  function onTextResizeMove(e: PointerEvent) {
    if (!textResize) return;
    e.preventDefault();
    e.stopPropagation();
    replaceShape(resizeTextBox(textResize.origBox, textResize.orig, textResize.idx, toImg(e)), false);
    dirty = true;
  }
  function endTextResize(e: PointerEvent) {
    if (!textResize) return;
    e.preventDefault();
    e.stopPropagation();
    textResize = null;
    textEl?.focus();
  }
  /** The mark just drawn (unselected, so picking another ink or size sets the next mark instead
   *  of mutating it), while Delete, Arrow nudge, Duplicate, Esc and switching to Select still
   *  reach it cleanly. */
  let fresh: number | null = null;
  const keyTarget = () => sel ?? (fresh !== null ? (doc.shapes.find((s) => s.id === fresh) ?? null) : null);

  const editShape = $derived(editing ? (doc.shapes.find((s) => s.id === editing!.id) as Extract<Shape, { kind: "text" }> | undefined) : undefined);
  function onTextInput(e: Event) {
    const s = editShape;
    if (!s) return;
    replaceShape({ ...s, text: (e.currentTarget as HTMLTextAreaElement).value }, false);
    dirty = true;
  }

  // ---- style ----
  function setColor(c: string) {
    if (styleTarget === "highlight") {
      if (!HIGHLIGHT_INKS.some((k) => k.value === c)) return;
      hlColor = c;
    } else color = c;
    // Picking the ink a mark already has is not an edit, so it leaves no undo step; nor does an
    // ink for a mark that shows none (a redaction, a spotlight).
    if (sel && sel.kind !== "redact" && sel.kind !== "spotlight" && sel.color !== c) {
      if (sel.kind === "step") {
        commit(renumber({ ...doc, shapes: doc.shapes.map((x) => (x.id === sel.id ? { ...sel, color: c } : x)) }));
      } else {
        const record = !(editing && editing.id === sel.id);
        replaceShape({ ...sel, color: c } as Shape, record);
        if (!record) dirty = true;
      }
    }
  }
  function setWidth(i: number) {
    wi = i;
    if (!sel) return;
    let next: Shape | null = null;
    if (sel.kind === "text") next = { ...sel, size: textSize(i) };
    else if (sel.kind === "step") next = { ...sel, size: Math.round(stepSize() * STEP_K[i]) };
    else if ("width" in sel) next = { ...sel, width: presets[i] } as Shape;
    if (!next) return;
    const was = "size" in sel ? sel.size : "width" in sel ? sel.width : null;
    const now = "size" in next ? next.size : "width" in next ? next.width : null;
    if (was !== now) {
      const record = !(editing && editing.id === sel.id);
      replaceShape(next, record);
      if (!record) dirty = true;
    }
  }
  // The toggles flip what the strip shows: the selected mark's own state when there is one.
  function toggleFill() {
    fill = !(sel && "fill" in sel ? sel.fill : fill);
    if (sel && (sel.kind === "rect" || sel.kind === "ellipse")) replaceShape({ ...sel, fill });
  }
  function toggleTextBg() {
    textBg = !(sel && "bg" in sel ? sel.bg : textBg);
    if (sel && sel.kind === "text") {
      const record = !(editing && editing.id === sel.id);
      replaceShape({ ...sel, bg: textBg }, record);
      if (!record) dirty = true;
    }
  }
  function setRedact(m: "pixelate" | "blur" | "solid") {
    redactMode = m;
    if (sel && sel.kind === "redact" && sel.mode !== m) replaceShape({ ...sel, mode: m });
  }
  function remove() {
    const t = keyTarget();
    if (!t) return;
    commit(renumber({ ...doc, shapes: doc.shapes.filter((s) => s.id !== t.id) }));
    selected = null;
    fresh = null;
  }
  function duplicate() {
    const t = keyTarget();
    if (!t) return;
    const k = 16 / zoom;
    const copy = { ...moveShape(t, k, k), id: nextId++ } as Shape;
    commit(renumber({ ...doc, shapes: [...doc.shapes, copy] }));
    selected = copy.id;
    fresh = null;
  }

  function pickTool(t: Tool) {
    compare = null;
    if (editing) finishText();
    if (tool === "crop" && t !== "crop") cropDraft = null;
    tool = t;
    if (DRAW_TOOLS.includes(t)) homeTool = t;
    if (t === "crop") {
      selected = null;
      cropDraft = doc.crop ? { ...doc.crop } : { x: 0, y: 0, w: W, h: H };
    }
    if (t !== "select" && t !== "crop" && t !== "background") selected = null;
    // Select and Background take the mark just drawn as their selection.
    else if (t !== "crop" && selected === null && fresh !== null && doc.shapes.some((s) => s.id === fresh)) selected = fresh;
    fresh = null;
  }

  function toggleCompare() {
    if (!hasEdits && !compare) return;
    if (editing) finishText();
    if (tool === "crop") {
      cropDraft = null;
      tool = homeTool;
    }
    selected = null;
    fresh = null;
    compare = compare ? null : "split";
    if (compare) splitRatio = 0.5;
  }

  // ---- background ----
  function frameFill(fill: FillId | null) {
    if ((doc.frame?.fill ?? null) === fill) return;
    commit({ ...doc, frame: fill ? { ...(doc.frame ?? defaultFrame(fill)), fill } : null });
  }
  function framePatch(p: Partial<Frame>) {
    if (doc.frame) commit({ ...doc, frame: { ...doc.frame, ...p } });
  }
  function applyCrop() {
    const c = cropDraft;
    if (!c) return;
    const full = c.x <= 0 && c.y <= 0 && c.w >= W && c.h >= H;
    commit({ ...doc, crop: full ? null : c });
    cropDraft = null;
    tool = "select";
    fit();
  }
  function cancelCrop() {
    cropDraft = null;
    tool = "select";
  }
  function resetCrop() {
    cropDraft = { x: 0, y: 0, w: W, h: H };
  }
  function resetAll() {
    compare = null;
    commit(emptyDoc());
    selected = null;
    fresh = null;
  }

  // ---- output ----
  async function apply() {
    if (!img || id === null || !dirty) return;
    if (editing) finishText();
    const snap = $state.snapshot(doc) as Doc;
    const png = await exportPng(img, W, H, snap);
    await api.setDoc(id, JSON.stringify(snap));
    await api.applyEdit(id, png);
    dirty = false;
  }
  function flash(text: string, kind: "ok" | "err" | "info" = "ok") {
    toast = { text, kind, t: Date.now() };
    const t = toast.t;
    setTimeout(() => {
      if (toast?.t === t) toast = null;
    }, 1800);
  }
  async function copy() {
    busy = "copy";
    try {
      await apply();
      if (id !== null) await api.copyCapture(id);
      flash("Copied");
    } catch (e) {
      flash(String(e), "err");
    }
    busy = "";
  }
  async function save() {
    busy = "save";
    try {
      await apply();
      const s = await api.getSettings();
      if (id !== null) await api.saveCapture(id);
      flash(s.saveToFolder ? (s.keepOriginal && hasEdits ? "Saved alongside original" : "Saved") : "Saved to " + s.folder.split(/[\\/]/).slice(-2).join("\\"));
    } catch (e) {
      flash(String(e), "err");
    }
    busy = "";
  }
  async function pin() {
    if (busy) return;
    busy = "pin";
    try {
      await apply();
      if (id !== null) await api.pinCapture(id);
      flash("Pinned to the screen");
    } catch (e) {
      flash(String(e), "err");
    }
    busy = "";
  }
  /** The words in the capture, read once per capture (Windows' own text recognition, on this PC). */
  async function readText() {
    if (id === null) return null;
    if (ocr?.id === id) return ocr.lines;
    const capId = id;
    const lines = await api.ocrLines(capId);
    if (id === capId) ocr = { id: capId, lines };
    return lines;
  }
  /** A second reading at the image's own size (empty when the first one already was): the
   *  engine misses different words at each size, so redaction looks at both. */
  async function readSecond() {
    if (id === null) return [];
    if (ocr2?.id === id) return ocr2.lines;
    const capId = id;
    const lines = await api.ocrLines(capId, true);
    if (id === capId) ocr2 = { id: capId, lines };
    return lines;
  }
  async function copyText() {
    if (busy) return;
    busy = "text";
    try {
      const lines = await readText();
      if (!lines) return;
      // Only what the image shows: words cropped away or under a redaction stay out.
      const redacted = doc.shapes.filter((s) => s.kind === "redact").map((s) => (s as Extract<Shape, { kind: "redact" }>).box);
      const text = visibleText(lines, doc.crop, redacted);
      if (!text) flash("No text found in this capture", "info");
      else {
        await api.copyText(text);
        const n = text.split("\n").length;
        flash(n === 1 ? `Copied “${text.length > 40 ? text.slice(0, 38) + "…" : text}”` : `Copied ${n} lines of text`);
      }
    } catch (e) {
      flash(String(e), "err");
    } finally {
      busy = "";
    }
  }
  async function autoRedact() {
    if (busy) return;
    busy = "redact";
    try {
      const lines = await readText();
      if (!lines) return;
      const more = await readSecond();
      const have = doc.shapes.filter((s) => s.kind === "redact").map((s) => (s as Extract<Shape, { kind: "redact" }>).box);
      const covered = (b: Box) => have.some((h) => b.x + b.w / 2 > h.x && b.x + b.w / 2 < h.x + h.w && b.y + b.h / 2 > h.y && b.y + b.h / 2 < h.y + h.h);
      const found = privateBoxes(lines, more).filter((b) => !covered(b));
      if (!found.length) {
        flash(have.length ? "Nothing else private found" : "No private details found", "info");
        return;
      }
      const added: Shape[] = found.map((box) => ({ id: nextId++, color, kind: "redact", box, mode: redactMode }));
      commit({ ...doc, shapes: [...doc.shapes, ...added] });
      selected = null;
      fresh = null;
      flash(`Redacted ${found.length} private ${found.length === 1 ? "detail" : "details"}. Each one stays adjustable.`);
    } catch (e) {
      flash(String(e), "err");
    } finally {
      busy = "";
    }
  }
  async function done() {
    busy = "done";
    try {
      await apply();
      await api.editorClose();
    } catch (e) {
      flash(String(e), "err");
      busy = "";
    }
  }

  // ---- keyboard ----
  /** The button the pointer last pressed: it holds focus only because it was clicked, so Enter
   *  and Space stay the editor's (Done, pan) rather than pressing it again. Tab clears it. */
  let clicked: Element | null = null;
  function onPointerDownCapture(e: PointerEvent) {
    clicked = (e.target as Element | null)?.closest?.("button, a") ?? null;
  }
  function onKey(e: KeyboardEvent) {
    // A control that handled the key itself (the segmented control's arrows) keeps it, so an
    // arrow never also nudges the selected shape.
    if (e.defaultPrevented) return;
    // Space and Enter on a focused field, or on a button reached with the keyboard, belong to it:
    // they activate it, never pan the canvas or apply and close the editor. A button that only
    // has focus because it was clicked (a swatch, a tool) leaves them to the editor.
    const target = e.target as Element | null;
    if (e.key === "Tab") clicked = null;
    const field = target?.closest?.("input, select, textarea");
    const button = target?.closest?.("button, a");
    const control = !editing && (field || (button && button !== clicked));
    if (control && (e.key === " " || e.key === "Enter")) return;
    if (e.key === " " && !editing) {
      if (!spaceHeld) {
        spaceHeld = true;
        if (canvas && lastCursor !== "grab") {
          lastCursor = "grab";
          canvas.style.cursor = "grab";
        }
      }
      e.preventDefault();
      return;
    }
    if (editing) {
      if (e.key === "Escape" || (e.key === "Enter" && (e.ctrlKey || !e.shiftKey))) {
        e.preventDefault();
        finishText();
      }
      return;
    }
    // The keys set in Settings → Shortcuts come first; then the fixed ones (Esc, Delete, the
    // arrows, 1 to 7 for the inks, and Enter to apply a crop).
    const is = (id: string) => matches(e, key(id));
    const commands: [string, () => void][] = [
      ["undo", undo],
      ["redo", redo],
      ["copy", copy],
      ["save", save],
      ["duplicate", duplicate],
      ["pin", pin],
      ["copyText", copyText],
      ["autoRedact", autoRedact],
      ["fit", fit],
      ["actual", () => setZoom(1)],
      ["zoomIn", () => setZoom(Math.min(8, zoom * 1.25))],
      ["zoomOut", () => setZoom(Math.max(0.05, zoom / 1.25))],
      ["compare", toggleCompare],
      // At the end of the range the key does nothing: it must not quietly hand the selected mark's
      // size to the next mark.
      ["smaller", () => sizeIdx > 0 && setWidth(sizeIdx - 1)],
      ["larger", () => sizeIdx < 2 && setWidth(sizeIdx + 1)],
    ];
    for (const [cid, run] of commands) {
      if (is(cid)) {
        e.preventDefault();
        run();
        return;
      }
    }
    // Ctrl+Shift+Z redoes too, as in most apps, unless it has been given to something else.
    if (matches(e, "Ctrl+Shift+Z") && !Object.values(keys).some((k) => norm(k) === "Ctrl+Shift+Z")) {
      e.preventDefault();
      redo();
      return;
    }
    if (e.key === "Escape") {
      if (compare) compare = null;
      else if (tool === "crop") cancelCrop();
      else if (selected !== null) selected = null;
      else if (fresh !== null) fresh = null;
      else done();
      return;
    }
    if (tool === "crop" && e.key === "Enter" && !e.ctrlKey && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      applyCrop();
      return;
    }
    if (is("done")) {
      e.preventDefault();
      done();
      return;
    }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === "Delete" || e.key === "Backspace") {
      remove();
      return;
    }
    const nudged = e.key.startsWith("Arrow") ? keyTarget() : null;
    if (nudged) {
      const step = (e.shiftKey ? 10 : 1);
      const d = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key]!;
      replaceShape(moveShape(nudged, d[0], d[1]));
      e.preventDefault();
      return;
    }
    if (/^[1-7]$/.test(e.key)) return setColor(INKS[Number(e.key) - 1].value);
    const t = toolList.find((t) => is(t.id));
    if (t) pickTool(t.id);
  }
  function onKeyUp(e: KeyboardEvent) {
    if (e.key === " ") {
      spaceHeld = false;
      if (canvas && lastCursor !== "") {
        lastCursor = "";
        canvas.style.cursor = "";
      }
    }
  }

  const textBox = $derived.by(() => {
    const s = editShape;
    if (!s) return null;
    const m = measureText(s);
    const p = toScreen(s.at);
    const fixedW = s.w !== undefined;
    const w = fixedW ? m.w * zoom : Math.max(m.w * zoom + 12, 56);
    const h = Math.max(m.h * zoom, s.size * 1.25 * zoom + m.pad * 2 * zoom);
    const r = s.bg ? Math.min(s.size * 0.3, m.w / 2, m.h / 2) * zoom : 3;
    return { x: p.x, y: p.y, w, h, r, fixedW, size: s.size * zoom, pad: m.pad * zoom, color: s.color, bg: s.bg };
  });
  const HANDLE_POS: [number, number][] = [
    [0, 0],
    [0.5, 0],
    [1, 0],
    [1, 0.5],
    [1, 1],
    [0.5, 1],
    [0, 1],
    [0, 0.5],
  ];
  const zoomLabel = $derived(`${Math.round(zoom * 100)}%`);
  const showStyle = $derived(tool !== "crop" && tool !== "select" ? true : sel !== null);
  const hasWidth = $derived(["arrow", "line", "rect", "ellipse", "pen", "text", "step"].includes(styleTarget));
  const hasColor = $derived(styleTarget !== "redact" && styleTarget !== "spotlight");
  const activeToolInfo = $derived(toolById(styleTarget));
</script>

<svelte:window onkeydown={onKey} onkeyup={onKeyUp} onpointerdowncapture={onPointerDownCapture} />

<div class="win" class:calm={isCalm()}>
  <!-- Vellum's 44px top bar: the page's one title and, a step back, the capture it is editing;
       history, compare, utilities, output actions, then the caption buttons. Everything that
       isn't a control drags the window. -->
  <header class="top" data-tauri-drag-region>
    <div class="where mark-host" data-tauri-drag-region>
      <Mark size={20} arrive hover />
      <h1 class="title" data-tauri-drag-region>Editor</h1>
      <span class="part" data-tauri-drag-region title={name}>{name || "Capture"}</span>
    </div>

    <div class="actions" data-tauri-drag-region>
      <div class="act-group">
        <button class="btn sm icon quiet" aria-label="Undo" title="Undo" data-tip-keys={tipKeys(key("undo"))} disabled={!canUndo} onclick={undo}><Icon name="undo" size={15} /></button>
        <button class="btn sm icon quiet" aria-label="Redo" title="Redo" data-tip-keys={tipKeys(key("redo"))} disabled={!canRedo} onclick={redo}><Icon name="redo" size={15} /></button>
      </div>
      <span class="sep" aria-hidden="true"></span>
      <div class="act-group">
        <button
          class="btn sm quiet lbl toggle"
          class:on={compare !== null}
          aria-pressed={compare !== null}
          aria-label="Before and after"
          title="Before and after"
          data-tip-desc="Slide to compare the untouched original with your edits."
          data-tip-keys={tipKeys(key("compare"))}
          disabled={!hasEdits && !compare}
          onclick={toggleCompare}
        ><Icon name="compare" size={15} /><span>Compare</span></button>
        <button class="btn sm icon quiet" aria-label="Copy text" title="Copy text" data-tip-desc="Copies the words in the image. Words cropped away or redacted stay out." data-tip-keys={tipKeys(key("copyText"))} disabled={busy !== ""} onclick={copyText}><Icon name="scan" size={15} /></button>
        <button class="btn sm icon quiet" aria-label="Pin to screen" title="Pin to screen" data-tip-desc="Keeps the image on top of every window, to compare or copy from." data-tip-keys={tipKeys(key("pin"))} disabled={busy !== ""} onclick={pin}><Icon name="pin" size={15} /></button>
      </div>
      <span class="sep" aria-hidden="true"></span>
      <div class="act-group">
        <button class="btn sm lbl" onclick={copy} disabled={busy !== ""} aria-label="Copy" title="Copy" data-tip-keys={tipKeys(key("copy"))}><Icon name="copy" size={14} /><span>Copy</span></button>
        <button class="btn sm lbl" onclick={save} disabled={busy !== ""} aria-label="Save to folder" title="Save to folder" data-tip-keys={tipKeys(key("save"))}><Icon name="insert" size={14} /><span>Save</span></button>
        <button class="btn sm primary" onclick={done} disabled={busy !== ""} title="Done" data-tip-desc="Apply to the thumbnail, clipboard and saved file, and close." data-tip-keys={tipKeys(key("done"))}><Icon name="check" size={14} />{busy === "done" ? "Applying" : "Done"}</button>
      </div>
    </div>
    <span class="divider" aria-hidden="true"></span>

    <div class="wc">
      <button aria-label="Minimize" title="Minimize" onclick={() => win.minimize()}>{@html icons.min}</button>
      <button aria-label="Maximize" title="Maximize" onclick={() => win.toggleMaximize()}>{@html icons.max}</button>
      <button aria-label="Close" title="Close" data-tip-desc="Keeps your edits, as Done does." class="close" onclick={done}>{@html icons.close}</button>
    </div>
  </header>

  <div class="workspace">
    <!-- Left tool rail: grouped into clear categories so every icon reads at a glance, matching
         Settings' rail surface and Vellum's recessed wells. -->
    <div class="rail" role="toolbar" aria-label="Tools" aria-orientation="vertical" data-tip-side="right">
      <div class="rail-well single">
        <button
          class="tool wide"
          class:on={tool === "select" && !compare}
          aria-pressed={tool === "select" && !compare}
          aria-label={key("select") ? `${selectTool.label} (${norm(key("select"))})` : selectTool.label}
          title={selectTool.label}
          data-tip-desc={selectTool.desc}
          data-tip-keys={tipKeys(key("select"))}
          onclick={() => pickTool("select")}
        >
          {@html icons.select}
          <span>Select</span>
        </button>
      </div>

      {#each toolSections as sec (sec.id)}
        <div class="rail-sec">
          <div class="rail-head" aria-hidden="true">{sec.title}</div>
          <div class="rail-well grid">
            {#each sec.tools as tid}
              {@const t = toolById(tid)}
              <button
                class="tool"
                class:on={tool === t.id && !compare}
                aria-pressed={tool === t.id && !compare}
                aria-label={key(t.id) ? `${t.label} (${norm(key(t.id))})` : t.label}
                title={t.label}
                data-tip-desc={t.desc}
                data-tip-keys={tipKeys(key(t.id))}
                onclick={() => pickTool(t.id)}
              >
                {@html icons[t.icon]}
              </button>
            {/each}
          </div>
        </div>
      {/each}
    </div>

    <div class="main">
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div
        class="context"
        role="toolbar"
        aria-label="Style"
        onmousedown={(e) => {
          if (editing) e.preventDefault();
        }}
      >
        {#if compare !== null}
          <span class="ctx-tag"><Icon name="compare" size={13} /><span>Before &amp; After</span></span>
          <span class="sep" aria-hidden="true"></span>
          <Segmented
            label="Comparison view"
            value={compare}
            options={[
              { value: "split", label: "Split" },
              { value: "original", label: "Original" },
              { value: "edited", label: "Edited" },
            ]}
            onchange={(v) => (compare = v)}
          />
          {#if compare === "split"}
            <span class="hint">Drag the divider to compare original and edited.</span>
          {/if}
          <span class="grow"></span>
          <button class="btn sm quiet" onclick={() => (compare = null)}>Back to editing <kbd class="key mini">Esc</kbd></button>
        {:else if tool === "crop"}
          <span class="ctx-tag"><Icon name="crop" size={13} /><span>Crop</span></span>
          <span class="sep" aria-hidden="true"></span>
          <span class="dims num">{cropDraft ? `${cropDraft.w} × ${cropDraft.h}` : ""}</span>
          <span class="hint">Drag the frame or corners. Reopen anytime to widen.</span>
          <span class="grow"></span>
          <button class="btn sm quiet" onclick={resetCrop}><Icon name="fit" size={14} />Full image</button>
          <button class="btn sm quiet" onclick={cancelCrop}>Cancel <kbd class="key mini">Esc</kbd></button>
          <button class="btn sm primary" onclick={applyCrop}><Icon name="check" size={14} />Crop <kbd class="key mini on">Enter</kbd></button>
        {:else if tool === "background"}
          <span class="ctx-tag"><Icon name="background" size={13} /><span>Background</span></span>
          <span class="sep" aria-hidden="true"></span>
          <div class="swatches" role="radiogroup" aria-label="Background">
            <button class="sw none" class:on={!doc.frame} role="radio" aria-checked={!doc.frame} aria-label="No background" title="None" onclick={() => frameFill(null)}></button>
            {#each FILLS as f}
              {@const active = doc.frame?.fill === f.id}
              <button class="sw" class:on={active} role="radio" aria-checked={active} aria-label={f.name} title={f.name} style:--c={fillCss(f.id)} onclick={() => frameFill(f.id)}></button>
            {/each}
          </div>
          {#if doc.frame}
            {@const fr = doc.frame}
            <span class="sep" aria-hidden="true"></span>
            <Segmented
              label="Padding"
              value={String(fr.pad)}
              options={[
                { value: "0.04", label: "Tight" },
                { value: "0.08", label: "Medium" },
                { value: "0.12", label: "Wide" },
              ]}
              onchange={(v) => framePatch({ pad: Number(v) as Frame["pad"] })}
            />
            <span class="sep" aria-hidden="true"></span>
            <!-- A tick says "on" without leaning on the surface alone; it keeps its space when off, so
                 the label never shifts. -->
            <button class="btn sm quiet toggle" class:on={fr.round} aria-pressed={fr.round} onclick={() => framePatch({ round: !fr.round })}><span class="tick" class:off={!fr.round}><Icon name="check" size={13} /></span>Rounded</button>
            <button class="btn sm quiet toggle" class:on={fr.shadow} aria-pressed={fr.shadow} onclick={() => framePatch({ shadow: !fr.shadow })}><span class="tick" class:off={!fr.shadow}><Icon name="check" size={13} /></span>Shadow</button>
          {:else}
            <span class="hint">A backdrop for posting: padding, rounded corners and a soft shadow.</span>
          {/if}
          <span class="grow"></span>
          {#if sel}
            <button class="btn sm quiet" onclick={duplicate} title="Duplicate" data-tip-keys={tipKeys(key("duplicate"))}><Icon name="copy" size={14} />Duplicate</button>
            <button class="btn sm quiet danger" onclick={remove} title="Delete" data-tip-keys="Delete"><Icon name="trash" size={14} />Delete</button>
          {/if}
        {:else if showStyle}
          <span class="ctx-tag" class:sel-tag={sel !== null}>
            <Icon name={activeToolInfo.icon} size={13} />
            <span>{activeToolInfo.label}</span>
          </span>
          <span class="sep" aria-hidden="true"></span>
          {#if hasColor}
            <div class="swatches" role="radiogroup" aria-label="Colour">
              {#each inkList as ink, i}
                {@const active = (sel && "color" in sel ? sel.color : toolInk) === ink.value}
                <button
                  class="sw"
                  class:on={active}
                  role="radio"
                  aria-checked={active}
                  aria-label="{ink.name} ({i + 1})"
                  title={ink.name}
                  data-tip-desc={styleTarget === "step" && !sel ? `Next ${ink.name.toLowerCase()} number: ${nextStepNumber(doc, ink.value)}` : undefined}
                  data-tip-keys={String(i + 1)}
                  style:--c={ink.value}
                  onclick={() => setColor(ink.value)}
                ></button>
              {/each}
            </div>
          {/if}
          {#if hasWidth}
            <span class="sep" aria-hidden="true"></span>
            <div class="sizes" role="radiogroup" aria-label="Size">
              {#each ["S", "M", "L"] as label, i}
                <button class="size" class:on={sizeIdx === i} role="radio" aria-checked={sizeIdx === i} aria-label="Size {label}" title={i === 0 ? "Smaller" : i === 2 ? "Larger" : "Medium"} data-tip-keys={i === 0 ? tipKeys(key("smaller")) : i === 2 ? tipKeys(key("larger")) : undefined} onclick={() => setWidth(i)}>
                  <i style:height="{[2, 3.5, 5.5][i]}px"></i>
                </button>
              {/each}
            </div>
          {/if}
          {#if styleTarget === "step" && !sel}
            <span class="sep" aria-hidden="true"></span>
            <span class="step-next" title="Next step number" data-tip-desc="Each ink colour counts from 1 independently.">
              <span class="step-dot num" style:--c={color} style:--on={onColor(color)}>{nextStep}</span>
              <span>Next</span>
            </span>
          {/if}
          {#if styleTarget === "rect" || styleTarget === "ellipse"}
            {@const isFilled = sel && "fill" in sel ? sel.fill : fill}
            <span class="sep" aria-hidden="true"></span>
            <button class="btn sm quiet toggle" class:on={isFilled} aria-pressed={isFilled} onclick={toggleFill}><span class="tick" class:off={!isFilled}><Icon name="check" size={13} /></span>Filled</button>
          {/if}
          {#if styleTarget === "text"}
            {@const hasLabel = sel && "bg" in sel ? sel.bg : textBg}
            <span class="sep" aria-hidden="true"></span>
            <button class="btn sm quiet toggle" class:on={hasLabel} aria-pressed={hasLabel} onclick={toggleTextBg}><span class="tick" class:off={!hasLabel}><Icon name="check" size={13} /></span>Label</button>
            {#if editing}
              <span class="hint tip-inline">Shift+Enter new line · Drag handles to resize</span>
            {/if}
          {/if}
          {#if styleTarget === "redact"}
            <Segmented
              label="Redaction"
              value={sel && sel.kind === "redact" ? sel.mode : redactMode}
              options={[
                { value: "pixelate", label: "Pixelate" },
                { value: "blur", label: "Blur" },
                { value: "solid", label: "Solid" },
              ]}
              onchange={(m) => setRedact(m)}
            />
            {#if !sel}
              <span class="sep" aria-hidden="true"></span>
              <button
                class="btn sm quiet"
                disabled={busy !== ""}
                onclick={autoRedact}
                data-tip-desc="Finds email addresses, phone and card numbers, API keys and IP addresses, and covers each one. Read on this PC."
                data-tip-keys={tipKeys(key("autoRedact"))}><Icon name="shield" size={14} />{busy === "redact" ? "Looking…" : "Find private details"}</button
              >
            {/if}
          {/if}
          {#if styleTarget === "spotlight"}
            <span class="hint">Drag over what matters; everything else dims. Draw more than one to light several areas.</span>
          {/if}
          <span class="grow"></span>
          {#if sel && !editing}
            <button class="btn sm quiet" onclick={duplicate} title="Duplicate" data-tip-keys={tipKeys(key("duplicate"))}><Icon name="copy" size={14} />Duplicate</button>
            <button class="btn sm quiet danger" onclick={remove} title="Delete" data-tip-keys="Delete"><Icon name="trash" size={14} />Delete</button>
          {:else if hasEdits && !editing}
            <button class="btn sm quiet" onclick={resetAll}><Icon name="reset" size={14} />Back to original</button>
          {/if}
        {:else}
          <span class="ctx-tag"><Icon name="select" size={13} /><span>Select</span></span>
          <span class="sep" aria-hidden="true"></span>
          <span class="hint">Click any annotation to move, resize or restyle it. Every edit stays adjustable.</span>
          <span class="grow"></span>
          {#if hasEdits}<button class="btn sm quiet" onclick={resetAll}><Icon name="reset" size={14} />Back to original</button>{/if}
        {/if}
      </div>

      <div class="stage" bind:this={stage}>
        <canvas
          bind:this={canvas}
          style:width="{sw}px"
          style:height="{sh}px"
          onpointerdown={onDown}
          onpointermove={onMove}
          onpointerup={onUp}
          onpointercancel={onUp}
          onwheel={onWheel}
          oncontextmenu={(e) => e.preventDefault()}
        ></canvas>
        {#if textBox && editShape}
          <div
            class="text-wrap"
            style:left="{textBox.x}px"
            style:top="{textBox.y}px"
            style:width="{textBox.w}px"
            style:height="{textBox.h}px"
          >
            <textarea
              bind:this={textEl}
              class="text-edit"
              class:bg={textBox.bg}
              class:wrap={textBox.fixedW}
              style:font={textFont(textBox.size)}
              style:line-height="{1.25}"
              style:padding="{textBox.pad}px"
              style:border-radius="{textBox.r}px"
              style:--c={textBox.color}
              style:--on={onColor(textBox.color)}
              value={editShape.text}
              oninput={onTextInput}
              onblur={finishText}
              spellcheck="false"
              aria-label="Annotation text"
            ></textarea>
            {#each HANDLE_POS as [hx, hy], hi}
              <button
                type="button"
                class="text-handle"
                tabindex="-1"
                aria-label="Resize text box"
                style:left="{hx * 100}%"
                style:top="{hy * 100}%"
                style:cursor={BOX_CURSORS[hi]}
                onmousedown={(e) => e.preventDefault()}
                onpointerdown={(e) => startTextResize(e, hi)}
                onpointermove={onTextResizeMove}
                onpointerup={endTextResize}
                onpointercancel={endTextResize}
              ></button>
            {/each}
          </div>
        {/if}

        <div class="chip dims num" aria-label="Output size">{outSize.w} × {outSize.h}</div>
        <div class="chip zoom" role="group" aria-label="Zoom">
          <button aria-label="Zoom out" title="Zoom out" data-tip-keys={tipKeys(key("zoomOut"))} onclick={() => setZoom(Math.max(0.05, zoom / 1.25))}><Icon name="minus" size={13} /></button>
          <button class="pct num" aria-label="Fit to window" title="Fit to window" data-tip-keys={tipKeys(key("fit"))} onclick={fit}>{zoomLabel}</button>
          <button aria-label="Zoom in" title="Zoom in" data-tip-keys={tipKeys(key("zoomIn"))} onclick={() => setZoom(Math.min(8, zoom * 1.25))}><Icon name="plus" size={13} /></button>
        </div>
        {#if toast}
          {#key toast.t}
            <div class="toast" class:err={toast.kind === "err"} role="status">
              <span class="glyph"><Icon name={toast.kind === "ok" ? "check" : toast.kind === "info" ? "info" : "alert"} size={14} /></span>{toast.text}
              <span class="life" aria-hidden="true"></span>
            </div>
          {/key}
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  /* Vellum's Horizon workspace: ink under one faint overhead light, the 44px top bar above a
     grouped left tool rail and right-hand context strip + stage well, so the screenshot reads
     as the lit object. Static paint. */
  .win {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--ground-light), var(--bg-canvas);
  }
  .top {
    height: 44px;
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--s-3);
    padding-left: 14px;
    border-bottom: 1px solid var(--border-subtle);
  }
  .where {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    flex: 1 1 0;
    white-space: nowrap;
    overflow: hidden;
  }
  .where > :not(:global(.mark)) {
    text-box: trim-both cap alphabetic;
  }
  .where :global(.mark) {
    flex: none;
    margin-right: 1px;
  }
  /* The page's one title. */
  .title {
    margin: 0;
    color: var(--text);
    font: 600 var(--t-md) / 1 var(--face-ui);
    letter-spacing: -0.012em;
  }
  /* The capture being edited: the same line, a step back. */
  .part {
    min-width: 0;
    overflow: clip;
    overflow-clip-margin: 4px;
    text-overflow: ellipsis;
    color: var(--text-2);
    font: 500 var(--t-sm) / 1 var(--face-ui);
    letter-spacing: -0.005em;
  }
  .part::before {
    content: "/" / "";
    margin-right: 9px;
    color: var(--text-4);
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
    justify-content: flex-end;
  }
  .act-group {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .sep {
    width: 1px;
    height: 16px;
    background: var(--border);
    margin: 0 3px;
    flex: none;
  }
  /* 12px after the actions and 4px before the caption buttons, as in Settings' top bar. */
  .divider {
    width: 1px;
    height: 16px;
    margin: 0 -8px 0 0;
    background: var(--border);
    flex: none;
  }
  @media (max-width: 960px) {
    .actions .btn.lbl {
      width: 28px;
      padding: 0;
      justify-content: center;
    }
    .actions .btn.lbl span {
      display: none;
    }
  }
  .wc {
    display: flex;
    align-self: stretch;
    flex: none;
  }
  .wc button {
    appearance: none;
    border: 0;
    background: transparent;
    color: var(--text-2);
    width: 46px;
    height: 100%;
    display: grid;
    place-items: center;
    transition:
      background var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std);
  }
  .wc button :global(svg) {
    width: 10px;
    height: 10px;
  }
  .wc button:hover {
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  .wc .close:hover {
    background: #c42b1c;
    color: #fff;
  }
  .wc button:focus-visible {
    outline-offset: -2px;
    border-radius: 0;
  }

  /* ---------- workspace: grouped left tool rail + right context strip & stage ---------- */
  .workspace {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .rail {
    width: 88px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 11px;
    padding: 10px 8px 12px;
    background: var(--bg-rail);
    border-right: 1px solid var(--border-subtle);
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .rail-sec {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .rail-head {
    padding: 0 3px;
    color: var(--text-4);
    font: 600 10px / 1 var(--face-ui);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  /* Each tool category sits in Vellum's recessed well; the active tool is its raised thumb. */
  .rail-well {
    padding: 2px;
    border-radius: var(--r-md);
    background: var(--bg-well);
    border: 1px solid var(--border);
  }
  .rail-well.grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 2px;
  }
  .rail-well.single {
    display: grid;
  }
  .tool {
    appearance: none;
    border: 0;
    width: 100%;
    height: 30px;
    padding: 0;
    display: grid;
    place-items: center;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    position: relative;
    transition:
      background var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std),
      transform var(--dur-fast) var(--ease-out);
  }
  .tool.wide {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 28px;
    padding: 0 6px;
    font: 550 var(--t-xs) / 1 var(--face-ui);
    letter-spacing: -0.005em;
  }
  .tool :global(svg) {
    width: 16px;
    height: 16px;
    flex: none;
  }
  .tool.wide :global(svg) {
    width: 14px;
    height: 14px;
  }
  .tool:hover {
    background: rgb(255 255 255 / 0.055);
    color: var(--text);
  }
  .tool:active {
    transform: scale(0.95);
  }
  /* The current tool is pearl, never the main colour: it is a choice, not something live. */
  .tool.on {
    color: var(--text);
    background: var(--bg-raised);
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.11),
      var(--bevel-top),
      0 1px 1px rgb(0 0 0 / 0.45);
  }

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .context {
    height: 40px;
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--s-2);
    padding: 0 14px;
    border-bottom: 1px solid var(--border-subtle);
    min-width: 0;
    overflow: hidden;
  }
  .ctx-tag {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 8px 0 7px;
    border-radius: var(--r-sm);
    background: rgb(255 255 255 / 0.04);
    box-shadow: inset 0 0 0 1px var(--border-subtle);
    color: var(--text-2);
    font: 550 var(--t-xs) / 1 var(--face-ui);
    white-space: nowrap;
    flex: none;
  }
  .ctx-tag.sel-tag {
    color: var(--text);
    background: rgb(255 255 255 / 0.065);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .hint {
    color: var(--text-3);
    font-size: var(--t-xs);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .tip-inline {
    margin-left: 4px;
  }
  .dims {
    color: var(--text-2);
    font-size: var(--t-sm);
    flex: none;
  }
  .grow {
    flex: 1;
    min-width: 4px;
  }
  .swatches {
    display: flex;
    gap: 4px;
    flex: none;
  }
  .sw {
    appearance: none;
    width: 22px;
    height: 22px;
    /* A soft rectangle, not a dot (Vellum's Shape Rule); the ring below follows the shape. */
    border-radius: var(--r-soft);
    border: 0;
    padding: 0;
    cursor: pointer;
    background: var(--c);
    /* The rim keeps the near-black ink visible on the dark bar (3:1 against it). */
    box-shadow:
      inset 0 0 0 1px rgb(244 244 246 / 0.34),
      0 1px 2px rgba(0, 0, 0, 0.5);
    position: relative;
    transition: transform var(--dur-panel) var(--ease-tactile);
  }
  .sw:hover {
    transform: scale(1.1);
  }
  /* No background: an empty well, struck through. */
  .sw.none {
    background:
      linear-gradient(to top right, transparent calc(50% - 0.75px), rgb(244 244 246 / 0.5) calc(50% - 0.75px) calc(50% + 0.75px), transparent calc(50% + 0.75px)),
      var(--bg-well);
  }
  /* The chosen ink: a pearl ring, no glow (the Pearl Rule). */
  .sw.on {
    box-shadow:
      0 0 0 2px var(--bg-canvas),
      0 0 0 3.5px var(--text);
  }
  /* Size presets in Vellum's recessed well, matching the tool rail and Segmented. */
  .sizes {
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    border-radius: var(--r-md);
    background: var(--bg-well);
    border: 1px solid var(--border);
    flex: none;
  }
  .size {
    appearance: none;
    border: 0;
    width: 28px;
    height: 24px;
    border-radius: var(--r-sm);
    background: transparent;
    display: grid;
    place-items: center;
    cursor: pointer;
    color: var(--text-3);
    transition:
      background var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std);
  }
  .size i {
    display: block;
    width: 14px;
    border-radius: 3px;
    background: currentColor;
  }
  .size:hover {
    background: rgb(255 255 255 / 0.05);
    color: var(--text);
  }
  /* Chosen sizes and toggles: the raised thumb of a segmented control, pearl-neutral. */
  .size.on,
  .toggle.on {
    color: var(--text);
    background: var(--bg-raised);
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.1),
      var(--bevel-top),
      0 1px 1px rgb(0 0 0 / 0.4);
  }
  .toggle .tick {
    display: inline-flex;
    color: var(--text);
  }
  .toggle .tick.off {
    visibility: hidden;
  }
  /* Next colour-coded step preview: round badge matches the step annotation drawn on canvas. */
  .step-next {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-3);
    font: 500 var(--t-xs) / 1 var(--face-ui);
    white-space: nowrap;
    flex: none;
  }
  .step-dot {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--c);
    color: var(--on);
    font: 700 11px / 1 var(--face-ui);
    box-shadow:
      inset 0 0 0 1.25px rgb(255 255 255 / 0.85),
      0 1px 2px rgb(0 0 0 / 0.45);
  }
  .key.mini {
    height: 18px;
    min-width: 0;
    padding: 0 5px 1px;
    font-size: 10px;
    border-radius: 5px;
    margin-left: 4px;
  }
  /* On the pearl Crop button the key reads as ink on pearl. */
  .key.mini.on {
    background: rgb(9 9 11 / 0.1);
    border-color: rgb(9 9 11 / 0.22);
    box-shadow: none;
    color: var(--text-inv);
  }

  .stage {
    flex: 1;
    position: relative;
    overflow: hidden;
    background: var(--stage);
  }
  canvas {
    position: absolute;
    inset: 0;
    display: block;
    touch-action: none;
  }
  .text-wrap {
    position: absolute;
    z-index: 3;
    outline: 1px dashed rgb(255 255 255 / 0.92);
    outline-offset: 0;
    box-shadow: 0 0 0 1px rgb(9 9 11 / 0.72);
    border-radius: 3px;
  }
  .text-edit {
    display: block;
    width: 100%;
    height: 100%;
    margin: 0;
    border: 0;
    background: transparent;
    color: var(--c);
    resize: none;
    overflow: hidden;
    white-space: pre;
    caret-color: var(--c);
  }
  .text-edit.wrap {
    white-space: pre-wrap;
    overflow-wrap: break-word;
    word-break: break-word;
  }
  /* A label: the text takes the colour the exported label will have, so white or mint ink stays
     readable while typing. */
  .text-edit.bg {
    background: var(--c);
    color: var(--on);
    caret-color: var(--on);
  }
  /* Live text-box resize handles: identical pearl + ink keyline soft rectangles as paintSelection. */
  .text-handle {
    position: absolute;
    width: 9px;
    height: 9px;
    padding: 0;
    margin: -4.5px 0 0 -4.5px;
    border-radius: 2.5px;
    background: #ffffff;
    border: 1.5px solid #09090b;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.4);
    touch-action: none;
    z-index: 4;
  }
  .text-handle:hover {
    transform: scale(1.15);
  }
  /* Floating chips sit over the screenshot, so they stay opaque menu panels with a firm rim:
     a translucent fill would vanish on a bright capture. */
  .chip {
    position: absolute;
    bottom: 14px;
    height: 28px;
    display: flex;
    align-items: center;
    border-radius: var(--r-md);
    background: var(--bg-menu);
    border: 1px solid rgb(255 255 255 / 0.12);
    box-shadow:
      var(--bevel-top),
      var(--shadow-menu);
    color: var(--text-2);
    font-size: var(--t-xs);
  }
  .chip.dims {
    left: 14px;
    padding: 0 12px;
  }
  .chip.zoom {
    right: 14px;
    padding: 0 3px;
  }
  .chip.zoom button {
    appearance: none;
    border: 0;
    background: transparent;
    color: var(--text-2);
    height: 22px;
    min-width: 22px;
    border-radius: var(--r-sm);
    display: grid;
    place-items: center;
    cursor: pointer;
    font: 550 var(--t-xs) / 1 var(--face-ui);
    transition:
      background var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std);
  }
  .chip.zoom .pct {
    min-width: 46px;
  }
  .chip.zoom button:hover {
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  /* Vellum's toast: a bare glyph (white check, rose alert) and the line, on a menu panel. */
  .toast {
    position: absolute;
    left: 50%;
    bottom: 18px;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 9px 14px 9px 12px;
    border-radius: 10px;
    background: var(--bg-menu);
    border: 1px solid rgb(255 255 255 / 0.11);
    box-shadow:
      var(--bevel-top),
      var(--shadow-menu);
    font-size: 12.5px;
    animation: toast-in 220ms var(--ease-out) backwards;
  }
  .toast .glyph {
    display: grid;
    color: var(--ok);
  }
  .toast.err .glyph {
    color: var(--danger);
  }
  /* A hairline along the foot runs down for as long as the toast stays (flash()'s 1.8 s): one
     transform, and it stops with the toast. */
  .life {
    position: absolute;
    left: 10px;
    right: 10px;
    bottom: 0;
    height: 1px;
    background: rgb(255 255 255 / 0.22);
    transform-origin: left;
    animation: life 1800ms linear both;
  }
  .toast.err .life {
    background: rgb(var(--danger-rgb) / 0.5);
  }
  :global(:root.calm) .life {
    display: none;
  }
  @keyframes life {
    to {
      transform: scaleX(0);
    }
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translate(-50%, 10px) scale(0.97);
    }
  }
</style>
