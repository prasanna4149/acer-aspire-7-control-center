<script lang="ts">
  /** A row of small label, large value. */
  let { facts }: { facts: readonly (readonly [string, string])[] } = $props();
</script>

<dl>
  {#each facts as [name, value] (name)}<div><dt>{name}</dt><dd>{value}</dd></div>{/each}
</dl>

<style>
  dl { display: flex; justify-content: space-between; gap: clamp(15px, 3vw, 60px); }
  dt { font-size: 12px; color: var(--muted); }
  dd { margin-top: 3px; font: 700 var(--fact, clamp(19px, 1.85vw, 30px)) / 1.25 var(--font-title); letter-spacing: -0.035em; font-variant-numeric: tabular-nums; }
</style>
