<script lang="ts" module>
  let uid = 0;

  const FRAME_TOP = "M48.75 26 H26.75 L18.75 34 V79 L33.75 64 V45 L37.75 41 H63.75 Z";
  const FRAME_BOT = "M18.75 85 V93 L26.75 101 H82.75 L90.75 93 V68 L75.75 53 V82 L71.75 86 H37.75 L33.75 82 V70 Z";
  const WING_CLIP = "M55.25 19.5 H93.25 L101.25 27.5 V61.5 L86.25 46.5 V38.5 L82.25 34.5 H70.25 Z";

  type WingSlat = { x: number; y: number; w: number; h: number; k: number };

  // Full OblivionForge rightward dissolve slats for 26px+ surfaces (About tile, empty states).
  const FINE_SLATS: WingSlat[] = [
    { x: 89.5, y: 19.5, w: 12.5, h: 7.5, k: 0 },
    { x: 89.5, y: 30, w: 8.2, h: 7.5, k: 1 },
    { x: 99.7, y: 30, w: 2.5, h: 7.5, k: 1.5 },
    { x: 89.5, y: 40.5, w: 12.5, h: 7.5, k: 2 },
    { x: 89.5, y: 51, w: 7.5, h: 11, k: 3 },
  ];

  // Bolder 3-slat flank so the rightward dissolve stays crisp at 16-24px titlebar sizes.
  const BOLD_SLATS: WingSlat[] = [
    { x: 90, y: 19.5, w: 12, h: 9.5, k: 0 },
    { x: 90, y: 33, w: 12, h: 9.5, k: 1 },
    { x: 90, y: 46.5, w: 10, h: 15.5, k: 2 },
  ];

  const TRAIL_SLATS = [
    { d: "M38.5 66.2 H53.5 L58.3 71 H43.3 Z", op: 0.6, k: 0 },
    { d: "M42.5 55.8 H63.5 L69 61.3 H48 Z", op: 0.85, k: 1 },
    { d: "M49 45 H71.5 L77.5 51 H55 Z", op: 1, k: 2 },
  ];
</script>

<script lang="ts">
  // ScreenCut's mark ("Forged Shutter"): a forged two-leaf display monolith sheared cleanly along
  // a 45° laser plane. The lifted top-right wing ignites in OblivionForge's live violet current,
  // dissolving rightward into graduated slats while three beveled energy slats trail across the
  // open viewport.
  let {
    size = 28,
    arrive = false,
    hover = false,
    label,
  }: {
    size?: number;
    arrive?: boolean;
    hover?: boolean;
    label?: string;
  } = $props();

  const id = `sc-fs-${uid++}`;
  const wingSlats = $derived(size < 26 ? BOLD_SLATS : FINE_SLATS);
</script>

<svg
  class="mark"
  class:arrive
  class:hover
  width={size}
  height={size}
  viewBox="15 15 90 90"
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
>
  <defs>
    <clipPath id="{id}-wc"><path d={WING_CLIP} /></clipPath>
    <linearGradient id="{id}-f" gradientUnits="userSpaceOnUse" x1="18" y1="26" x2="91" y2="101">
      <stop offset="0" style:stop-color="var(--text, #ffffff)" />
      <stop offset="1" stop-color="#d4d2e2" />
    </linearGradient>
    <linearGradient id="{id}-v" gradientUnits="userSpaceOnUse" x1="54" y1="19" x2="101" y2="68">
      <stop offset="0" style:stop-color="var(--live-2, #cbc2ff)" />
      <stop offset="0.52" style:stop-color="var(--live, #7f6ee6)" />
      <stop offset="1" style:stop-color="var(--live-deep, #5342b8)" />
    </linearGradient>
  </defs>

  <!-- Forged two-leaf display monolith -->
  <path class="leaf leaf-top" fill="url(#{id}-f)" d={FRAME_TOP} />
  <path class="leaf leaf-bot" fill="url(#{id}-f)" fill-opacity="0.88" d={FRAME_BOT} />

  <!-- Three 45°-beveled trailing energy slats across the viewport -->
  <g fill="url(#{id}-v)">
    {#each TRAIL_SLATS as t (t.k)}
      <path class="trail" d={t.d} opacity={t.op} style:--k={t.k} />
    {/each}
  </g>

  <!-- Lifted upper-right violet wing dissolving rightward into OblivionForge slats -->
  <g class="wing" clip-path="url(#{id}-wc)" fill="url(#{id}-v)">
    <rect x="54" y="19" width="33.5" height="44" />
    {#each wingSlats as s, i (i)}
      <rect class="wslat" x={s.x} y={s.y} width={s.w} height={s.h} style:--k={s.k} />
    {/each}
  </g>

  {#if hover}
    <!-- One-shot specular glint sweeping from trailing slats into the lifted wing on hover -->
    <g class="glints" fill="#ffffff">
      {#each TRAIL_SLATS as t (t.k)}
        <path d={t.d} style:--k={t.k} />
      {/each}
      <g clip-path="url(#{id}-wc)">
        <rect x="54" y="19" width="48" height="44" style:--k="3" />
      </g>
    </g>
  {/if}
</svg>

<style>
  .mark {
    flex: none;
    display: block;
    overflow: visible;
  }
  .leaf,
  .wing,
  .trail,
  .wslat {
    transform-box: fill-box;
  }

  /* arrive: the two forged blades seat together, the violet wing shears outward along 45°, and
     the three trailing energy slats sweep in from bottom-left to top-right */
  .arrive .leaf-top {
    animation: leaf-a 380ms var(--ease-out) backwards;
  }
  .arrive .leaf-bot {
    animation: leaf-b 380ms var(--ease-out) 40ms backwards;
  }
  .arrive .wing {
    animation: wing-lift 460ms var(--ease-out) 130ms backwards;
  }
  .arrive .trail {
    animation: trail-in 400ms var(--ease-out) backwards;
    animation-delay: calc(180ms + var(--k) * 55ms);
  }
  .arrive .wslat {
    animation: wslat-in 420ms var(--ease-out) backwards;
    animation-delay: calc(210ms + var(--k) * 40ms);
  }

  @keyframes leaf-a {
    from {
      opacity: 0;
      transform: translate(-3px, -3px);
    }
  }
  @keyframes leaf-b {
    from {
      opacity: 0;
      transform: translate(3px, 3px);
    }
  }
  @keyframes wing-lift {
    from {
      opacity: 0;
      transform: translate(-5px, 5px);
    }
  }
  @keyframes trail-in {
    from {
      opacity: 0;
      transform: translate(-6px, 0);
    }
  }
  @keyframes wslat-in {
    from {
      opacity: 0;
      transform: translateX(-5px);
    }
  }

  /* hover: a subtle pearl glint sweeps across the trailing slats into the lifted wing */
  .glints path,
  .glints rect {
    opacity: 0;
  }
  :global(.mark-host:hover) .glints path,
  :global(.mark-host:hover) .glints rect {
    animation: glint 540ms var(--ease-out) backwards;
    animation-delay: calc(var(--k) * 45ms);
  }
  @keyframes glint {
    35% {
      opacity: 0.45;
    }
    to {
      opacity: 0;
    }
  }

  /* reduced motion: settle immediately, no hover glint */
  :global(:root.calm) .arrive .leaf,
  :global(:root.calm) .arrive .wing,
  :global(:root.calm) .arrive .trail,
  :global(:root.calm) .arrive .wslat {
    animation: none;
  }
  :global(:root.calm) .glints {
    display: none;
  }
</style>
