<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import { controls } from '../stores/controls.svelte';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
</script>

<div role="status">
  {#if live.now?.firmware.problem}
    <p class="bad">{live.now.firmware.problem} Check the Acer driver and restart Control Center if this persists.</p>
  {:else if live.now?.firmware.uncertain}
    <p>A firmware change timed out.
      {#if live.now.firmware.readback_matches === true}The setting matched on reconnect.
      {:else if live.now.firmware.readback_matches === false}The setting differed on reconnect. Review it before retrying.
      {:else}The result is unknown. Review your settings before retrying.{/if}
    </p>
  {/if}
  {#if live.now?.profile_result?.interrupted}
    <p class="bad">A profile was interrupted. Review the last attempt in Modes before applying it again.</p>
  {/if}
  {#if live.watchOnly}<p><TriangleAlert size={15} strokeWidth={1.8} />{strings.watchOnly}</p>{/if}
  {#if live.now?.gpu_pending}
    {const pending = $derived(live.now.gpu_pending)}
    <p>{pending.reason}<button class="btn" onclick={() => controls.cancelGpuSwitch(pending.id)}>Cancel</button></p>
  {/if}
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
  {#if live.now?.old_app_notice || live.now?.old_app_running}<p><TriangleAlert size={15} strokeWidth={1.8} />{live.now?.old_app_notice ?? strings.oldAppChanges}</p>{/if}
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
