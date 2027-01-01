<script lang="ts">
  import { strings } from '../strings';
  /** Name and value pairs. An empty value is shown as "No data". */
  let { rows }: { rows: readonly (readonly [string, string | false | null | undefined])[] } = $props();
</script>

<dl>
  {#each rows as [name, value] (name)}
    <div><dt>{name}</dt><dd>{value || strings.noData}</dd></div>
  {/each}
</dl>

<style>
  dl { display: flex; flex-direction: column; }
  div { flex: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: var(--row, 38px); font-size: 12.5px; }
  div + div { border-top: 1px solid var(--line); }
  dt { color: var(--sub); }
  dd { text-align: right; font-weight: 700; font-variant-numeric: tabular-nums; }
</style>
