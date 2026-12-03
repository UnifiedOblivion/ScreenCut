<script lang="ts" module>
  const MODS = new Set(["Ctrl", "Win", "Alt", "Shift"]);
</script>

<script lang="ts">
  // Vellum's sculpted keycaps: modifiers a shade cooler, single characters in Geist Mono, Win as
  // the four-pane glyph.
  let { keys, size = "md" }: { keys: string[]; size?: "sm" | "md" } = $props();
</script>

<span class="keys" class:sm={size === "sm"} aria-label={keys.join(" + ")} role="img">
  {#each keys as k, i (k + i)}
    <kbd class="key" class:mod={MODS.has(k)} class:char={k.length === 1} aria-hidden="true">
      {#if k === "Win"}
        <svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true"
          ><rect x="0.5" y="0.5" width="4.8" height="4.8" rx="0.6" /><rect x="6.7" y="0.5" width="4.8" height="4.8" rx="0.6" /><rect
            x="0.5"
            y="6.7"
            width="4.8"
            height="4.8"
            rx="0.6"
          /><rect x="6.7" y="6.7" width="4.8" height="4.8" rx="0.6" /></svg
        >
        {#if size !== "sm"}<span>Win</span>{/if}
      {:else}{k}{/if}
    </kbd>
  {/each}
</span>
