<script lang="ts">
  import ModeBar from '../../lib/components/ModeBar.svelte';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';

  const status = $derived(controls.error ? `${strings.writeFailed} ${controls.error}` : controls.powerMode ? '' : live.watchOnly ? strings.watchOnly : strings.modeUnknown);
  const off = $derived(live.now?.gpu?.state === 'off' && !live.now.gpu_switching);
  const gpu = $derived(off ? strings.gpuOffNotice : controls.gpuIsLeftOn ? strings.gpuOnNotice : '');
</script>

<section>
  <div class="status">
    <p class={{ bad: controls.error }} role="status">{live.now?.gpu_switching ? strings.gpuSwitching : status || gpu}</p>
    {#if off}<button class="btn" onclick={() => controls.turnGpuOn()}>{strings.turnGpuOn}</button>
    {:else if controls.gpuIsLeftOn}<button class="btn" onclick={() => controls.setPowerMode('power-saving')}>{strings.turnGpuOff}</button>{/if}
  </div>
  <ModeBar />
</section>

<style>
  .status { display: flex; align-items: center; gap: 12px; }
  .status:not(:has(button)):has(p:empty) { display: none; }
  p { flex: 1; min-width: 0; overflow: hidden; margin: 0 4px 8px; font-size: 13px; color: var(--sub); text-overflow: ellipsis; white-space: nowrap; }
  .bad { color: var(--crit); }
  .btn { min-height: 32px; margin-bottom: 8px; background: var(--panel); }
</style>
