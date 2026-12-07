<script lang="ts">
  /** Vellum's top bar, 44px over the workspace. It carries the page's only title (the page itself
   *  opens straight on its content), then a quiet second word when the page has a part of its own;
   *  the page's own controls; then the Windows caption buttons. ScreenCut has no rail, so the mark
   *  leads the title. Everything that isn't a control drags the window. */
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { Snippet } from "svelte";
  import { icons } from "../lib/icons";
  import Mark from "./Mark.svelte";
  const win = getCurrentWindow();
  let {
    page,
    part,
    actions,
    onclose,
    closeLabel = "Close",
    closeDesc,
  }: { page: string; part?: string; actions?: Snippet; onclose?: () => void; closeLabel?: string; closeDesc?: string } = $props();
</script>

<header class="bar" data-tauri-drag-region>
  <div class="where mark-host" data-tauri-drag-region>
    <Mark size={20} arrive hover />
    <h1 class="title" data-tauri-drag-region>{page}</h1>
    {#if part}
      <span class="part" data-tauri-drag-region>{part}</span>
    {/if}
  </div>
  <div class="grow" data-tauri-drag-region></div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
  <span class="divider" aria-hidden="true"></span>
  <div class="controls">
    <button aria-label="Minimize" title="Minimize" onclick={() => win.minimize()}>{@html icons.min}</button>
    <button aria-label="Maximize" title="Maximize" onclick={() => win.toggleMaximize()}>{@html icons.max}</button>
    <button aria-label={closeLabel} title={closeLabel} data-tip-desc={closeDesc} class="close" onclick={() => (onclose ? onclose() : win.close())}>{@html icons.close}</button>
  </div>
</header>

<style>
  /* No fill of its own: the bar sits on the window's ink and its one overhead light. */
  .bar {
    position: relative;
    z-index: 3;
    height: 44px;
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    padding-left: 14px;
    border-bottom: 1px solid var(--border-subtle);
  }
  .where {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    white-space: nowrap;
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
  /* A part of the page: the same line, a step back. */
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
  .grow {
    flex: 1;
    align-self: stretch;
    min-width: 8px;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .divider {
    width: 1px;
    height: 16px;
    margin: 0 0 0 4px;
    background: var(--border);
    flex: none;
  }
  .controls {
    display: flex;
    align-self: stretch;
    flex: none;
  }
  .controls button {
    appearance: none;
    border: 0;
    background: transparent;
    color: var(--text-2);
    width: 46px;
    height: 100%;
    display: grid;
    place-items: center;
    cursor: default;
    transition:
      background var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std);
  }
  .controls button :global(svg) {
    width: 10px;
    height: 10px;
  }
  .controls button:hover {
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  .controls .close:hover {
    background: #c42b1c;
    color: #fff;
  }
  .controls button:focus-visible {
    outline-offset: -2px;
    border-radius: 0;
  }
</style>
