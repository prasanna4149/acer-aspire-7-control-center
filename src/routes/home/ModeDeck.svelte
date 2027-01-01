<script lang="ts">
  import { MODES } from '../../lib/modes';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';

  const status = $derived(controls.error ? `${strings.writeFailed} ${controls.error}` : controls.powerMode ? '' : strings.modeUnknown);
</script>

<section>
  <header>
    <h2>{strings.powerMode}</h2><p class={{ bad: controls.error }} role="status">{status}</p>
    {#if live.now?.gpu?.state === 'off'}<button class="btn" onclick={() => controls.turnGpuOn()}>{strings.turnGpuOn}</button>{/if}
    <em><kbd>Fn</kbd> + <kbd>3</kbd></em>
  </header>
  <div role="group" aria-label={strings.powerMode}>
    {#each MODES as { id, name, Icon } (id)}
      <button aria-pressed={controls.powerMode === id} onclick={() => controls.setPowerMode(id)}><Icon size={20} strokeWidth={1.75} />{name}</button>
    {/each}
  </div>
</section>

<style>
  header { display: flex; align-items: center; gap: 12px; min-height: 32px; margin-bottom: 8px; }
  h2 { white-space: nowrap; }
  p { flex: 1; min-width: 0; overflow: hidden; font-size: 13px; color: var(--muted); text-overflow: ellipsis; white-space: nowrap; }
  .bad { color: var(--crit); }
  .btn { min-height: 32px; background: var(--panel); }
  em { font-style: normal; font-size: 12px; color: var(--muted); white-space: nowrap; }
  div { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 8px; }
  div button { position: relative; gap: 12px; height: clamp(52px, 8vh, 72px); padding: 0 8px; overflow: hidden; border-radius: var(--round); background: var(--panel); box-shadow: var(--lift); color: var(--sub); font: 700 14px var(--font-title); white-space: nowrap; }
  div button:hover { background: var(--raised); color: var(--text); }
  /* The chosen mode is cut like the logo. */
  div button[aria-pressed='true'] { background: color-mix(in srgb, var(--accent) 16%, var(--panel)); color: var(--text); }
  div button[aria-pressed='true']::before { content: ''; position: absolute; inset: 0 auto 0 -14px; width: 28px; background: var(--accent); transform: skewX(-18deg); }
  div button[aria-pressed='true'] > :global(svg) { color: var(--accent); }
  @media (max-width: 1160px) { div button { gap: 8px; font-size: 13px; } em { display: none; } }
</style>
