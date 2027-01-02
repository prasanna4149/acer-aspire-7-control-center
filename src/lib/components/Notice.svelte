<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import { controls } from '../stores/controls.svelte';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
</script>

<div role="status">
  {#if live.watchOnly}<p><TriangleAlert size={15} strokeWidth={1.8} />{strings.watchOnly}</p>{/if}
  {#if live.now?.gpu_switching}
    <p class="off">{strings.gpuSwitching}</p>
  {:else if controls.gpuIsOff}
    <p class="off">{strings.gpuOffNotice}<button class="btn" onclick={() => controls.turnGpuOn()}>{strings.turnGpuOn}</button></p>
  {/if}
  {#if controls.gpuIsLeftOn}
    <p class="off">{strings.gpuOnNotice}<button class="btn" onclick={() => controls.setPowerMode('power-saving')}>{strings.turnGpuOff}</button></p>
  {/if}
  {#if live.now?.full}
    {const left = $derived(live.now.full.left_s)}
    <p class={{ off: left !== null, hot: left === null }}>{left === null ? strings.fullHot : strings.fullLeft(left)}<button class="btn" onclick={() => controls.setFullSpeed(false)}>{strings.fullEnd}</button></p>
  {/if}
  {#if controls.error}<p class="bad"><TriangleAlert size={15} strokeWidth={1.8} />{strings.writeFailed} {controls.error}</p>{/if}
  {#if live.now?.old_app_running}<p><TriangleAlert size={15} strokeWidth={1.8} />{strings.oldAppChanges}</p>{/if}
</div>

<style>
  div { display: flex; flex-direction: column; gap: 6px; }
  div:not(:has(*)) { display: none; }
  p { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--warn); }
  .bad { color: var(--crit); }
  .btn { background: var(--panel); }
  .off { gap: 12px; color: var(--sub); }
  .hot { gap: 12px; }
</style>
