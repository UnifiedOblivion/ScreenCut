<script lang="ts" module>
  let uid = 0;
</script>

<script lang="ts">
  // ScreenCut's mark ("Cut Corners"): a solid pearl crop bracket and one in the main colour that
  // comes apart in slats, Vellum's slat language (as Vellum's own mark's slats take the main
  // colour). On arrival the solid bracket draws in, then the slats settle toward the corner.
  let { size = 28, arrive = false }: { size?: number; arrive?: boolean } = $props();
  // Each instance gets its own gradient id, so two marks on a page never share one.
  const gid = `sc-slat-${uid++}`;
</script>

<svg class="mark" class:arrive width={size} height={size} viewBox="12 12 76 76" aria-hidden="true">
  <defs>
    <linearGradient id={gid} gradientUnits="userSpaceOnUse" x1="40" y1="40" x2="84" y2="84">
      <stop offset="0" style:stop-color="var(--live-2, #b4a7ff)" />
      <stop offset="0.55" style:stop-color="var(--live, #8b7af0)" />
      <stop offset="1" style:stop-color="var(--live-deep, #5e4cc7)" />
    </linearGradient>
  </defs>
  <path class="solid" fill="var(--text, #f4f4f6)" d="M16 16 H55 V27.5 H27.5 V55 H16 Z" />
  <g fill="url(#{gid})">
    <rect class="s s0" x="61" y="72.5" width="23" height="11.5" />
    <rect class="s s0" x="72.5" y="61" width="11.5" height="11.5" />
    <rect class="s s1" x="53" y="72.5" width="5.6" height="11.5" />
    <rect class="s s1" x="72.5" y="53" width="11.5" height="5.6" />
    <rect class="s s2" x="46.4" y="72.5" width="4.2" height="11.5" />
    <rect class="s s2" x="72.5" y="46.4" width="11.5" height="4.2" />
    <rect class="s s3" x="42" y="78.4" width="2.6" height="5.6" />
    <rect class="s s3" x="78.4" y="42" width="5.6" height="2.6" />
  </g>
</svg>

<style>
  .mark {
    flex: none;
    display: block;
  }
  .arrive .solid {
    animation: solid 420ms var(--ease-out) backwards;
    transform-origin: 16px 16px;
  }
  .arrive .s {
    animation: slat 520ms var(--ease-out) backwards;
    transform-box: fill-box;
  }
  .arrive .s0 {
    animation-delay: 220ms;
  }
  .arrive .s1 {
    animation-delay: 280ms;
  }
  .arrive .s2 {
    animation-delay: 330ms;
  }
  .arrive .s3 {
    animation-delay: 370ms;
  }
  @keyframes solid {
    from {
      opacity: 0;
      transform: scale(0.8);
    }
  }
  @keyframes slat {
    from {
      opacity: 0;
      transform: translate(-6px, -6px);
    }
  }
</style>
