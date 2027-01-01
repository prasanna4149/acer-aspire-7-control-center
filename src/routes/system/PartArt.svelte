<script lang="ts">
  /** Small illustrations: a drive, or battery cells filled to `fill` (0 to 1). */
  let { fill, tint = 'blue' }: { fill?: number; tint?: 'blue' | 'green' } = $props();
  const chips = $derived(tint === 'blue' ? [34, 70, 70, 28] : [70, 34, 70]);
  const placed = $derived(chips.map((width, i) => ({ width, x: 44 + chips.slice(0, i).reduce((a, w) => a + w + 9, 0) })));
</script>

<svg viewBox="0 0 300 78" aria-hidden="true">
  {#if fill === undefined}
    <path class={['board', tint]} d="M10 8H290V34a6 6 0 0 0 0 12V70H10V48h5v-8h-5Z" />
    {#each placed as c (c.x)}<rect class="chip" x={c.x} y="17" width={c.width} height="44" rx="3" />{/each}
    {#each [12, 17, 22, 27, 32, 50, 55, 60, 65] as y (y)}<path class="pin" d="M14 {y}h9" />{/each}
  {:else}
    {#each [10, 81, 152, 223] as x (x)}
      <rect class="cell" {x} y="8" width="66" height="62" rx="7" />
      <rect class="fill" x={x + 4} y={12 + 54 * (1 - fill)} width="58" height={54 * fill} rx="4" />
    {/each}
  {/if}
</svg>

<style>
  svg { width: 100%; height: clamp(60px, 10vh, 110px); margin: auto 0; padding: 8px 0; }
  .board { stroke: var(--art-line); }
  .blue { fill: var(--art-ssd); }
  .green { fill: var(--art-ram); }
  .chip { fill: var(--art-hole); stroke: var(--art-line); }
  .pin { stroke: var(--art-copper); stroke-width: 2; }
  .cell { fill: var(--well); stroke: var(--edge); }
  .fill { fill: var(--accent); opacity: 0.85; }
</style>
