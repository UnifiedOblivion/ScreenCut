import { api, on, type UpdateStatus } from "./api";

/** App updates, shared across Settings, History and the editor (modeled on Vellum's update.svelte.ts).
 *
 *  Nothing here polls: update.rs checks GitHub 30 seconds after launch and every six hours,
 *  and emits `screencut://update` to open windows; downloads report progress over
 *  `screencut://update-progress`. */
class Updates {
  status = $state<UpdateStatus | null>(null);
  /** Download progress, 0–100, while installing (null when content length is unknown). */
  percent = $state<number | null>(null);
  /** Last install error message to show inline in Settings › General › Updates. */
  installError = $state<string | null>(null);
  private starting = $state(false);
  private started = false;

  get available() {
    return this.status?.available ?? null;
  }

  get installing() {
    return this.starting || !!this.status?.installing;
  }

  async start() {
    if (this.started) return;
    this.started = true;
    await on<UpdateStatus>("screencut://update", (s) => {
      this.status = s;
      if (!s.installing && !this.starting) this.percent = null;
    });
    await on<{ percent: number | null }>("screencut://update-progress", (p) => {
      this.percent = p.percent;
    });
    const s = await api.updateStatus().catch(() => null);
    if (s) this.status = s;
  }

  async check() {
    this.installError = null;
    try {
      this.status = await api.updateCheck();
    } catch {
      // Failure reason arrives via the `screencut://update` event and displays in Settings › General.
      const s = await api.updateStatus().catch(() => null);
      if (s) this.status = s;
    }
  }

  /** Download and verify the signed installer, then hand over to NSIS to update and restart. */
  async install() {
    if (this.installing) return;
    this.starting = true;
    this.installError = null;
    this.percent = null;
    try {
      await api.updateDownload();
      this.percent = 100;
      await api.updateApply();
    } catch (e) {
      this.percent = null;
      this.installError = String(e);
    } finally {
      this.starting = false;
    }
  }
}

export const updates = new Updates();

/** Human-friendly "checked at" string for Settings › General › Updates. */
export function checkedAt(ms: number): string {
  const diff = Math.max(0, Date.now() - ms);
  if (diff < 60_000) return "just now";
  if (diff < 3_600_000) {
    const mins = Math.round(diff / 60_000);
    return `${mins} ${mins === 1 ? "minute" : "minutes"} ago`;
  }
  return new Date(ms).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
}
