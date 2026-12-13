// Every shortcut ScreenCut has, in three places: anywhere in Windows (registered hotkeys), while
// capturing (the native overlay) and in the editor. Names match the Rust side (hotkey.rs): Ctrl,
// Alt, Shift, Win, then the key ("Ctrl+Shift+4", "Space", "[").

import type { Settings } from "./api";

export type Scope = "global" | "capture" | "editor";
export type KeyDef = { id: string; label: string; help?: string };

/** Anywhere in Windows. Ids are settings.hotkeys keys. */
export const GLOBAL: KeyDef[] = [
  { id: "capture", label: "Capture area or window", help: "Drag a region, or click the window under the pointer." },
  { id: "screen", label: "Capture screen", help: "The monitor the pointer is on, straight to the thumbnail." },
  { id: "window", label: "Capture active window", help: "The window in front, with its rounded corners." },
  { id: "allScreens", label: "Capture all screens", help: "Every monitor as one image." },
  { id: "repeat", label: "Capture last area again", help: "The same region as last time, for before-and-after shots." },
  { id: "text", label: "Copy text from screen", help: "Draw over any text; the words go to the clipboard." },
  { id: "timer", label: "Capture with self-timer", help: "Counts down, then freezes the screen so you can pick an area, with menus still open. Press again to cancel." },
  { id: "record", label: "Record screen", help: "Pick an area to record. Press again to stop." },
  { id: "last", label: "Show last capture", help: "Brings the latest thumbnail back after it has gone." },
  { id: "history", label: "Open History", help: "Every capture from the last days." },
];

/** While the capture overlay is up. Ids are settings.keys keys. */
export const CAPTURE: KeyDef[] = [
  { id: "capture.screen", label: "Whole screen", help: "Takes the monitor under the pointer. While dragging, it moves the selection instead." },
  { id: "capture.window", label: "Highlighted window", help: "Or the area you have drawn." },
  { id: "capture.magnifier", label: "Magnifier on or off" },
  { id: "capture.colour", label: "Copy the colour under the pointer", help: "As a hex code." },
  { id: "capture.text", label: "Switch to copy text" },
  { id: "capture.pin", label: "Switch to pin to screen" },
];

export const EDITOR: { title: string; keys: KeyDef[] }[] = [
  {
    title: "Tools",
    keys: [
      { id: "editor.select", label: "Select and move" },
      { id: "editor.arrow", label: "Arrow" },
      { id: "editor.line", label: "Line" },
      { id: "editor.rect", label: "Rectangle" },
      { id: "editor.ellipse", label: "Ellipse" },
      { id: "editor.text", label: "Text" },
      { id: "editor.step", label: "Numbered step" },
      { id: "editor.highlight", label: "Highlighter" },
      { id: "editor.pen", label: "Pen" },
      { id: "editor.spotlight", label: "Spotlight" },
      { id: "editor.redact", label: "Redact" },
      { id: "editor.crop", label: "Crop" },
      { id: "editor.background", label: "Background" },
    ],
  },
  {
    title: "Editing",
    keys: [
      { id: "editor.undo", label: "Undo" },
      { id: "editor.redo", label: "Redo" },
      { id: "editor.duplicate", label: "Duplicate" },
      { id: "editor.smaller", label: "Smaller size" },
      { id: "editor.larger", label: "Larger size" },
      { id: "editor.autoRedact", label: "Find private details", help: "Redacts emails, phone numbers, card numbers, keys and IP addresses." },
    ],
  },
  {
    title: "Output",
    keys: [
      { id: "editor.copy", label: "Copy" },
      { id: "editor.save", label: "Save to folder" },
      { id: "editor.pin", label: "Pin to screen" },
      { id: "editor.copyText", label: "Copy text" },
      { id: "editor.done", label: "Done" },
    ],
  },
  {
    title: "View",
    keys: [
      { id: "editor.fit", label: "Fit to window" },
      { id: "editor.actual", label: "Actual size" },
      { id: "editor.zoomIn", label: "Zoom in" },
      { id: "editor.zoomOut", label: "Zoom out" },
      { id: "editor.compare", label: "Before and after", help: "Compare the original capture with your edits." },
    ],
  },
];

/** Keys that do one fixed thing and cannot be taken. */
export const FIXED: Record<"capture" | "editor", { keys: string[]; label: string }[]> = {
  capture: [
    { keys: ["Esc"], label: "Cancel" },
    { keys: ["Left", "Right", "Up", "Down"], label: "Move the pointer a pixel (Shift for 10)" },
  ],
  editor: [
    { keys: ["Esc"], label: "Deselect, then close" },
    { keys: ["Delete", "Backspace"], label: "Delete the selected annotation" },
    { keys: ["Left", "Right", "Up", "Down"], label: "Nudge it (Shift for 10 px)" },
    { keys: ["1", "2", "3", "4", "5", "6", "7"], label: "Inks" },
    { keys: ["Space"], label: "Hold to pan" },
  ],
};

const ALL_LOCAL: KeyDef[] = [...CAPTURE, ...EDITOR.flatMap((g) => g.keys)];

export function labelOf(id: string): string {
  return [...GLOBAL, ...ALL_LOCAL].find((k) => k.id === id)?.label ?? id;
}

// ---- names, as hotkey.rs writes them ----

const NAMED: Record<number, string> = {
  0x2c: "PrintScreen",
  0x20: "Space",
  0x0d: "Enter",
  0x09: "Tab",
  0x08: "Backspace",
  0x2d: "Insert",
  0x2e: "Delete",
  0x24: "Home",
  0x23: "End",
  0x21: "PageUp",
  0x22: "PageDown",
  0x25: "Left",
  0x26: "Up",
  0x27: "Right",
  0x28: "Down",
  0x13: "Pause",
  0x91: "ScrollLock",
  0xc0: "`",
  0xbd: "-",
  0xbb: "=",
  0xdb: "[",
  0xdd: "]",
  0xdc: "\\",
  0xba: ";",
  0xde: "'",
  0xbc: ",",
  0xbe: ".",
  0xbf: "/",
  // The number pad's + and - act as = and - (zoom in and out work from either).
  0x6b: "=",
  0x6d: "-",
};

export function vkName(vk: number): string | null {
  if (NAMED[vk]) return NAMED[vk];
  if ((vk >= 0x30 && vk <= 0x39) || (vk >= 0x41 && vk <= 0x5a)) return String.fromCharCode(vk);
  if (vk >= 0x70 && vk <= 0x87) return `F${vk - 0x6f}`;
  if (vk >= 0x60 && vk <= 0x69) return `Num${vk - 0x60}`;
  return null;
}

const MOD_KEYS = new Set(["Control", "Alt", "Shift", "Meta", "AltGraph", "OS"]);

/** The shortcut a key press makes, or null for a lone modifier or a key with no name. */
export function comboOf(e: KeyboardEvent): string | null {
  if (MOD_KEYS.has(e.key)) return null;
  const k = vkName(e.keyCode);
  if (!k) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Win");
  parts.push(k);
  return parts.join("+");
}

/** A stored shortcut in canonical order and case, for comparing. */
export function norm(s: string | undefined): string {
  if (!s) return "";
  const parts = s.split("+").map((p) => p.trim()).filter(Boolean);
  const mods = { Ctrl: false, Alt: false, Shift: false, Win: false };
  let key = "";
  for (const p of parts) {
    const l = p.toLowerCase();
    if (l === "ctrl" || l === "control") mods.Ctrl = true;
    else if (l === "alt") mods.Alt = true;
    else if (l === "shift") mods.Shift = true;
    else if (l === "win" || l === "meta" || l === "super") mods.Win = true;
    else key = p.length === 1 ? p.toUpperCase() : p;
  }
  if (!key) return "";
  return [...(Object.keys(mods) as (keyof typeof mods)[]).filter((m) => mods[m]), key].join("+");
}

/** True when the key press is this stored shortcut. */
export function matches(e: KeyboardEvent, combo: string | undefined): boolean {
  if (!combo) return false;
  const c = comboOf(e);
  return c !== null && c === norm(combo);
}

/** Keycaps for display: "Ctrl+Shift+PrintScreen" -> ["Ctrl", "Shift", "PrtScn"]. */
export function caps(s: string | undefined): string[] {
  if (!s) return [];
  return norm(s)
    .split("+")
    .map((k) => ({ PrintScreen: "PrtScn", Delete: "Del", Escape: "Esc", Left: "←", Right: "→", Up: "↑", Down: "↓", Backspace: "Bksp", PageUp: "PgUp", PageDown: "PgDn" })[k] ?? k);
}

/** A tooltip's key line ("Ctrl+Shift+C"), or undefined when the key is unset. */
export function tipKeys(s: string | undefined): string | undefined {
  return s ? norm(s) : undefined;
}

// ---- clashes ----

const fixedSet = (scope: "capture" | "editor") => new Set(FIXED[scope].flatMap((f) => f.keys.map((k) => (k === "Esc" ? "Escape" : k))));
/** Keys the editor's web view (WebView2) takes before the page sees them; measured 2026-12-02.
 *  The I and J pair are its developer-tools keys, kept here with C on the same grounds. */
const WEBVIEW_KEEPS = new Set(["Ctrl+Shift+C", "Ctrl+Shift+E", "Ctrl+Shift+I", "Ctrl+Shift+J", "Ctrl+G"]);

/** What is wrong with each shortcut, by id ("" or missing when it is fine). A key inside
 *  ScreenCut clashes with another key in the same place, with a fixed key there, or with a
 *  global shortcut (Windows hands that one to ScreenCut first, so the local key would never
 *  arrive). Global shortcuts clash with each other; Windows' own refusals come from the native
 *  report instead. */
export function clashes(s: Settings): Record<string, string> {
  const out: Record<string, string> = {};
  const globalBy = new Map<string, string>();
  for (const g of GLOBAL) {
    const c = norm(s.hotkeys[g.id]);
    if (!c) continue;
    const other = globalBy.get(c);
    if (other) {
      out[g.id] = `Also set for “${labelOf(other)}”.`;
      out[other] ??= `Also set for “${labelOf(g.id)}”.`;
    } else globalBy.set(c, g.id);
  }
  for (const scope of ["capture", "editor"] as const) {
    const defs = scope === "capture" ? CAPTURE : EDITOR.flatMap((g) => g.keys);
    const fixed = fixedSet(scope);
    const seen = new Map<string, string>();
    for (const d of defs) {
      const c = norm(s.keys[d.id]);
      if (!c) continue;
      const g = globalBy.get(c);
      if (fixed.has(c)) out[d.id] = `${caps(c).join("+")} is fixed here.`;
      else if (scope === "editor" && WEBVIEW_KEEPS.has(c)) out[d.id] = `Windows keeps ${caps(c).join("+")} in the editor. Pick another.`;
      else if (g) out[d.id] = `Taken by the global shortcut “${labelOf(g)}”.`;
      else if (seen.has(c)) {
        const other = seen.get(c)!;
        out[d.id] = `Also set for “${labelOf(other)}”.`;
        out[other] ??= `Also set for “${labelOf(d.id)}”.`;
      } else seen.set(c, d.id);
    }
  }
  return out;
}
