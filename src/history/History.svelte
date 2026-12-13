<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { api, on, type HistoryEntry, type HistoryAct } from "../lib/api";
  import { updates } from "../lib/update.svelte";
  import { applyMotion } from "../lib/motion";
  import TitleBar from "../components/TitleBar.svelte";
  import Icon from "../components/Icon.svelte";
  import Mark from "../components/Mark.svelte";
  import Segmented from "../components/Segmented.svelte";
  import type { IconName } from "../lib/icons";

  // Vellum's History, for pictures: filter chips and a search over a list grouped by day, and an
  // inspector beside it for the one chosen. The list is a grid of small thumbnails, fetched only
  // as they scroll into view; the inspector loads the chosen capture at full size.

  type Kind = "" | "image" | "video";
  let items = $state<HistoryEntry[]>([]);
  let loaded = $state(false);
  let kind = $state<Kind>("");
  let query = $state("");
  let selected = $state<number | null>(null);
  let confirmClear = $state(false);
  let gridEl = $state<HTMLElement>();
  let searchEl = $state<HTMLInputElement>();

  /** Deletes waiting on their Undo: hidden at once, carried out when the toast goes. */
  const hidden = new SvelteSet<number>();
  const waiting = new Map<number, number>();
  let toast = $state<{ text: string; undo?: () => void; t: number } | null>(null);

  const visible = $derived(items.filter((e) => !hidden.has(e.id)));
  const counts = $derived({ all: visible.length, image: visible.filter((e) => !e.video).length, video: visible.filter((e) => e.video).length });
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return visible.filter((e) => (kind === "" || (kind === "video") === e.video) && (!q || e.name.toLowerCase().includes(q)));
  });
  const current = $derived(shown.find((e) => e.id === selected) ?? null);

  // ---- days ----
  const DAY = 86_400_000;
  function dayKey(ms: number) {
    const d = new Date(ms);
    return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  }
  function dayLabel(key: number, today: number) {
    if (key === today) return "Today";
    if (key === today - DAY) return "Yesterday";
    const d = new Date(key);
    if (today - key < 7 * DAY) return d.toLocaleDateString(undefined, { weekday: "long" });
    return d.toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" });
  }
  const days = $derived.by(() => {
    const today = dayKey(Date.now());
    const out: { key: number; label: string; rows: { e: HistoryEntry; i: number }[] }[] = [];
    shown.forEach((e, i) => {
      const k = dayKey(e.id);
      if (out[out.length - 1]?.key !== k) out.push({ key: k, label: dayLabel(k, today), rows: [] });
      out[out.length - 1].rows.push({ e, i });
    });
    return out;
  });
  const clock = (ms: number) => new Date(ms).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
  const fullTime = (ms: number) => new Date(ms).toLocaleString(undefined, { weekday: "long", day: "numeric", month: "long", hour: "numeric", minute: "2-digit" });
  function duration(ms: number) {
    const s = Math.max(1, Math.round(ms / 1000));
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  }

  // ---- thumbnails: fetched as they come into view, LRU-capped to bound decoded image RAM ----
  const MAX_THUMBS = 64;
  const thumbs = $state<Record<number, string>>({});
  const asked = new Set<number>();
  const inView = new Set<number>();
  const thumbOrder: number[] = [];
  let alive = true;
  let io: IntersectionObserver | null = null;
  function touchThumb(id: number) {
    const i = thumbOrder.indexOf(id);
    if (i !== -1) thumbOrder.splice(i, 1);
    thumbOrder.push(id);
  }
  function evictThumbs() {
    let i = 0;
    while (thumbOrder.length > MAX_THUMBS && i < thumbOrder.length) {
      const id = thumbOrder[i];
      if (inView.has(id) || id === curId) {
        i++;
        continue;
      }
      thumbOrder.splice(i, 1);
      if (thumbs[id]) URL.revokeObjectURL(thumbs[id]);
      delete thumbs[id];
      asked.delete(id);
    }
  }
  async function fetchThumb(id: number) {
    if (thumbs[id]) {
      touchThumb(id);
      return;
    }
    if (asked.has(id)) return;
    asked.add(id);
    try {
      const b = await api.historyThumb(id);
      if (!alive || !asked.has(id)) return;
      thumbs[id] = URL.createObjectURL(new Blob([b], { type: "image/png" }));
      touchThumb(id);
      evictThumbs();
    } catch {
      asked.delete(id);
    }
  }
  function dropThumb(id: number) {
    if (thumbs[id]) URL.revokeObjectURL(thumbs[id]);
    delete thumbs[id];
    asked.delete(id);
    const i = thumbOrder.indexOf(id);
    if (i !== -1) thumbOrder.splice(i, 1);
  }
  function lazy(node: HTMLElement, id: number) {
    let cur = id;
    node.dataset.thumb = String(cur);
    io?.observe(node);
    return {
      update(next: number) {
        if (next !== cur) {
          inView.delete(cur);
          cur = next;
          node.dataset.thumb = String(cur);
        }
      },
      destroy() {
        inView.delete(cur);
        io?.unobserve(node);
      },
    };
  }

  // ---- the chosen capture, at full size ----
  let full = $state<{ id: number; which: "current" | "original"; url: string } | null>(null);
  let fullFor = 0;
  /** Bumped when the chosen capture changes on disk (an edit), so it loads again. */
  let fullVer = $state(0);
  let viewWhich = $state<"current" | "original">("current");
  const curId = $derived(current?.id ?? null);
  const curEdited = $derived(!!(current && current.edited && !current.video));
  $effect(() => {
    void [curId, curEdited];
    viewWhich = "current";
  });
  $effect(() => {
    const id = curId;
    const which = curEdited ? viewWhich : "current";
    void fullVer;
    if (id === null) {
      fullFor++;
      untrack(() => {
        if (full) {
          URL.revokeObjectURL(full.url);
          full = null;
        }
      });
      return;
    }
    const seq = ++fullFor;
    api
      .capturePng(id, which)
      .then((b) => {
        if (seq !== fullFor || !alive) return;
        if (full) URL.revokeObjectURL(full.url);
        full = { id, which, url: URL.createObjectURL(new Blob([b], { type: "image/png" })) };
      })
      .catch(() => {});
  });

  // ---- loading ----
  async function load() {
    const list = await api.historyList();
    const ids = new Set(list.map((e) => e.id));
    for (const id of Object.keys(thumbs).map(Number)) if (!ids.has(id)) dropThumb(id);
    items = list;
    loaded = true;
    if (selected === null || !shown.some((e) => e.id === selected)) selected = shown[0]?.id ?? null;
  }
  /** A capture changed (new, or edited): its thumbnail is fetched again. */
  async function changed(id: number) {
    dropThumb(id);
    await load();
    await tick();
    const node = gridEl?.querySelector<HTMLElement>(`[data-thumb="${id}"]`);
    if (node) {
      io?.unobserve(node);
      io?.observe(node);
    }
    if (curId === id) fullVer++;
  }

  onMount(() => {
    void updates.start();
    api.getSettings().then((s) => applyMotion(s.motion));
    io = new IntersectionObserver(
      (es) => {
        for (const x of es) {
          const id = Number((x.target as HTMLElement).dataset.thumb);
          if (x.isIntersecting) {
            inView.add(id);
            fetchThumb(id);
          } else {
            inView.delete(id);
          }
        }
      },
      { rootMargin: "200px 0px" },
    );
    const uns = [on<number>("screencut://captured", (id) => changed(id)), on<null>("screencut://history-refresh", () => load())];
    load().then(() => requestAnimationFrame(() => api.windowReady()));
    const flush = () => commitAll();
    addEventListener("pagehide", flush);
    return () => {
      alive = false;
      removeEventListener("pagehide", flush);
      flush();
      io?.disconnect();
      inView.clear();
      uns.forEach((u) => u.then((f) => f()));
      for (const u of Object.values(thumbs)) URL.revokeObjectURL(u);
      if (full) URL.revokeObjectURL(full.url);
    };
  });

  // ---- actions ----
  function act(e: HistoryEntry, what: HistoryAct) {
    api.historyAct(e.id, what);
    if (what === "copy") flash(e.video ? "Copied the file" : "Copied");
  }
  function primary(e: HistoryEntry) {
    act(e, e.video ? "play" : "edit");
  }
  function flash(text: string, undo?: () => void) {
    toast = { text, undo, t: Date.now() };
    const t = toast.t;
    setTimeout(() => {
      if (toast?.t === t) toast = null;
    }, undo ? 6000 : 1800);
  }
  async function remove(e: HistoryEntry) {
    const at = shown.findIndex((x) => x.id === e.id);
    const next = shown[at + 1] ?? shown[at - 1] ?? null;
    hidden.add(e.id);
    if (selected === e.id) selected = next?.id ?? null;
    waiting.set(
      e.id,
      window.setTimeout(() => commit(e.id), 6000),
    );
    flash(e.video ? "Recording deleted" : "Capture deleted", () => {
      clearTimeout(waiting.get(e.id));
      waiting.delete(e.id);
      hidden.delete(e.id);
      selected = e.id;
      toast = null;
    });
    await tick();
    gridEl?.querySelector<HTMLElement>(`[data-id="${selected}"]`)?.focus();
  }
  function commit(id: number) {
    if (!waiting.has(id)) return;
    clearTimeout(waiting.get(id));
    waiting.delete(id);
    api.historyAct(id, "delete");
    items = items.filter((x) => x.id !== id);
    hidden.delete(id);
    dropThumb(id);
  }
  function commitAll() {
    for (const id of [...waiting.keys()]) commit(id);
  }
  async function clearAll() {
    if (!confirmClear) {
      confirmClear = true;
      return;
    }
    confirmClear = false;
    commitAll();
    await api.historyClear();
    await load();
    flash("History cleared");
  }

  // ---- keyboard: arrows walk the grid, Enter opens, Delete deletes ----
  function columns() {
    if (!gridEl) return 1;
    const g = gridEl.querySelector<HTMLElement>(".grid");
    return g ? Math.max(1, getComputedStyle(g).gridTemplateColumns.split(" ").length) : 1;
  }
  function gridKey(ev: KeyboardEvent, e: HistoryEntry) {
    const i = shown.findIndex((x) => x.id === e.id);
    // Rows break at each day, so up and down step by whole rows of the day, not of the list.
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -columns(), ArrowDown: columns(), Home: -i, End: shown.length - 1 - i }[ev.key];
    if (step !== undefined) {
      ev.preventDefault();
      const n = shown[Math.max(0, Math.min(shown.length - 1, i + step))];
      if (n) {
        selected = n.id;
        tick().then(() => gridEl?.querySelector<HTMLElement>(`[data-id="${n.id}"]`)?.focus());
      }
      return;
    }
    if (ev.key === "Enter") {
      ev.preventDefault();
      primary(e);
    } else if (ev.key === "Delete") {
      ev.preventDefault();
      remove(e);
    } else if (ev.ctrlKey && ev.key.toLowerCase() === "c") {
      ev.preventDefault();
      act(e, "copy");
    }
  }
  function pageKey(ev: KeyboardEvent) {
    if (ev.defaultPrevented) return;
    if (ev.ctrlKey && ev.key.toLowerCase() === "f") {
      ev.preventDefault();
      searchEl?.focus();
      searchEl?.select();
    } else if (ev.key === "Escape" && confirmClear) confirmClear = false;
  }

  const chips: { kind: Kind; label: string; icon?: IconName }[] = [
    { kind: "", label: "All" },
    { kind: "image", label: "Screenshots", icon: "image" },
    { kind: "video", label: "Recordings", icon: "record" },
  ];
  const n = (k: Kind) => (k === "" ? counts.all : counts[k]);
  const plural = (c: number, one: string, many: string) => `${c} ${c === 1 ? one : many}`;
  const partLabel = $derived(loaded ? plural(counts.all, "capture", "captures") : undefined);

  function close() {
    commitAll();
    getCurrentWindow().close();
  }
</script>

<svelte:window onkeydown={pageKey} />

{#snippet clearBtn()}
  {#if updates.available}
    <button class="btn sm" type="button" onclick={() => api.openSettings("general")} title="Update ScreenCut" data-tip-desc="ScreenCut {updates.available.version} is {updates.status?.portable ? 'available on GitHub Releases' : 'ready to install'}.">
      <Icon name="update" size={14} />Update available
    </button>
  {/if}
  {#if counts.all > 0}
    {#if confirmClear}
      <button class="btn sm quiet" onclick={() => (confirmClear = false)}>Cancel</button>
      <button class="btn sm danger solid" onclick={clearAll}><Icon name="trash" size={14} />Clear {plural(counts.all, "capture", "captures")}</button>
    {:else}
      <button class="btn sm quiet" onclick={clearAll} data-tip-desc="Removes every capture from History, except those still on screen. Files saved to your folders stay."><Icon name="trash" size={14} />Clear History</button>
    {/if}
  {/if}
{/snippet}

<div class="win">
  <TitleBar page="History" part={partLabel} actions={clearBtn} onclose={close} />
  <div class="hist">
    {#if loaded && counts.all === 0}
      <!-- Nothing yet: how to put the first capture here. -->
      <div class="empty-studio first mark-host">
        <span class="well-ico lg brand-well" aria-hidden="true"><Mark size={22} arrive hover /></span>
        <h2>No captures yet</h2>
        <p>Every capture and recording lands here for a while, so you can copy, edit or pin it again after its thumbnail has gone.</p>
        <button class="btn sm" onclick={() => api.startCapture()}><Icon name="capture" size={14} />Take a capture</button>
      </div>
    {:else if loaded}
      <div class="tools">
        <div class="chips" role="group" aria-label="Show">
          {#each chips as c (c.kind)}
            <button class="chip" class:on={kind === c.kind} type="button" aria-pressed={kind === c.kind} onclick={() => (kind = c.kind)}>
              {#if c.icon}<Icon name={c.icon} size={12} />{/if}{c.label}<span class="n num">{n(c.kind)}</span>
            </button>
          {/each}
        </div>
        <label class="search-field find">
          <Icon name="search" size={14} />
          <input class="input sm" type="search" placeholder="Search by name" spellcheck="false" bind:value={query} bind:this={searchEl} aria-label="Search History" />
        </label>
      </div>

      {#if !shown.length}
        <div class="empty-studio">
          <span class="well-ico lg" aria-hidden="true"><Icon name="search" size={18} /></span>
          {#if query.trim()}
            <h2>No captures named “{query.trim()}”</h2>
            <p>Try part of the name{kind ? ", or switch back to All" : ""}.</p>
          {:else}
            <h2>No {kind === "video" ? "recordings" : "screenshots"} yet</h2>
            <p>{kind === "video" ? "Record your screen from the tray or its shortcut." : "Captures you take appear here."}</p>
          {/if}
          <button class="btn sm" onclick={() => ((query = ""), (kind = ""))}>Show all</button>
        </div>
      {:else}
        <div class="split">
          <div class="pane list-pane">
            <div class="list" bind:this={gridEl}>
              {#each days as d (d.key)}
                <section aria-label={d.label}>
                  <h2 class="day"><b>{d.label}</b><span class="num">{plural(d.rows.length, "capture", "captures")}</span></h2>
                  <div class="grid">
                    {#each d.rows as { e } (e.id)}
                      {@const on = selected === e.id}
                      <button
                        class="card"
                        class:on
                        type="button"
                        data-id={e.id}
                        tabindex={on || (current === null && e.id === shown[0]?.id) ? 0 : -1}
                        aria-current={on ? "true" : undefined}
                        aria-label="{e.name}, {e.video ? `recording, ${duration(e.durationMs)}` : `${e.w} by ${e.h}`}"
                        onclick={() => (selected = e.id)}
                        ondblclick={() => primary(e)}
                        onfocus={() => (selected = e.id)}
                        onkeydown={(ev) => gridKey(ev, e)}
                      >
                        <span class="shot" use:lazy={e.id}>
                          {#if thumbs[e.id]}<img src={thumbs[e.id]} alt="" draggable="false" />{/if}
                          {#if e.video}<span class="vtag num"><Icon name="play" size={10} />{duration(e.durationMs)}</span>{/if}
                        </span>
                        <!-- Default names all begin the same, so the card leads with the time; the
                             name is in the inspector and the search. -->
                        <span class="cap" title={e.name}>
                          <time class="nm num" datetime={new Date(e.id).toISOString()}>{clock(e.id)}</time>
                          <span class="tm num">{e.w} × {e.h}</span>
                        </span>
                      </button>
                    {/each}
                  </div>
                </section>
              {/each}
            </div>
          </div>

          <!-- The inspector: the chosen capture at full size, what it is, and what to do with it. -->
          <section class="pane insp" aria-label="Details">
            {#if current}
              {@const e = current}
              <header class="insp-head">
                <span class="who">
                  <span class="kind"><Icon name={e.video ? "record" : "image"} size={13} />{e.video ? "Recording" : "Screenshot"}</span>
                  <time class="num" datetime={new Date(e.id).toISOString()} title={fullTime(e.id)}>{fullTime(e.id)}</time>
                </span>
                <span class="head-end">
                  {#if e.edited && !e.video}
                    <Segmented
                      label="Version"
                      value={viewWhich}
                      options={[
                        { value: "current", label: "Edited" },
                        { value: "original", label: "Original" },
                      ]}
                      onchange={(v) => (viewWhich = v)}
                    />
                  {/if}
                  <button class="btn xs quiet icon del" aria-label="Delete" title="Delete" data-tip-desc="Removes it from History. You can undo this for 6 seconds. A saved file stays." data-tip-keys="Delete" onclick={() => remove(e)}><Icon name="trash" size={14} /></button>
                </span>
              </header>
              <button class="preview" type="button" aria-label={e.video ? "Play" : "Edit"} title={e.video ? "Play" : "Edit"} ondblclick={() => primary(e)} onclick={() => e.video && primary(e)}>
                {#if full?.id === e.id}<img src={full.url} alt="" draggable="false" />{:else if thumbs[e.id]}<img src={thumbs[e.id]} alt="" draggable="false" class="soft" />{/if}
                {#if e.video}<span class="play" aria-hidden="true"><Icon name="play" size={22} /></span>{/if}
              </button>
              <div class="facts">
                <h3 class="name selectable" title={e.name}>{e.name}</h3>
                <p class="meta num">
                  {#if e.video}<span>{duration(e.durationMs)}</span>{/if}
                  <span>{e.w} × {e.h}</span>
                  <span>{(e.ext || "png").toUpperCase()}</span>
                  {#if e.edited}<span>Edited</span>{/if}
                  {#if e.saved || e.video}<span>Saved</span>{:else}<span class="dim">Not saved to a folder</span>{/if}
                </p>
              </div>
              <div class="acts">
                {#if e.video}
                  <button class="btn sm primary" onclick={() => act(e, "play")}><Icon name="play" size={13} />Play</button>
                  <button class="btn sm" onclick={() => act(e, "copy")} data-tip-desc="Copies the file, to paste into a chat or a folder." data-tip-keys="Ctrl+C"><Icon name="copy" size={14} />Copy</button>
                {:else}
                  <button class="btn sm primary" onclick={() => act(e, "edit")} data-tip-keys="Enter"><Icon name="edit" size={14} />Edit</button>
                  <button class="btn sm" onclick={() => act(e, "copy")} data-tip-keys="Ctrl+C"><Icon name="copy" size={14} />Copy</button>
                  <button class="btn sm" onclick={() => act(e, "pin")} data-tip-desc="Keeps it on top of every window."><Icon name="pin" size={14} />Pin</button>
                  <button class="btn sm" onclick={() => act(e, "text")} data-tip-desc="Copies the words in the image."><Icon name="scan" size={14} />Copy text</button>
                {/if}
                <span class="grow"></span>
                <button class="btn sm quiet icon" aria-label="Show thumbnail" title="Show thumbnail" onclick={() => act(e, "show")} data-tip-desc="Brings its thumbnail back, to drag it into another app."><Icon name="capture" size={15} /></button>
                {#if e.saved || e.video}<button class="btn sm quiet icon" aria-label="Show in folder" title="Show in folder" onclick={() => act(e, "reveal")}><Icon name="folder" size={15} /></button>{/if}
              </div>
            {/if}
          </section>
        </div>
      {/if}
    {/if}

    {#if toast}
      {#key toast.t}
        <div class="toast" role="status">
          <span class="glyph"><Icon name="check" size={14} /></span>{toast.text}
          {#if toast.undo}<button class="btn xs quiet undo" onclick={toast.undo}>Undo</button>{/if}
          <span class="life" class:long={!!toast.undo} aria-hidden="true"></span>
        </div>
      {/key}
    {/if}
  </div>
</div>

<style>
  .win {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--ground-light), var(--bg-canvas);
  }
  .hist {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 12px 20px 18px;
  }
  .tools {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 30px;
  }
  .chips {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .chip {
    appearance: none;
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 9px;
    border: 1px solid var(--border-control);
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-2);
    font: 500 12.5px / 1 var(--face-ui);
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-std),
      border-color var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std);
  }
  .chip:hover {
    border-color: var(--border-strong);
    color: var(--text);
  }
  .chip .n {
    color: var(--text-3);
    font-size: 11px;
  }
  .chip.on {
    border-color: transparent;
    background: var(--primary-bg);
    color: var(--text-inv);
    font-weight: 600;
  }
  .chip.on .n {
    color: rgb(9 9 11 / 0.62);
  }
  .find {
    flex: 0 1 250px;
    min-width: 140px;
  }

  .split {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(300px, 1fr);
    gap: 14px;
    margin-top: 12px;
  }
  .pane {
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--pane);
    border: 1px solid var(--border);
    border-top-color: var(--border-lit);
    border-radius: var(--r-lg);
  }
  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scroll-padding: 40px 0 10px;
  }
  .day {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    margin: 0;
    padding: 0 14px;
    border-bottom: 1px solid var(--border-subtle);
    background: #141418;
    color: var(--text-3);
    font: 500 var(--t-xs) / 1 var(--face-ui);
  }
  .day b {
    color: var(--text-2);
    font-weight: 560;
  }
  .day span::before {
    content: "·" / "";
    margin-right: 8px;
    color: var(--text-4);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(132px, 1fr));
    gap: 14px 12px;
    padding: 12px 14px 16px;
  }
  /* A capture in the grid: its picture in a well, then its name. No card around it; chosen, the
     picture takes a pearl ring (a choice, not something live). */
  .card {
    appearance: none;
    display: grid;
    gap: 7px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }
  .shot {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 16 / 10;
    overflow: hidden;
    border-radius: var(--r-md);
    background: var(--bg-well);
    box-shadow: inset 0 0 0 1px var(--border);
    transition: box-shadow var(--dur-fast) var(--ease-std);
  }
  .shot img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    animation: img-in 160ms var(--ease-out) backwards;
  }
  @keyframes img-in {
    from {
      opacity: 0;
    }
  }
  :global(:root.calm) .shot img {
    animation: none;
  }
  .card:hover .shot {
    box-shadow: inset 0 0 0 1px var(--border-strong);
  }
  .card.on .shot {
    box-shadow:
      0 0 0 2px var(--bg-folio),
      0 0 0 3.5px var(--text);
  }
  .card:focus-visible {
    outline: none;
  }
  .card:focus-visible .shot {
    box-shadow:
      0 0 0 2px var(--bg-folio),
      0 0 0 4px var(--focus, var(--text));
  }
  /* A recording's length, on a dark plate in the picture's corner. */
  .vtag {
    position: absolute;
    left: 6px;
    bottom: 6px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 18px;
    padding: 0 6px 0 5px;
    border-radius: 5px;
    background: rgb(9 9 11 / 0.78);
    color: #fff;
    font: 600 10.5px / 1 var(--face-ui);
  }
  .cap {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
    padding: 0 2px;
  }
  .nm {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-2);
    font: 500 var(--t-xs) / 1.3 var(--face-ui);
  }
  .card.on .nm {
    color: var(--text);
  }
  .tm {
    flex: none;
    color: var(--text-3);
    font-size: 11px;
  }

  /* ---------- the inspector ---------- */
  .insp-head {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    padding: 5px 8px 5px 14px;
    border-bottom: 1px solid var(--border-subtle);
  }
  .who {
    display: flex;
    align-items: center;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    color: var(--text-3);
    font: 500 var(--t-xs) / 1.3 var(--face-ui);
  }
  .who > :global(*) {
    flex: none;
  }
  .who time {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .who > :global(*:not(:first-child))::before {
    content: "·" / "";
    margin: 0 7px;
    color: var(--text-4);
  }
  .kind {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-2);
  }
  .head-end {
    margin-left: auto;
    flex: none;
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .del:hover {
    color: var(--danger);
  }
  /* The capture as a lit object on the deepest well, as in the editor. */
  .preview {
    appearance: none;
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
    margin: 0;
    padding: 18px;
    border: 0;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--stage);
    cursor: default;
  }
  .preview img {
    max-width: 100%;
    max-height: 100%;
    min-width: 0;
    min-height: 0;
    object-fit: contain;
    border-radius: 3px;
    box-shadow:
      0 0 0 1px rgb(255 255 255 / 0.08),
      0 14px 40px -10px rgb(0 0 0 / 0.75);
  }
  .preview img.soft {
    filter: blur(1px);
  }
  .play {
    position: absolute;
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: var(--r-lg);
    background: rgb(9 9 11 / 0.72);
    color: #fff;
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.16);
    transition: transform var(--dur-fast) var(--ease-out);
  }
  .preview:has(.play) {
    cursor: pointer;
  }
  .preview:hover .play {
    transform: scale(1.06);
  }
  .facts {
    flex: none;
    padding: 12px 16px 4px;
    min-width: 0;
  }
  .name {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text);
    font: 600 var(--t-md) / 1.3 var(--face-ui);
    letter-spacing: -0.01em;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    margin: 4px 0 0;
    color: var(--text-3);
    font-size: var(--t-xs);
  }
  .meta span + span::before {
    content: "·" / "";
    margin: 0 7px;
    color: var(--text-4);
  }
  .meta .dim {
    color: var(--text-4);
  }
  .acts {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding: 10px 12px 12px 16px;
  }
  .grow {
    flex: 1;
  }

  /* ---------- empty states (Vellum's open-canvas empty state) ---------- */
  .empty-studio {
    position: relative;
    display: grid;
    justify-items: center;
    gap: 6px;
    padding: 56px 24px 48px;
    text-align: center;
  }
  .empty-studio.first {
    flex: 1;
    align-content: center;
    padding-bottom: 12vh;
  }
  .empty-studio .btn {
    margin-top: 12px;
  }
  .empty-studio .well-ico.lg {
    position: relative;
    isolation: isolate;
    width: 36px;
    height: 36px;
    margin-bottom: 14px;
    border-radius: 9px;
    background: var(--bg-surface);
    border: 1px solid var(--border-control);
    box-shadow:
      var(--bevel-top),
      0 6px 14px -6px rgb(0 0 0 / 0.8);
    color: var(--text-2);
  }
  .empty-studio .well-ico.lg.brand-well {
    background: #000000;
  }
  .empty-studio .well-ico.lg::before,
  .empty-studio .well-ico.lg::after {
    content: "";
    position: absolute;
    inset: -1px;
    z-index: -1;
    border-radius: inherit;
    background: var(--bg-folio);
    border: 1px solid var(--border);
  }
  .empty-studio .well-ico.lg::before {
    transform: translateX(-11px) rotate(-10deg) scale(0.84);
    animation: fan 460ms var(--ease-out) 80ms backwards;
  }
  .empty-studio .well-ico.lg::after {
    transform: translateX(11px) rotate(10deg) scale(0.84);
    animation: fan 460ms var(--ease-out) 80ms backwards;
  }
  @keyframes fan {
    from {
      transform: scale(0.84);
      opacity: 0;
    }
  }
  :global(:root.calm) .empty-studio .well-ico.lg::before,
  :global(:root.calm) .empty-studio .well-ico.lg::after {
    animation: none;
  }
  .empty-studio h2 {
    margin: 0;
    font: 600 16px / 1.3 var(--face-ui);
    letter-spacing: -0.015em;
    color: var(--text);
  }
  .empty-studio p {
    margin: 0;
    max-width: 48ch;
    color: var(--text-3);
    text-wrap: pretty;
  }

  /* ---------- the toast: Vellum's, with Undo for a delete ---------- */
  .toast {
    position: absolute;
    left: 50%;
    bottom: 26px;
    z-index: 5;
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
    white-space: nowrap;
    animation: toast-in 220ms var(--ease-out) backwards;
  }
  .toast:has(.undo) {
    padding-right: 6px;
  }
  .toast .glyph {
    display: grid;
    color: var(--ok);
  }
  .undo {
    margin-left: 6px;
  }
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
  .life.long {
    animation-duration: 6000ms;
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
  :global(:root.calm) .toast {
    animation: none;
  }

  /* A narrow window: the inspector goes, and Enter or a double-click opens a capture. */
  @media (max-width: 760px) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }
    .insp {
      display: none;
    }
  }
</style>
