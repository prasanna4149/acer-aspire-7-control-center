<script lang="ts">
  /** One wave per refresh rate: the faster one is the accent colour. */
  let { fast, slow }: { fast: number; slow: number } = $props();
  const wave = (hz: number) =>
    Array.from({ length: 151 }, (_, i) => `${i ? 'L' : 'M'}${i * 2} ${(30 + 18 * Math.sin((i * hz) / 550)).toFixed(1)}`).join('');
</script>

<svg viewBox="0 0 300 60" preserveAspectRatio="none" aria-hidden="true">
  <path class="slow" d={wave(slow)} /><path d={wave(fast)} />
</svg>

<style>
  svg { width: 100%; height: clamp(60px, 10vh, 110px); margin: auto 0; }
  path { fill: none; stroke: var(--accent); stroke-width: 1.6; vector-effect: non-scaling-stroke; }
  .slow { stroke: var(--muted); opacity: 0.6; }
</style>
