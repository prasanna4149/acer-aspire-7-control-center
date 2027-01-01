<script lang="ts">
  import { MODES } from '../modes';
  import { controls } from '../stores/controls.svelte';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';

  /** The four power modes in one bar. `facts` adds what each mode means for speed, noise and the NVIDIA GPU. */
  let { facts = false }: { facts?: boolean } = $props();
  const at = $derived(MODES.findIndex((mode) => mode.id === controls.powerMode));
</script>

<div class={['bar', { facts }]} role="group" aria-label={strings.powerMode}>
  {#if at >= 0}<span class={{ first: at === 0, last: at === MODES.length - 1 }} style:--at={at}></span>{/if}
  {#each MODES as { id, name, Icon, speed, noise, nvidia }, i (id)}
    <button class={{ line: i && i !== at && i - 1 !== at }} aria-pressed={controls.powerMode === id} disabled={live.watchOnly} onclick={() => controls.setPowerMode(id)}>
      <em><Icon size={22} strokeWidth={1.75} /><b>{name}</b></em>
      {#if facts}<small>{strings.speed} <strong>{speed}</strong></small><small>{strings.noise} <strong>{noise}</strong></small><small>{strings.nvidia} <strong>{nvidia ? strings.on : strings.off}</strong></small>{/if}
    </button>
  {/each}
</div>

<style>
  .bar { position: relative; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); overflow: hidden; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  /* The chosen mode is a slanted piece of the logo that slides along the bar. */
  span { position: absolute; inset: 0 auto 0 0; width: 25%; transform: translateX(calc(var(--at) * 100%)); transition: transform var(--t-entry) var(--ease); }
  span::before { content: ''; position: absolute; inset: 0; background: linear-gradient(100deg, color-mix(in srgb, var(--accent) 88%, #000), var(--accent) 60%, color-mix(in srgb, var(--accent) 84%, #fff)); transform: skewX(-18deg); }
  :global(:root[data-theme='light']) span::before { background: linear-gradient(100deg, var(--accent), color-mix(in srgb, var(--accent) 88%, #fff)); }
  .first::before { left: -24px; }
  .last::before { right: -24px; }
  button { position: relative; height: clamp(52px, 7.6vh, 68px); padding: 0 8px; color: var(--sub); }
  button:active { transform: none !important; }
  button:focus-visible { outline-offset: -5px; border-radius: var(--round); }
  button:hover:not(:disabled) { color: var(--text); }
  button:disabled { opacity: 0.45; }
  .line::before { content: ''; position: absolute; inset: 22% auto 22% 0; width: 1px; background: var(--edge); transform: skewX(-18deg); }
  em { display: flex; align-items: center; gap: 14px; font-style: normal; }
  b { font: 700 15px/1.3 var(--font-title); word-spacing: 0.1em; white-space: nowrap; }
  button[aria-pressed='true'] { color: var(--on); }
  button[aria-pressed='true']:focus-visible { outline-color: var(--on); }
  .facts button { display: grid; grid-template-columns: repeat(3, auto); align-content: center; justify-content: center; gap: 14px clamp(12px, 1.6vw, 28px); height: 124px; }
  .facts em { grid-column: span 3; justify-content: center; }
  .facts .line::before { inset: 16% auto 16% 0; }
  small { display: grid; gap: 2px; font-size: 12px; line-height: 1.3; text-align: center; opacity: 0.85; white-space: nowrap; }
  strong { font: 600 17px/1.2 var(--font-num); }
  button:not([aria-pressed='true']) strong { color: var(--text); }
  @media (max-width: 1160px) { em { gap: 8px; } b { font-size: 13px; } .facts button { gap: 12px 10px; } strong { font-size: 15px; } }
</style>
