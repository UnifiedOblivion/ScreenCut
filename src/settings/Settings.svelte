<script lang="ts">
  import { onMount, tick } from "svelte";
  import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";
  import { getVersion } from "@tauri-apps/api/app";
  import { api, on, type Settings, type HotkeyReport } from "../lib/api";
  import { updates, checkedAt } from "../lib/update.svelte";
  import { applyMotion } from "../lib/motion";
  import { GLOBAL, CAPTURE, EDITOR, FIXED, caps, clashes } from "../lib/keymap";
  import { SECTIONS, SETTINGS, match, cut, type SectionId, type SettingRef } from "./index";
  import TitleBar from "../components/TitleBar.svelte";
  import HotkeyField from "../components/HotkeyField.svelte";
  import Switch from "../components/Switch.svelte";
  import Segmented from "../components/Segmented.svelte";
  import Keys from "../components/Keys.svelte";
  import Icon from "../components/Icon.svelte";
  import Mark from "../components/Mark.svelte";

  let s = $state<Settings | null>(null);
  let defaults = $state<Settings | null>(null);
  let report = $state<HotkeyReport | null>(null);
  let autostart = $state(false);
  let memory = $state<number | null>(null);
  let version = $state("");
  let historyCount = $state<number | null>(null);
  let confirmClear = $state(false);

  // ---------- sections ----------
  let active = $state<SectionId>("capturing");
  const cur = $derived(SECTIONS.find((x) => x.id === active) ?? SECTIONS[0]);
  async function show(id: SectionId) {
    active = id;
    query = "";
    confirmClear = false;
    await tick();
    document.getElementById("page")?.scrollTo({ top: 0 });
  }
  let navEl = $state<HTMLElement>();
  function navKey(e: KeyboardEvent) {
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const i = SECTIONS.findIndex((x) => x.id === active);
    const next = SECTIONS[(i + step + SECTIONS.length) % SECTIONS.length];
    show(next.id).then(() => navEl?.querySelector<HTMLElement>(`[data-id="${next.id}"]`)?.focus());
  }

  // ---------- find a setting ----------
  let query = $state("");
  let findEl = $state<HTMLInputElement>();
  const hits = $derived.by(() => {
    const q = query.trim();
    if (!q) return [];
    const name = (x: SettingRef) => SECTIONS.find((y) => y.id === x.section)?.label ?? "";
    return SETTINGS.map((x) => ({ x, where: name(x), n: Math.max(match(x.label, q) * 2, match(`${name(x)} ${x.label} ${x.words}`, q)) }))
      .filter((h) => h.n > 0)
      .sort((a, b) => b.n - a.n)
      .slice(0, 40);
  });
  let pointTimer: number | undefined;
  async function openHit(x: SettingRef) {
    await show(x.section);
    await tick();
    const row = [...document.querySelectorAll<HTMLElement>("#page .row")].find((r) => r.querySelector(".row-label")?.textContent?.trim() === x.label);
    if (!row) return;
    document.querySelectorAll("#page .row.found").forEach((r) => r.classList.remove("found"));
    clearTimeout(pointTimer);
    row.scrollIntoView({ block: "center" });
    row.classList.add("found");
    // The row's own control takes the focus, so the keyboard carries on from what was found.
    row.querySelector<HTMLElement>("button:not(:disabled), input")?.focus({ preventScroll: true });
    pointTimer = window.setTimeout(() => row.classList.remove("found"), 1800);
  }
  function findKey(e: KeyboardEvent) {
    if (e.key === "Enter" && hits.length) {
      e.preventDefault();
      openHit(hits[0].x);
    } else if (e.key === "Escape" && query) {
      e.preventDefault();
      e.stopPropagation();
      query = "";
    } else if (e.key === "ArrowDown" && hits.length) {
      e.preventDefault();
      document.querySelector<HTMLElement>(".hits .hit")?.focus();
    }
  }
  function hitKey(e: KeyboardEvent, i: number) {
    const step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const all = [...document.querySelectorAll<HTMLElement>(".hits .hit")];
    if (i + step < 0) findEl?.focus();
    else all[Math.min(all.length - 1, i + step)]?.focus();
  }
  function pageKey(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if ((e.ctrlKey && e.key.toLowerCase() === "f") || (e.key === "/" && !(e.target as Element)?.closest?.("input, textarea"))) {
      e.preventDefault();
      findEl?.focus();
      findEl?.select();
    }
  }

  function isSection(id: string): id is SectionId {
    return SECTIONS.some((x) => x.id === id);
  }

  onMount(() => {
    let alive = true;
    let unsubSection: (() => void) | undefined;
    (async () => {
      const hashSec = location.hash.replace(/^#/, "");
      if (isSection(hashSec)) active = hashSec;
      void updates.start();
      const [unsub, settings, defs, rep, auto, ver, st] = await Promise.all([
        on<string>("screencut://settings-section", (sec) => {
          if (isSection(sec)) void show(sec);
        }),
        api.getSettings(),
        api.defaultSettings(),
        api.hotkeyReport(),
        isEnabled().catch(() => false),
        getVersion().catch(() => ""),
        api.appStats(),
      ]);
      if (!alive) {
        unsub();
        return;
      }
      unsubSection = unsub;
      s = settings;
      defaults = defs;
      report = rep;
      autostart = auto;
      version = ver;
      memory = st.workingSetMb;
      applyMotion(settings.motion);
      requestAnimationFrame(() => api.windowReady());
      const list = await api.historyList();
      if (alive) historyCount = list.length;
    })();
    return () => {
      alive = false;
      clearTimeout(pointTimer);
      unsubSection?.();
    };
  });

  async function save(next: Settings) {
    s = next;
    applyMotion(next.motion);
    report = await api.setSettings($state.snapshot(next) as Settings);
  }
  function patch<K extends keyof Settings>(k: K, v: Settings[K]) {
    if (s) save({ ...s, [k]: v });
  }
  function setHotkey(action: string, keys: string) {
    if (s) save({ ...s, hotkeys: { ...s.hotkeys, [action]: keys } });
  }
  function setKey(id: string, keys: string) {
    if (s) save({ ...s, keys: { ...s.keys, [id]: keys } });
  }
  const changedKeys = $derived(
    s && defaults ? JSON.stringify(s.hotkeys) !== JSON.stringify(defaults.hotkeys) || JSON.stringify(s.keys) !== JSON.stringify(defaults.keys) : false,
  );
  function resetKeys() {
    if (s && defaults) save({ ...s, hotkeys: { ...defaults.hotkeys }, keys: { ...defaults.keys } });
  }
  async function toggleAutostart(on: boolean) {
    try {
      on ? await enable() : await disable();
      autostart = await isEnabled();
    } catch {
      autostart = !on;
    }
  }
  async function choose(k: "folder" | "recordFolder") {
    if (!s) return;
    const p = await api.chooseFolder(s[k]);
    if (p) patch(k, p);
  }
  async function clearHistory() {
    if (!confirmClear) {
      confirmClear = true;
      return;
    }
    confirmClear = false;
    await api.historyClear();
    historyCount = (await api.historyList()).length;
  }

  const clash = $derived(s ? clashes(s) : {});
  const capKeys = $derived(s ? caps(s.hotkeys.capture) : []);
  const usesPrtScn = $derived(s ? Object.values(s.hotkeys).some((k) => k.endsWith("PrintScreen")) : false);

  // What a file name will look like, filled in as the Rust side does (store::file_name).
  const two = (n: number) => String(n).padStart(2, "0");
  const example = $derived.by(() => {
    if (!s) return "";
    const d = new Date();
    const name = (s.namePattern.trim() || defaults?.namePattern || "")
      .replaceAll("{date}", `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`)
      .replaceAll("{time}", `${two(d.getHours())}.${two(d.getMinutes())}.${two(d.getSeconds())}`)
      .replaceAll("{size}", "1920x1080")
      .replace(/[<>:"/\\|?*]/g, "-");
    return `${name}.${s.format}`;
  });
  let nameEl = $state<HTMLInputElement>();
  function addToken(t: string) {
    if (!s || !nameEl) return;
    const v = s.namePattern;
    const a = nameEl.selectionStart ?? v.length;
    const b = nameEl.selectionEnd ?? v.length;
    patch("namePattern", v.slice(0, a) + t + v.slice(b));
    tick().then(() => {
      nameEl?.focus();
      nameEl?.setSelectionRange(a + t.length, a + t.length);
    });
  }
  const searching = $derived(query.trim() !== "");
</script>

<svelte:window onkeydown={pageKey} />

{#snippet tryIt()}
  <button class="btn sm primary" onclick={() => api.startCapture()}><Icon name="capture" size={14} />Try it</button>
{/snippet}

{#snippet folderRow(label: string, help: string, k: "folder" | "recordFolder")}
  {#if s}
    <div class="folder">
      <input class="input" value={s[k]} spellcheck="false" aria-label={label} title={help} onchange={(e) => patch(k, (e.currentTarget as HTMLInputElement).value)} />
      <button class="btn" onclick={() => choose(k)}>Choose…</button>
      <button class="btn icon" aria-label="Open {label.toLowerCase()}" title="Open the folder" onclick={() => s && api.openFolder(s[k])}><Icon name="external" size={15} /></button>
    </div>
  {/if}
{/snippet}

{#snippet fixedRow(scope: "capture" | "editor")}
  <div class="row fixed">
    <div>
      <div class="row-label">Fixed keys</div>
      <ul class="fixed-list">
        {#each FIXED[scope] as f}
          <li>
            {#if f.keys[0] === "1"}<Keys keys={["1"]} size="sm" /><span class="to">to</span><Keys keys={["7"]} size="sm" />{:else}<Keys keys={f.keys.map((k) => caps(k)[0] ?? k)} size="sm" />{/if}
            <span>{f.label}</span>
          </li>
        {/each}
      </ul>
    </div>
  </div>
{/snippet}

<div class="win">
  <TitleBar page="Settings" part={s ? (searching ? "Search" : cur.label) : undefined} actions={tryIt} closeLabel="Close to tray" closeDesc="ScreenCut keeps running in the tray so your shortcuts work." />
  {#if s}
    <div class="panes">
      <!-- The sections, as a rail of their own: a field that finds any setting, then flat rows,
           the current one lit (Vellum's sub-nav). -->
      <div class="sub">
        <label class="search-field find">
          <Icon name="search" size={14} />
          <input class="input sm" type="search" placeholder="Find a setting" spellcheck="false" autocomplete="off" bind:value={query} bind:this={findEl} onkeydown={findKey} aria-label="Find a setting" aria-controls="page" />
        </label>
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <nav class="sub-nav" aria-label="Settings sections" bind:this={navEl} onkeydown={navKey}>
          {#each SECTIONS as x (x.id)}
            <button
              class="sub-row"
              class:on={active === x.id && !searching}
              data-id={x.id}
              aria-current={active === x.id && !searching ? "page" : undefined}
              tabindex={active === x.id ? 0 : -1}
              onclick={() => show(x.id)}
            >
              <Icon name={x.icon} size={14} />
              <span class="sub-label">{x.label}</span>
            </button>
          {/each}
        </nav>
        <div class="sub-bottom">
          {#if updates.available}
            {@const busy = updates.installing}
            <button
              class="rail-upd"
              class:busy
              type="button"
              onclick={() => show("general")}
              title="Update ScreenCut"
              data-tip-desc="ScreenCut {updates.available.version} is ready. Review what's new and {updates.status?.portable ? 'download' : 'install'} it from Settings › General."
            >
              <Icon name="update" size={14} />
              <span class="what">
                <b>{busy ? "Updating ScreenCut" : "Update available"}</b>
                <small class="num">
                  {#if !busy}ScreenCut {updates.available.version}{:else if updates.percent != null && updates.percent >= 100}Installing…{:else if updates.percent != null}Downloading {updates.percent}%{:else}Downloading…{/if}
                </small>
              </span>
              <Icon name="arrowRight" size={13} />
              {#if busy}<i class="rail-upd-gauge" style:transform="scaleX({(updates.percent ?? 0) / 100})" aria-hidden="true"></i>{/if}
            </button>
          {/if}
          <p class="sub-foot">
            {#if capKeys.length}<Keys keys={capKeys} size="sm" /><span>captures anywhere</span>{/if}
          </p>
        </div>
      </div>

      <main id="page">
        {#if searching}
          <section class="sec" aria-labelledby="set-title">
            <header class="sec-head">
              <h2 id="set-title" class="sec-title">{hits.length ? "Settings found" : "No setting found"}</h2>
              <p class="sec-lede" role="status">
                {#if hits.length}{hits.length} {hits.length === 1 ? "setting matches" : "settings match"} “{query.trim()}”.{:else}Nothing matches “{query.trim()}”. Try a shorter word, such as “folder” or “redact”.{/if}
              </p>
            </header>
            {#if hits.length}
              <ul class="rows hits">
                {#each hits as h, i (h.x.section + h.x.label + i)}
                  {@const parts = cut(h.x.label, query)}
                  <li>
                    <button class="hit" type="button" onclick={() => openHit(h.x)} onkeydown={(e) => hitKey(e, i)}>
                      <span class="hit-name">{parts[0]}{#if parts[1]}<mark>{parts[1]}</mark>{/if}{parts[2]}</span>
                      <span class="hit-where">{h.where}<Icon name="chevron" size={12} /></span>
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
          </section>
        {:else}
          {#key active}
            <section class="sec" aria-labelledby="set-title">
              <header class="sec-head">
                <div>
                  <h2 id="set-title" class="sec-title">{cur.label}</h2>
                  <p class="sec-lede">{cur.lede}</p>
                </div>
                {#if active === "shortcuts"}
                  <button class="btn sm quiet" disabled={!changedKeys} onclick={resetKeys}><Icon name="reset" size={14} />Reset all</button>
                {/if}
              </header>

              {#if active === "capturing"}
                <div class="rows">
                  <div class="row">
                    <div><div class="row-label">Magnifier</div><div class="row-help">Shows the exact pixel and its colour beside the pointer. {#if s.keys["capture.magnifier"]}<Keys keys={caps(s.keys["capture.magnifier"])} size="sm" /> toggles it while capturing.{/if}</div></div>
                    <div class="row-control"><Switch label="Magnifier" checked={s.magnifier} onchange={(v) => patch("magnifier", v)} /></div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Capture sound</div><div class="row-help">A soft shutter click when a capture lands.</div></div>
                    <div class="row-control"><Switch label="Capture sound" checked={s.captureSound} onchange={(v) => patch("captureSound", v)} /></div>
                  </div>
                  <div class="row">
                    <div>
                      <div class="row-label">Self-timer</div>
                      <div class="row-help">
                        How long it counts down before the screen freezes, so you can open a menu first.
                        {#if !s.hotkeys.timer}Give it a shortcut under Shortcuts, or start it from the tray.{/if}
                      </div>
                    </div>
                    <div class="row-control">
                      <Segmented label="Self-timer" value={String(s.timerSecs)} options={[{ value: "3", label: "3 s" }, { value: "5", label: "5 s" }, { value: "10", label: "10 s" }]} onchange={(v) => patch("timerSecs", Number(v))} />
                    </div>
                  </div>
                </div>
              {:else if active === "after"}
                <div class="rows">
                  <div class="row">
                    <div><div class="row-label">Copy to the clipboard</div><div class="row-help">Paste it anywhere at once. Edits replace it, unless you have copied something else since.</div></div>
                    <div class="row-control"><Switch label="Copy to the clipboard" checked={s.copyToClipboard} onchange={(v) => patch("copyToClipboard", v)} /></div>
                  </div>
                  <div class="row stack">
                    <div class="split">
                      <div><div class="row-label">Save to a folder</div><div class="row-help">{s.keepOriginal ? "Every capture is kept as a file; edits are saved alongside the untouched original." : "Every capture is kept as a file; edits update it."}</div></div>
                      <Switch label="Save to a folder" checked={s.saveToFolder} onchange={(v) => patch("saveToFolder", v)} />
                    </div>
                    {#if s.saveToFolder}{@render folderRow("Save folder", "Where captures are saved", "folder")}{/if}
                  </div>
                  <div class="row">
                    <div><div class="row-label">Keep original when edited</div><div class="row-help">Saves edited screenshots as a separate “(edited)” copy so the untouched original stays in your folder.</div></div>
                    <div class="row-control"><Switch label="Keep original when edited" checked={s.keepOriginal} onchange={(v) => patch("keepOriginal", v)} /></div>
                  </div>
                  <div class="row">
                    <div>
                      <div class="row-label">File format</div>
                      <div class="row-help">{s.format === "png" ? "PNG keeps every pixel exact. Best for text and interfaces." : "JPG files are several times smaller. Best for photos and video frames."}</div>
                    </div>
                    <div class="row-control">
                      {#if s.format === "jpg"}
                        <Segmented label="JPG quality" value={String(s.jpgQuality)} options={[{ value: "80", label: "80%" }, { value: "90", label: "90%" }, { value: "100", label: "100%" }]} onchange={(v) => patch("jpgQuality", Number(v))} />
                      {/if}
                      <Segmented label="File format" value={s.format} options={[{ value: "png", label: "PNG" }, { value: "jpg", label: "JPG" }]} onchange={(v) => patch("format", v)} />
                    </div>
                  </div>
                  <div class="row stack">
                    <div><div class="row-label">File name</div><div class="row-help">Also the name a capture has when you drag it into another app.</div></div>
                    <div class="name">
                      <input class="input" bind:this={nameEl} value={s.namePattern} spellcheck="false" aria-label="File name" onchange={(e) => patch("namePattern", (e.currentTarget as HTMLInputElement).value)} />
                      <div class="tokens" role="group" aria-label="Insert">
                        {#each ["{date}", "{time}", "{size}"] as t}<button class="btn sm quiet mono" onclick={() => addToken(t)}>{t}</button>{/each}
                        {#if defaults && s.namePattern !== defaults.namePattern}<button class="btn sm quiet" onclick={() => defaults && patch("namePattern", defaults.namePattern)}><Icon name="reset" size={13} />Default</button>{/if}
                      </div>
                    </div>
                    <div class="example"><span>Example</span><span class="mono">{example}</span></div>
                  </div>
                </div>

                <h3 class="group-title">Thumbnail</h3>
                <div class="rows">
                  <div class="row">
                    <div><div class="row-label">Show the thumbnail</div><div class="row-help">When off, a capture goes only where you chose above, and to History.</div></div>
                    <div class="row-control"><Switch label="Show the thumbnail" checked={s.showThumbnail} onchange={(v) => patch("showThumbnail", v)} /></div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Thumbnail corner</div><div class="row-help">Bottom of the monitor you captured on.</div></div>
                    <div class="row-control">
                      <Segmented label="Thumbnail corner" value={s.corner} options={[{ value: "left", label: "Bottom left" }, { value: "right", label: "Bottom right" }]} onchange={(v) => patch("corner", v)} />
                    </div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Thumbnail stays for</div><div class="row-help">Hovering pauses it. It can always come back from History or the tray.</div></div>
                    <div class="row-control">
                      <Segmented
                        label="Thumbnail stays for"
                        value={String(s.dismissSecs)}
                        options={[
                          { value: "5", label: "5 s" },
                          { value: "8", label: "8 s" },
                          { value: "15", label: "15 s" },
                          { value: "0", label: "Until closed" },
                        ]}
                        onchange={(v) => patch("dismissSecs", Number(v))}
                      />
                    </div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Close after dropping</div><div class="row-help">Hold <kbd class="key mod">Alt</kbd> as you drop to keep it for another app.</div></div>
                    <div class="row-control"><Switch label="Close after dropping" checked={s.closeAfterDrop} onchange={(v) => patch("closeAfterDrop", v)} /></div>
                  </div>
                </div>
              {:else if active === "recording"}
                <div class="rows">
                  <div class="row">
                    <div>
                      <div class="row-label">Format</div>
                      <div class="row-help">{s.recordFormat === "mp4" ? "MP4 is small and sharp, with sound if you want it." : "GIF plays anywhere, even in chats and issue trackers, at 15 frames a second and up to 960 px wide."}</div>
                    </div>
                    <div class="row-control">
                      <Segmented label="Format" value={s.recordFormat} options={[{ value: "mp4", label: "MP4" }, { value: "gif", label: "GIF" }]} onchange={(v) => patch("recordFormat", v)} />
                    </div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Frame rate</div><div class="row-help">60 is smoother for scrolling and games; 30 makes smaller files.</div></div>
                    <div class="row-control">
                      <Segmented
                        label="Frame rate"
                        value={s.recordFormat === "gif" ? "15" : String(s.recordFps)}
                        options={s.recordFormat === "gif"
                          ? [{ value: "15", label: "15 fps", hint: "GIF records at 15 frames a second" }]
                          : [
                              { value: "30", label: "30 fps" },
                              { value: "60", label: "60 fps" },
                            ]}
                        onchange={(v) => s?.recordFormat === "mp4" && patch("recordFps", Number(v))}
                      />
                    </div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Show the pointer</div><div class="row-help">Draws the mouse pointer into the recording.</div></div>
                    <div class="row-control"><Switch label="Show the pointer" checked={s.recordCursor} onchange={(v) => patch("recordCursor", v)} /></div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Show clicks</div><div class="row-help">A ring where you click, so viewers can follow along.</div></div>
                    <div class="row-control"><Switch label="Show clicks" checked={s.recordClicks} onchange={(v) => patch("recordClicks", v)} /></div>
                  </div>
                  <div class="row" class:off={s.recordFormat === "gif"}>
                    <div><div class="row-label">Record system sound</div><div class="row-help">{s.recordFormat === "gif" ? "GIFs have no sound." : "What your PC plays, such as a video or a call. Not the microphone."}</div></div>
                    <div class="row-control"><Switch label="Record system sound" checked={s.recordAudio && s.recordFormat === "mp4"} disabled={s.recordFormat === "gif"} onchange={(v) => patch("recordAudio", v)} /></div>
                  </div>
                  <div class="row stack">
                    <div><div class="row-label">Save recordings to</div><div class="row-help">Recordings are always saved; the thumbnail drags the file into other apps.</div></div>
                    {@render folderRow("Recordings folder", "Where recordings are saved", "recordFolder")}
                  </div>
                </div>
              {:else if active === "shortcuts"}
                <h3 class="group-title">Anywhere in Windows</h3>
                <div class="rows">
                  {#each GLOBAL as a}
                    <div class="row">
                      <div>
                        <div class="row-label">{a.label}</div>
                        <div class="row-help">{a.help}</div>
                      </div>
                      <div class="row-control col">
                        <HotkeyField label={a.label} keys={s.hotkeys[a.id] ?? ""} error={clash[a.id] || report?.hotkeys[a.id]?.error || ""} onchange={(k) => setHotkey(a.id, k)} />
                      </div>
                    </div>
                  {/each}
                  {#if report?.printScreenTaken}
                    <div class="row note">
                      <div class="note-body">
                        <span class="note-ico"><Icon name="info" size={14} /></span>
                        <div>
                          <div class="row-label">{usesPrtScn ? "Print Screen is taken by Windows" : "Want Print Screen?"}</div>
                          <div class="row-help">Windows 11 opens the Snipping Tool with Print Screen. Turn off "Use the Print screen key to open screen capture", then set Print Screen above.</div>
                        </div>
                      </div>
                      <div class="row-control"><button class="btn sm" onclick={() => api.openKeyboardSettings()}>Open keyboard settings<Icon name="external" size={13} /></button></div>
                    </div>
                  {/if}
                </div>

                <h3 class="group-title">While capturing</h3>
                <div class="rows">
                  {#each CAPTURE as a}
                    <div class="row key-row">
                      <div>
                        <div class="row-label">{a.label}</div>
                        {#if a.help}<div class="row-help">{a.help}</div>{/if}
                      </div>
                      <div class="row-control col">
                        <HotkeyField local label={a.label} keys={s.keys[a.id] ?? ""} error={clash[a.id] ?? ""} onchange={(k) => setKey(a.id, k)} />
                      </div>
                    </div>
                  {/each}
                  {@render fixedRow("capture")}
                </div>

                {#each EDITOR as g}
                  <h3 class="group-title">In the editor: {g.title.toLowerCase()}</h3>
                  <div class="rows">
                    {#each g.keys as a}
                      <div class="row key-row">
                        <div>
                          <div class="row-label">{a.label}</div>
                          {#if a.help}<div class="row-help">{a.help}</div>{/if}
                        </div>
                        <div class="row-control col">
                          <HotkeyField local label={a.label} keys={s.keys[a.id] ?? ""} error={clash[a.id] ?? ""} onchange={(k) => setKey(a.id, k)} />
                        </div>
                      </div>
                    {/each}
                    {#if g.title === "View"}{@render fixedRow("editor")}{/if}
                  </div>
                {/each}
              {:else if active === "history"}
                <div class="rows">
                  <div class="row">
                    <div><div class="row-label">Keep captures for</div><div class="row-help">Then they leave History. Files saved to your folders are never touched.</div></div>
                    <div class="row-control">
                      <Segmented
                        label="Keep captures for"
                        value={String(s.historyDays)}
                        options={[
                          { value: "1", label: "1 day" },
                          { value: "3", label: "3 days" },
                          { value: "7", label: "1 week" },
                          { value: "30", label: "1 month" },
                        ]}
                        onchange={(v) => patch("historyDays", Number(v))}
                      />
                    </div>
                  </div>
                  <div class="row">
                    <div>
                      <div class="row-label">Browse History</div>
                      <div class="row-help">
                        {#if historyCount !== null}<span class="num">{historyCount}</span> {historyCount === 1 ? "capture" : "captures"} kept.{/if}
                        {#if s.hotkeys.history}Open it anywhere with <Keys keys={caps(s.hotkeys.history)} size="sm" />.{:else}Also in the tray menu.{/if}
                      </div>
                    </div>
                    <div class="row-control"><button class="btn sm" onclick={() => api.openHistory()}><Icon name="history" size={14} />Open History</button></div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Clear History</div><div class="row-help">Removes every capture from History, except those still on screen. Saved files stay.</div></div>
                    <div class="row-control">
                      {#if confirmClear}<button class="btn sm quiet" onclick={() => (confirmClear = false)}>Cancel</button>{/if}
                      <button class="btn sm danger" class:solid={confirmClear} disabled={historyCount === 0} onclick={clearHistory}><Icon name="trash" size={14} />{confirmClear ? `Clear ${historyCount ?? ""}` : "Clear"}</button>
                    </div>
                  </div>
                </div>
              {:else if active === "general"}
                <div class="rows">
                  <div class="row">
                    <div><div class="row-label">Start with Windows</div><div class="row-help">ScreenCut waits in the tray with no windows open.</div></div>
                    <div class="row-control"><Switch label="Start with Windows" checked={autostart} onchange={toggleAutostart} /></div>
                  </div>
                  <div class="row">
                    <div><div class="row-label">Motion</div><div class="row-help">Reduced turns glides and fades into instant changes.</div></div>
                    <div class="row-control">
                      <Segmented
                        label="Motion"
                        value={s.motion}
                        options={[
                          { value: "system", label: "Match Windows" },
                          { value: "full", label: "Full" },
                          { value: "reduced", label: "Reduced" },
                        ]}
                        onchange={(v) => patch("motion", v)}
                      />
                    </div>
                  </div>
                  <div class="row about-row mark-host">
                    <div class="about-brand">
                      <span class="about-tile" aria-hidden="true"><Mark size={26} arrive hover /></span>
                      <div>
                        <div class="row-label">About</div>
                        <div class="row-help">ScreenCut {version}{updates.status?.portable ? " (Portable)" : ""} by OblivionForge.{#if memory}{" "}The app itself is using <span class="num">{memory.toFixed(0)} MB</span>. This window, the editor and History run in WebView2 and give their memory back when they close.{/if}</div>
                      </div>
                    </div>
                  </div>
                </div>

                <h3 class="group-title">Updates</h3>
                {#if updates.available}
                  {@const u = updates.available}
                  {@const portable = !!updates.status?.portable}
                  <div class="rows upd">
                    <div class="row">
                      <div>
                        <div class="row-label num">{portable ? `ScreenCut ${u.version} is available` : `ScreenCut ${u.version} is ready to install`}</div>
                        <div class="row-help num">
                          {#if portable}
                            You're on {u.current} (portable). Download the new portable ZIP from GitHub Releases and replace ScreenCut.exe — your data folder stays intact.
                          {:else}
                            You're on {u.current}. ScreenCut closes, installs the update, and reopens in a few seconds. Your settings and history stay intact.
                          {/if}
                        </div>
                      </div>
                      <div class="row-control">
                        {#if portable}
                          <button class="btn sm primary" type="button" onclick={() => api.openReleases()}>
                            Download release<Icon name="external" size={13} />
                          </button>
                        {:else}
                          <button class="btn sm primary" type="button" onclick={() => updates.install()} disabled={updates.installing}>
                            {#if updates.installing}
                              <span class="num">{updates.percent == null ? "Downloading…" : updates.percent >= 100 ? "Installing…" : `Downloading ${updates.percent}%`}</span>
                            {:else}
                              <Icon name="update" size={14} />Update and restart
                            {/if}
                          </button>
                        {/if}
                      </div>
                    </div>
                    {#if updates.installing}
                      <div class="upd-meter" role="progressbar" aria-label="Downloading the update" aria-valuemin={0} aria-valuemax={100} aria-valuenow={updates.percent ?? undefined}>
                        <i style:transform="scaleX({(updates.percent ?? 0) / 100})"></i>
                      </div>
                    {/if}
                    {#if updates.installError}
                      <div class="upd-err" role="alert">
                        <Icon name="alert" size={14} /><span>{updates.installError}</span>
                      </div>
                    {/if}
                    {#if u.notes}
                      <div class="upd-notes">
                        <div class="upd-notes-title">What's new</div>
                        <div class="upd-notes-body">{u.notes}</div>
                      </div>
                    {/if}
                  </div>
                {:else}
                  <div class="rows">
                    <div class="row">
                      <div>
                        {#if updates.status?.checking}
                          <div class="row-label">Checking for updates…</div>
                          <div class="row-help">Looking for a newer signed release on GitHub.</div>
                        {:else if updates.status?.error}
                          <div class="row-label upd-state"><Icon name="info" size={14} />Could not check for updates</div>
                          <div class="row-help">{updates.status.error}</div>
                        {:else if updates.status?.checkedMs}
                          <div class="row-label upd-state"><Icon name="check" size={14} />ScreenCut is up to date</div>
                          <div class="row-help num">Checked {checkedAt(updates.status.checkedMs)}. ScreenCut looks again every six hours.</div>
                        {:else}
                          <div class="row-label">Updates</div>
                          <div class="row-help">ScreenCut checks GitHub for signed releases at launch and every six hours.</div>
                        {/if}
                      </div>
                      <div class="row-control">
                        <button class="btn sm quiet" type="button" onclick={() => updates.check()} disabled={!!updates.status?.checking}>
                          <Icon name="refresh" size={14} />{updates.status?.checking ? "Checking…" : "Check for updates"}
                        </button>
                      </div>
                    </div>
                  </div>
                {/if}
              {/if}
            </section>
          {/key}
        {/if}
      </main>
    </div>
  {/if}
</div>

<style>
  /* Vellum's Horizon workspace: ink under one faint overhead light (behind the top bar and the
     page alike), then Vellum's settings layout: a sub-nav of sections and one section beside it.
     Static paint; only the section's arrival moves. */
  .win {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--ground-light), var(--bg-canvas);
  }
  /* The section passes under the top bar rather than being cut by it: a short shade appears below
     the bar over the first 24px of scroll and stays while the page is scrolled. A scroll timeline
     drives it, so it runs on the compositor and does nothing while the page is still. */
  @supports (animation-timeline: scroll()) and (timeline-scope: --page) {
    .win {
      position: relative;
      timeline-scope: --page;
    }
    main {
      scroll-timeline: --page block;
    }
    .win::after {
      content: "";
      position: absolute;
      left: 197px;
      right: 0;
      top: 44px;
      height: 18px;
      z-index: 2;
      pointer-events: none;
      background: linear-gradient(to bottom, rgb(0 0 0 / 0.5), rgb(0 0 0 / 0.16) 45%, transparent);
      opacity: 0;
      animation: under-bar linear both;
      animation-timeline: --page;
      animation-range: 0 24px;
    }
    @keyframes under-bar {
      to {
        opacity: 1;
      }
    }
    :global(:root.calm) .win::after {
      animation-range: 0 1px;
    }
  }
  @media (forced-colors: active) {
    .win::after {
      display: none;
    }
  }
  .panes {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 196px minmax(0, 1fr);
  }

  /* ---------- the sub-nav: a field that finds any setting, then rows one size under a rail ---------- */
  .sub {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 10px 14px;
    border-right: 1px solid var(--border-subtle);
    overflow-y: auto;
  }
  .find {
    flex: none;
    max-width: none;
  }
  .sub-nav {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .sub-row {
    appearance: none;
    display: flex;
    align-items: center;
    gap: 9px;
    height: 30px;
    padding: 0 8px 0 10px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text-2);
    font: 500 var(--t-sm) / 1 var(--face-ui);
    letter-spacing: -0.005em;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-std),
      color var(--dur-fast) var(--ease-std);
  }
  .sub-row :global(.icon) {
    color: #7c7c85;
    transition: color var(--dur-fast) var(--ease-std);
  }
  .sub-label {
    text-box: trim-both cap alphabetic;
  }
  .sub-row:hover {
    background: var(--rail-row-hover);
    color: var(--text);
  }
  .sub-row:hover :global(.icon),
  .sub-row.on :global(.icon) {
    color: var(--text);
  }
  .sub-row:active {
    background: var(--rail-row-active);
  }
  .sub-row.on {
    background: var(--rail-row-selected);
    color: #fff;
    font-weight: 550;
  }
  .sub-row:focus-visible {
    outline-offset: -2px;
  }
  /* Rail footer: Update available button (when ready) + capture shortcut hint. */
  .sub-bottom {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .rail-upd {
    position: relative;
    overflow: hidden;
    appearance: none;
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 8px 9px;
    border-radius: 8px;
    border: 1px solid var(--border-control);
    background: var(--pane);
    box-shadow: var(--bevel-top);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition:
      border-color var(--dur-fast) var(--ease-std),
      background var(--dur-fast) var(--ease-std);
  }
  .rail-upd:hover {
    border-color: var(--border-strong);
    background: var(--bg-raised);
  }
  .rail-upd:active {
    background: var(--bg-pressed);
    box-shadow: none;
  }
  .rail-upd .what {
    min-width: 0;
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .rail-upd b {
    font: 600 var(--t-xs) / 1.15 var(--face-ui);
    color: var(--text);
  }
  .rail-upd small {
    font: 450 11px / 1.15 var(--face-ui);
    color: var(--text-2);
  }
  .rail-upd-gauge {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    background: var(--primary-bg);
    transform-origin: left;
    transition: transform 160ms linear;
  }
  .sub-foot {
    margin: 0;
    padding: 0 6px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    color: var(--text-3);
    font-size: var(--t-xs);
  }

  /* ---------- the section ---------- */
  main {
    min-width: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .sec {
    max-width: 720px;
    margin: 0 auto;
    padding: 24px 32px 48px;
    animation: sec-in 140ms var(--ease-out) backwards;
  }
  :global(:root.calm) .sec {
    animation: none;
  }
  @keyframes sec-in {
    from {
      opacity: 0;
      transform: translateY(3px);
    }
  }
  .sec-head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--s-4);
    margin-bottom: 18px;
  }
  .sec-title {
    margin: 0;
    font: 650 20px / 1.2 var(--face-ui);
    letter-spacing: -0.024em;
    color: var(--text);
  }
  .sec-lede {
    margin: 4px 0 0;
    color: var(--text-2);
    font-size: var(--t-sm);
    font-weight: 450;
  }
  h3.group-title {
    margin-top: 26px;
  }
  .col {
    flex-direction: column;
    align-items: flex-end;
  }
  /* Keys inside ScreenCut: a list three dozen long, so their rows are a step tighter. */
  .key-row {
    min-height: 44px;
    padding-top: 7px;
    padding-bottom: 7px;
  }
  /* A clash message adds a line under the keys: the label stays level with the keycap and
     Change instead of centring in the taller row. 6px centres a label line on the 32px field. */
  .key-row:has(:global(.conflict)) {
    align-items: start;
  }
  .key-row:has(:global(.conflict)) > div:first-child {
    padding-top: 6px;
  }
  .split {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--s-6);
    align-items: center;
  }
  .folder,
  .name {
    display: flex;
    gap: var(--s-2);
  }
  .folder .input,
  .name .input {
    flex: 1;
    min-width: 0;
  }
  .tokens {
    display: flex;
    gap: 2px;
    flex: none;
  }
  .mono {
    font-family: var(--face-mono);
    font-size: 12px;
  }
  .btn.mono {
    font-size: 11.5px;
    padding: 0 7px;
  }
  .example {
    display: flex;
    gap: 10px;
    align-items: baseline;
    min-width: 0;
    color: var(--text-3);
    font-size: var(--t-xs);
  }
  .example .mono {
    color: var(--text-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row.off .row-label {
    color: var(--text-3);
  }
  .fixed {
    background: var(--bg-well);
  }
  .fixed-list {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px 18px;
    color: var(--text-3);
    font-size: var(--t-xs);
  }
  .fixed-list li {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }
  .fixed-list .to {
    margin: 0 -2px;
  }
  /* A tip inside the folio: a recessed row led by a bare glyph (Vellum never boxes an icon). */
  .note {
    background: var(--bg-well);
  }
  .note-body {
    display: flex;
    gap: 10px;
    align-items: flex-start;
  }
  .note-ico {
    flex: none;
    display: grid;
    margin-top: 2px;
    color: var(--text-3);
  }

  /* ---------- what "Find a setting" found: one row a setting, where it lives at its end ---------- */
  .hits {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .hits li + li {
    border-top: 1px solid var(--border-subtle);
  }
  .hit {
    appearance: none;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 0 12px 0 16px;
    border: 0;
    background: transparent;
    color: var(--text);
    font: 550 var(--t-sm) / 1.3 var(--face-ui);
    text-align: left;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease-std);
  }
  .hit:hover {
    background: rgb(255 255 255 / 0.035);
  }
  .hit:focus-visible {
    outline-offset: -2px;
  }
  .hit-name {
    min-width: 0;
  }
  /* The matched letters, in pearl: a match is found text, not a live state. */
  .hit mark {
    padding: 0 1px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.14);
    color: var(--text);
  }
  @media (forced-colors: active) {
    .hit mark {
      background: Mark;
      color: MarkText;
    }
  }
  .hit-where {
    margin-left: auto;
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text-3);
    font-weight: 450;
    font-size: var(--t-xs);
  }
  /* The row a found setting lives in: a pearl rim for a moment (it is where you asked to go, not
     something live, so it takes no colour). */
  .sec :global(.row.found) {
    box-shadow: inset 0 0 0 1px rgb(var(--accent-rgb) / 0.42);
    background: rgb(255 255 255 / 0.03);
  }
  .sec :global(.row) {
    transition:
      box-shadow 400ms var(--ease-std),
      background 400ms var(--ease-std);
  }
  .about-brand {
    display: flex;
    align-items: center;
    gap: 13px;
  }
  .about-tile {
    width: 38px;
    height: 38px;
    border-radius: 9px;
    background: #000000;
    border: 1px solid var(--border-control);
    display: inline-grid;
    place-items: center;
    flex: none;
  }
  /* ---------- General › Updates (Vellum's Obsidian Press update card) ---------- */
  .upd {
    overflow: hidden;
  }
  .upd-state {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .upd-state :global(.icon) {
    color: var(--text);
  }
  .upd-meter {
    height: 2px;
    background: rgb(255 255 255 / 0.08);
  }
  .upd-meter i {
    display: block;
    height: 100%;
    background: var(--primary-bg);
    transform-origin: left;
    transition: transform 160ms linear;
  }
  .upd-err {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px var(--s-4);
    border-top: 1px solid var(--border-subtle);
    color: var(--danger);
    font-size: var(--t-xs);
  }
  .upd-notes {
    padding: 12px var(--s-4) 14px;
    border-top: 1px solid var(--border-subtle);
  }
  .upd-notes-title {
    margin-bottom: 6px;
    color: var(--text-2);
    font: 550 var(--t-xs) / 1.3 var(--face-ui);
  }
  .upd-notes-body {
    max-height: 220px;
    overflow-y: auto;
    color: var(--text-2);
    font-size: var(--t-sm);
    line-height: 1.55;
    white-space: pre-wrap;
    user-select: text;
  }
</style>
