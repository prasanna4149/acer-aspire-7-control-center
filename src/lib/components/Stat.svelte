<script lang="ts">
  import { strings } from '../strings';
  /** Small label, big number, small unit. An empty value is shown as "No data". */
  interface Props { label?: string; value: string | number | null | undefined | false; unit?: string; note?: string; size?: 20 | 28 | 44 | 72 }
  let { label, value, unit = '', note, size = 28 }: Props = $props();
  const has = $derived(value !== null && value !== undefined && value !== false);
</script>

<div>
  {#if label}<span>{label}</span>{/if}
  <strong class={{ none: !has }} style:font-size="{has ? size : Math.min(size, 20)}px" style:min-height="{size}px">{has ? value : strings.noData}{#if has && unit}<small>{unit}</small>{/if}</strong>
  {#if note !== undefined}<em>{note}</em>{/if}
</div>

<style>
  div { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  span { font-size: 12px; color: var(--sub); }
  strong { display: flex; align-items: baseline; font: 600 28px/1 var(--font-num); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .none { align-items: center; color: var(--muted); }
  small { margin-left: 4px; font-size: max(13px, 0.45em); color: var(--muted); }
  em { overflow: hidden; font-style: normal; font-size: 12px; color: var(--muted); text-overflow: ellipsis; white-space: nowrap; }
</style>
