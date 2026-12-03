<script lang="ts" module>
  // One field records at a time: starting another cancels the first.
  let stopActive: (() => void) | null = null;
</script>

<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { api, on } from "../lib/api";
  import { caps, comboOf } from "../lib/keymap";
  import Keys from "./Keys.svelte";
  import Icon from "./Icon.svelte";

  // `local` records a key used inside ScreenCut (while capturing, in the editor): the page reads
  // it, and a single key with no modifier is allowed. Otherwise the native recorder takes a
  // global shortcut, which needs a modifier or a function key.
  let {
    keys,
    label,
    onchange,
    error = "",
    local = false,
  }: { keys: string; label: string; onchange: (k: string) => void; error?: string; local?: boolean } = $props();
  let capturing = $state(false);
  let unlisten: (() => void) | null = null;
  let changeBtn = $state<HTMLButtonElement>();
  let cancelBtn = $state<HTMLButtonElement>();

  async function begin() {
    stopActive?.();
    capturing = true;
    stopActive = cancel;
    // Focus moves to Cancel while recording, and back to Change after.
    tick().then(() => cancelBtn?.focus());
    if (local) return;
    unlisten = await on<string | null>("screencut://recorded", (k) => {
      stop();
      if (k) onchange(k);
    });
    await api.recordHotkey();
  }
  function stop() {
    capturing = false;
    if (stopActive === cancel) stopActive = null;
    unlisten?.();
    unlisten = null;
    tick().then(() => changeBtn?.focus());
  }
  async function cancel() {
    if (!capturing) return;
    if (!local) await api.cancelRecord();
    stop();
  }
  // Global: the recorder's keyboard hook normally swallows every key before the page sees it, so
  // a key that reaches the page means the hook missed it and the page finishes the recording.
  // Local: the page is the recorder.
  function onKey(e: KeyboardEvent) {
    if (!capturing || e.repeat) return;
    e.preventDefault();
    e.stopPropagation();
    if (["Control", "Alt", "Shift", "Meta", "AltGraph"].includes(e.key)) return;
    const mods = e.ctrlKey || e.altKey || e.shiftKey || e.metaKey;
    if (e.key === "Escape" && !mods) {
      cancel();
      return;
    }
    if (local) {
      const c = comboOf(e);
      if (!c) return;
      stop();
      onchange(c);
      return;
    }
    api.finishRecord({ ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey, win: e.metaKey, vk: e.keyCode });
  }
  onDestroy(() => {
    if (capturing) cancel();
  });
</script>

<svelte:window onkeydown={onKey} />

<div class="field">
  {#if capturing}
    <!-- Vellum's receptor: empty keycaps waiting for keys, inside a lit well. -->
    <span class="receptor" aria-live="polite">
      <span class="ghosts" aria-hidden="true"><i></i>{#if !local}<i></i><i></i>{/if}</span>
      <span class="ask">{local ? "Press a key" : "Press the new shortcut"}</span>
    </span>
    <button class="btn sm quiet" bind:this={cancelBtn} onclick={cancel}>Cancel</button>
  {:else}
    {#if keys}<Keys keys={caps(keys)} size="sm" />{:else}<span class="unset"><Icon name="keyboard" size={15} />Not set</span>{/if}
    <button class="btn sm" bind:this={changeBtn} onclick={begin} aria-label="Change shortcut for {label}">Change</button>
    <!-- Clear keeps its place when there is nothing to clear, so every Change lines up down the list. -->
    <button class="btn sm quiet" class:gone={!keys} disabled={!keys} onclick={() => onchange("")} aria-label="Clear shortcut for {label}">Clear</button>
  {/if}
</div>
{#if error}<div class="conflict" role="alert"><Icon name="alert" size={13} />{error}</div>{/if}

<style>
  .field {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    justify-content: flex-end;
  }
  .gone {
    visibility: hidden;
  }
  .receptor {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    height: 32px;
    padding: 0 12px 0 6px;
    border-radius: var(--r-md);
    /* Recording is live, so it takes the main colour: a wash, a firm rim and a crisp ring, no haze. */
    background: var(--live-wash);
    box-shadow:
      inset 0 0 0 1px rgb(var(--live-rgb) / 0.75),
      0 0 0 3px rgb(var(--live-rgb) / 0.14);
    color: var(--live-pale);
    font: 500 var(--t-sm) / 1 var(--face-ui);
    animation: arrive 320ms var(--ease-out) backwards;
  }
  .ghosts {
    display: inline-flex;
    gap: 3px;
  }
  .ghosts i {
    width: 18px;
    height: 20px;
    border-radius: 5px;
    border: 1px dashed rgb(var(--live-2-rgb) / 0.7);
    background: rgb(var(--live-rgb) / 0.08);
    animation: wait 1500ms var(--ease-in-out) infinite;
  }
  .ghosts i:nth-child(2) {
    width: 24px;
    animation-delay: 180ms;
  }
  .ghosts i:nth-child(3) {
    animation-delay: 360ms;
  }
  @keyframes wait {
    0%,
    100% {
      opacity: 0.35;
    }
    40% {
      opacity: 1;
    }
  }
  @keyframes arrive {
    from {
      opacity: 0;
      transform: scale(0.96);
    }
  }
  :global(:root.calm) .ghosts i {
    animation-duration: 1800ms !important;
    animation-delay: 0ms !important;
  }
  .unset {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-3);
    font-size: var(--t-sm);
  }
  .conflict {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
    color: var(--danger);
    font-size: var(--t-sm);
    margin-top: 6px;
  }
</style>
