<script lang="ts">
  /** Illustration of a chip. For the processor, one block per real core. */
  let { kind, cores = [] }: { kind: 'cpu' | 'gpu'; cores?: number[] } = $props();

  const range = (n: number) => Array.from({ length: n }, (_, i) => i);
  // Fast cores are drawn tall, efficient ones short.
  const rows = $derived(
    cores.map((count, i) => {
      const step = 144 / Math.max(count, 1);
      return {
        blocks: range(count).map((n) => ({ x: 54 + n * step, width: step - 5 })),
        y: i ? 106 : 44,
        height: i ? 24 : cores.length > 1 ? 54 : 86,
        name: cores.length > 1 ? (i ? `${count} E CORES` : `${count} P CORES`) : `${count} CORES`,
      };
    }),
  );
</script>

<svg viewBox="0 0 300 200" aria-hidden="true">
  <rect class="base" x="20" y="14" width="260" height="172" rx="10" />
  {#if kind === 'cpu'}
    <rect class="die cpu" x="44" y="34" width="212" height="132" rx="6" />
    {#each rows as row, i (i)}
      {#each row.blocks as b (b.x)}
        <rect class={['block cpu', { small: i > 0 }]} x={b.x} y={row.y} width={b.width} height={row.height} rx="4" />
      {/each}
      <text x="123" y={row.y + row.height / 2 + 3}>{row.name}</text>
    {/each}
    <rect class="other" x="200" y="44" width="46" height="86" rx="4" />
    <rect class="other" x="54" y="138" width="192" height="18" rx="3" />
    {#each range(22) as i (i)}<path class="pin" d="M{30 + i * 11.4} 18v8M{30 + i * 11.4} 174v8" />{/each}
  {:else}
    <rect class="die gpu" x="92" y="46" width="116" height="108" rx="6" />
    {#each range(72) as i (i)}
      <rect class="block gpu" x={98 + (i % 9) * 12} y={52 + Math.floor(i / 9) * 12.4} width="9.5" height="9.5" rx="1.5" />
    {/each}
    {#each range(6) as i (i)}
      <rect class="other" x={i % 2 ? 234 : 36} y={40 + Math.floor(i / 2) * 44} width="32" height="34" rx="3" />
    {/each}
  {/if}
</svg>

<style>
  svg { width: 100%; height: clamp(110px, 21vh, 243px); margin-top: auto; padding-top: 14px; }
  .base { fill: var(--art-board); stroke: var(--art-line); }
  .die { fill: var(--art-hole); stroke-width: 1.3; }
  .die.cpu { stroke: var(--cpu); }
  .die.gpu { stroke: var(--gpu); }
  .block.cpu { fill: color-mix(in srgb, var(--cpu) 62%, var(--art-hole)); }
  .block.small { fill: color-mix(in srgb, var(--cpu) 38%, var(--art-hole)); }
  .block.gpu { fill: color-mix(in srgb, var(--gpu) 64%, var(--art-hole)); }
  .block:nth-of-type(3n) { opacity: 0.75; }
  .block:nth-of-type(5n) { opacity: 0.55; }
  .other { fill: var(--art-other); stroke: var(--art-line); }
  .pin { stroke: var(--art-copper); stroke-width: 2; }
  text { font: 9px var(--font-mono); letter-spacing: 0.08em; text-anchor: middle; fill: #fff; }
</style>
