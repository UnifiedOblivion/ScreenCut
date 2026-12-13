import type { IconName } from "../lib/icons";
import { GLOBAL, CAPTURE, EDITOR } from "../lib/keymap";

/** Settings' sections, in the order the sub-nav shows them (Vellum's settings-index). */
export type SectionId = "capturing" | "after" | "recording" | "shortcuts" | "history" | "general";
export const SECTIONS: { id: SectionId; label: string; icon: IconName; lede: string }[] = [
  { id: "capturing", label: "Capturing", icon: "capture", lede: "What you see and hear while you capture." },
  { id: "after", label: "After a capture", icon: "image", lede: "Where a capture goes, the file it is saved as and the thumbnail." },
  { id: "recording", label: "Recording", icon: "record", lede: "Screen recordings, as MP4 video or GIF." },
  { id: "shortcuts", label: "Shortcuts", icon: "keyboard", lede: "Every key ScreenCut uses. Change any of them." },
  { id: "history", label: "History", icon: "history", lede: "Captures and recordings stay here after their thumbnail has gone." },
  { id: "general", label: "General", icon: "gear", lede: "Startup, motion, updates and this app." },
];

/** One setting, for "Find a setting". `label` is the row's own label on the page, word for word:
 *  that is how the row is found and pointed at once its section shows. `words` are other things
 *  someone might type for it. */
export type SettingRef = { label: string; section: SectionId; words: string };
export const SETTINGS: SettingRef[] = [
  { label: "Magnifier", section: "capturing", words: "loupe zoom pixel colour color" },
  { label: "Capture sound", section: "capturing", words: "shutter click audio mute" },
  { label: "Self-timer", section: "capturing", words: "delay countdown seconds timer" },

  { label: "Copy to the clipboard", section: "after", words: "paste clipboard" },
  { label: "Save to a folder", section: "after", words: "folder directory location pictures" },
  { label: "Keep original when edited", section: "after", words: "original before after copy edited backup separate" },
  { label: "File format", section: "after", words: "png jpg jpeg quality compression" },
  { label: "File name", section: "after", words: "name pattern date time size rename" },
  { label: "Show the thumbnail", section: "after", words: "preview card overlay" },
  { label: "Thumbnail corner", section: "after", words: "left right position" },
  { label: "Thumbnail stays for", section: "after", words: "dismiss timeout seconds" },
  { label: "Close after dropping", section: "after", words: "drag drop" },

  { label: "Format", section: "recording", words: "mp4 gif video recording" },
  { label: "Frame rate", section: "recording", words: "fps 30 60 smooth" },
  { label: "Show the pointer", section: "recording", words: "cursor mouse" },
  { label: "Show clicks", section: "recording", words: "click ring highlight mouse" },
  { label: "Record system sound", section: "recording", words: "audio loopback speakers sound" },
  { label: "Save recordings to", section: "recording", words: "folder videos location" },

  ...GLOBAL.map((g) => ({ label: g.label, section: "shortcuts" as const, words: "shortcut hotkey global key " + (g.help ?? "") })),
  ...CAPTURE.map((g) => ({ label: g.label, section: "shortcuts" as const, words: "shortcut key capturing overlay" })),
  ...EDITOR.flatMap((grp) => grp.keys.map((g) => ({ label: g.label, section: "shortcuts" as const, words: "shortcut key editor " + grp.title + " " + (g.help ?? "") }))),

  { label: "Keep captures for", section: "history", words: "days week month delete cleanup retention" },
  { label: "Browse History", section: "history", words: "open past captures recordings" },
  { label: "Clear History", section: "history", words: "delete remove all" },

  { label: "Start with Windows", section: "general", words: "startup login boot autostart" },
  { label: "Motion", section: "general", words: "animation reduced accessibility" },
  { label: "About", section: "general", words: "version memory ram" },
  { label: "Updates", section: "general", words: "update check version upgrade release download install" },
];

/** How well `text` matches every word of `query` (0 when one is missing): a word at the start
 *  scores most, then at a word's start, then anywhere. */
export function match(text: string, query: string): number {
  const hay = text.toLowerCase();
  let score = 0;
  for (const term of query.toLowerCase().split(/\s+/).filter(Boolean)) {
    const i = hay.indexOf(term);
    if (i < 0) return 0;
    score += i === 0 ? 3 : /[\s/(-]/.test(hay[i - 1]) ? 2 : 1;
  }
  return score;
}

/** `text` cut around the first place the query's first word appears, for marking it. */
export function cut(text: string, query: string): [string, string, string] {
  const term = query.trim().split(/\s+/)[0] ?? "";
  const i = term ? text.toLowerCase().indexOf(term.toLowerCase()) : -1;
  return i < 0 ? [text, "", ""] : [text.slice(0, i), text.slice(i, i + term.length), text.slice(i + term.length)];
}
