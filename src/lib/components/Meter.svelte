<script lang="ts">
  /** How full something is, in slanted pieces. The number always stands beside it in words, so it is hidden from screen readers. */
  let { value, tone = 'var(--accent)', height = 10 }: { value: number | null | undefined; tone?: string; height?: number } = $props();
  const share = $derived(Math.max(0, Math.min(100, value ?? 0)));
</script>

<div aria-hidden="true" style:height="{height}px" style:--tone={tone}><i style:transform="translateX({share - 100}%)"></i></div>

<style>
  /* One mask cuts the pieces, so a change only moves one layer. */
  div { flex: none; width: 100%; overflow: hidden; background: var(--rail); mask: repeating-linear-gradient(108deg, #000 0 6px, #0000 6.6px 8.4px, #000 9px); }
  i { display: block; height: 100%; background: var(--tone); transition: transform var(--t-entry) var(--ease); }
</style>
