import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Settings = {
  /** Global shortcuts, by action name ("" when unset). */
  hotkeys: Record<string, string>;
  /** Keys inside ScreenCut: "capture.*" while capturing, "editor.*" in the editor. */
  keys: Record<string, string>;
  copyToClipboard: boolean;
  saveToFolder: boolean;
  keepOriginal: boolean;
  folder: string;
  format: "png" | "jpg";
  jpgQuality: number;
  namePattern: string;
  showThumbnail: boolean;
  corner: "left" | "right";
  dismissSecs: number;
  closeAfterDrop: boolean;
  magnifier: boolean;
  captureSound: boolean;
  timerSecs: number;
  historyDays: number;
  recordFormat: "mp4" | "gif";
  recordFps: number;
  recordCursor: boolean;
  recordClicks: boolean;
  recordAudio: boolean;
  recordFolder: string;
  motion: "system" | "full" | "reduced";
};

export type OcrWord = { text: string; x: number; y: number; w: number; h: number };
export type OcrLine = { text: string; words: OcrWord[] };

export type HistoryEntry = {
  id: number;
  name: string;
  w: number;
  h: number;
  ext: string;
  video: boolean;
  durationMs: number;
  edited: boolean;
  saved: boolean;
};
export type HistoryAct = "show" | "edit" | "play" | "copy" | "pin" | "text" | "reveal" | "delete";

export type HotkeyState = { keys: string; ok: boolean; error: string | null };
export type HotkeyReport = { hotkeys: Record<string, HotkeyState>; printScreenTaken: boolean };

export type CaptureInfo = {
  id: number;
  name: string;
  width: number;
  height: number;
  doc: string | null;
  edited: boolean;
  saved: string | null;
};

export interface UpdateAvailable {
  version: string;
  current: string;
  notes: string | null;
}

export interface UpdateStatus {
  current: string;
  available: UpdateAvailable | null;
  checkedMs: number | null;
  error: string | null;
  checking: boolean;
  installing: boolean;
  justUpdated: string | null;
  portable: boolean;
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (s: Settings) => invoke<HotkeyReport>("set_settings", { s }),
  hotkeyReport: () => invoke<HotkeyReport>("hotkey_report"),
  recordHotkey: () => invoke<void>("record_hotkey"),
  cancelRecord: () => invoke<void>("cancel_record"),
  finishRecord: (k: { ctrl: boolean; alt: boolean; shift: boolean; win: boolean; vk: number }) => invoke<void>("finish_record", k),
  startCapture: () => invoke<void>("start_capture"),
  openKeyboardSettings: () => invoke<void>("open_keyboard_settings"),
  openReleases: () => invoke<void>("open_releases"),
  openFolder: (path: string) => invoke<void>("open_folder", { path }),
  defaultFolder: () => invoke<string>("default_folder"),
  windowReady: () => invoke<void>("window_ready"),
  appStats: () => invoke<{ workingSetMb: number; privateMb: number }>("app_stats"),

  captureInfo: (id: number) => invoke<CaptureInfo>("capture_info", { id }),
  capturePng: (id: number, which: "original" | "current") => invoke<ArrayBuffer>("capture_png", { id, which }),
  setDoc: (id: number, doc: string) => invoke<void>("set_doc", { id, doc }),
  applyEdit: (id: number, png: Uint8Array) => invoke<void>("apply_edit", png, { headers: { "x-capture": String(id) } }),
  copyCapture: (id: number) => invoke<void>("copy_capture", { id }),
  saveCapture: (id: number) => invoke<string>("save_capture", { id }),
  revealCapture: (id: number) => invoke<void>("reveal_capture", { id }),
  editorReady: (id: number) => invoke<void>("editor_ready", { id }),
  editorClose: () => invoke<void>("editor_close"),
  openSettings: (section?: string) => invoke<void>("open_settings", { section: section ?? null }),

  defaultSettings: () => invoke<Settings>("default_settings"),
  /** `second`: a reading at the image's own size, which redaction adds to the first. */
  ocrLines: (id: number, second = false) => invoke<OcrLine[]>("ocr_lines", { id, second }),
  copyText: (text: string) => invoke<boolean>("copy_text", { text }),
  pinCapture: (id: number) => invoke<void>("pin_capture", { id }),
  chooseFolder: (current: string) => invoke<string | null>("choose_folder", { current }),
  openHistory: () => invoke<void>("open_history"),
  historyList: () => invoke<HistoryEntry[]>("history_list"),
  historyThumb: (id: number) => invoke<ArrayBuffer>("history_thumb", { id }),
  historyAct: (id: number, what: HistoryAct) => invoke<void>("history_act", { id, what }),
  historyClear: () => invoke<void>("history_clear"),

  updateStatus: () => invoke<UpdateStatus>("update_status"),
  updateCheck: () => invoke<UpdateStatus>("update_check"),
  updateDownload: () => invoke<void>("update_download"),
  updateApply: () => invoke<void>("update_apply"),
};

export function on<T>(event: string, f: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(event, (e) => f(e.payload));
}

/** "Ctrl+Shift+PrintScreen" -> ["Ctrl", "Shift", "PrtScn"] for keycaps. */
export function keycaps(s: string): string[] {
  if (!s) return [];
  return s.split("+").map((k) => (k === "PrintScreen" ? "PrtScn" : k));
}
