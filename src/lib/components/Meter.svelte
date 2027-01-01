<script lang="ts">
  import { steps } from '../art/spin.svelte';
  /** How full something is, in slanted pieces. The number always stands beside it in words, so it is hidden from screen readers. */
  let { value, tone = 'var(--accent)', height = 10, flow = false }: { value: number | null | undefined; tone?: string; height?: number; /** Light runs through it: something is filling up. */ flow?: boolean } = $props();
  let at = $state(0);
  $effect(() => {
    if (flow) return steps((ms) => (at = (at + ms / 18) % 200));
  });
  const share = $derived(Math.max(0, Math.min(100, value ?? 0)));
</script>

<div aria-hidden="true" style:height="{height}px" style:--tone={tone}><i style:transform="translateX({share - 100}%)">{#if flow}<b style:transform="translateX({at - 50}%)"></b>{/if}</i></div>

<style>
  /* One mask cuts the pieces, so a change only moves one layer. */
  div { flex: none; width: 100%; overflow: hidden; background: var(--rail); mask: var(--pieces, repeating-linear-gradient(108deg, #000 0 6px, #0000 6.6px 8.4px, #000 9px)); }
  b { position: absolute; inset: 0; background: linear-gradient(90deg, #fff0, #fff9 50%, #fff0) 50% / 40% 100% no-repeat; }
  i { position: relative; display: block; overflow: hidden; height: 100%; background: var(--tone); transition: transform var(--t-entry) var(--ease); }
</style>
