<script lang="ts">
  import { MODES } from '../../lib/modes';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';

  const at = $derived(MODES.findIndex((mode) => mode.id === controls.powerMode));
  const status = $derived(controls.error ? `${strings.writeFailed} ${controls.error}` : controls.powerMode ? '' : strings.modeUnknown);
  const off = $derived(live.now?.gpu?.state === 'off');
</script>

<section>
  <div class="status">
    <p class={{ bad: controls.error }} role="status">{status || (off ? strings.gpuOffNotice : '')}</p>
    {#if off}<button class="btn" onclick={() => controls.turnGpuOn()}>{strings.turnGpuOn}</button>{/if}
  </div>
  <div class="deck" role="group" aria-label={strings.powerMode}>
    {#if at >= 0}<span class={{ first: at === 0, last: at === MODES.length - 1 }} style:--at={at}></span>{/if}
    {#each MODES as { id, name, Icon }, i (id)}
      <button class={{ line: i && i !== at && i - 1 !== at }} aria-pressed={controls.powerMode === id} onclick={() => controls.setPowerMode(id)}>
        <Icon size={22} strokeWidth={1.75} /><b>{name}</b>
      </button>
    {/each}
  </div>
</section>

<style>
  .status { display: flex; align-items: center; gap: 12px; }
  .status:not(:has(button)):has(p:empty) { display: none; }
  p { flex: 1; min-width: 0; overflow: hidden; margin: 0 4px 8px; font-size: 13px; color: var(--sub); text-overflow: ellipsis; white-space: nowrap; }
  .bad { color: var(--crit); }
  .btn { min-height: 32px; margin-bottom: 8px; background: var(--panel); }
  .deck { position: relative; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); overflow: hidden; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  /* The chosen mode is a slanted piece of the logo that slides along the bar. */
  span { position: absolute; inset: 0 auto 0 0; width: 25%; transform: translateX(calc(var(--at) * 100%)); transition: transform var(--t-entry) var(--ease); }
  span::before { content: ''; position: absolute; inset: 0; background: linear-gradient(100deg, color-mix(in srgb, var(--accent) 88%, #000), var(--accent) 60%, color-mix(in srgb, var(--accent) 84%, #fff)); transform: skewX(-18deg); }
  :global(:root[data-theme='light']) span::before { background: linear-gradient(100deg, var(--accent), color-mix(in srgb, var(--accent) 88%, #fff)); }
  .first::before { left: -24px; }
  .last::before { right: -24px; }
  .deck button { position: relative; gap: 14px; height: clamp(52px, 7.6vh, 68px); padding: 0 8px; color: var(--sub); text-align: left; }
  .deck button:active { transform: none; }
  .deck button:focus-visible { outline-offset: -5px; border-radius: var(--round); }
  .deck button:hover { color: var(--text); }
  .line::before { content: ''; position: absolute; inset: 22% auto 22% 0; width: 1px; background: var(--edge); transform: skewX(-18deg); }
  b { font: 700 15px/1.3 var(--font-title); word-spacing: 0.1em; white-space: nowrap; }
  .deck button[aria-pressed='true'] { color: var(--on); }
  .deck button[aria-pressed='true']:focus-visible { outline-color: var(--on); }
  @media (max-width: 1160px) { .deck button { gap: 8px; } b { font-size: 13px; } }
</style>
