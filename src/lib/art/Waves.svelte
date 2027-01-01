<script lang="ts">
  /** Line art of a power mode. `bend` gives each mode its own shape. */
  let { bend }: { bend: number } = $props();
  const lines = $derived(
    Array.from({ length: 20 }, (_, j) => {
      const y = 28 + j * 3.45;
      return {
        d: `M-5 ${y + 10}Q50 ${y - 19 - bend * 9} 103 ${y + Math.sin(j * 0.19) * 27}T250 ${y - bend * 8 + j * 0.3}T340 ${y}`,
        opacity: 0.45 + Math.sin(j * 0.2) * 0.46,
      };
    }),
  );
</script>

<svg viewBox="0 0 300 120" preserveAspectRatio="none" aria-hidden="true">
  {#each lines as line (line.d)}<path d={line.d} opacity={line.opacity} />{/each}
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; }
  path { fill: none; stroke: currentColor; stroke-width: 1.1; }
</style>
