<script lang="ts">
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import * as ipc from '../ipc';
  import { controls } from '../stores/controls.svelte';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import Toggle from './Toggle.svelte';

  const now = $derived(live.now);
  const write = (action: () => Promise<void>) => void controls.write(action);
</script>

<Card title={strings.quickControls} Icon={SlidersHorizontal}>
  <Toggle label={strings.touchpad} on={now?.touchpad} set={(on) => write(() => ipc.setTouchpad(on))} />
  <Toggle label={strings.camera} on={now?.camera} set={(on) => write(() => ipc.setCamera(on))} />
  <Toggle label={strings.fnLock} on={now?.key_locks?.fn_lock} set={(on) => write(() => ipc.setKeyLock('fn_lock', on))} />
  <Toggle label={strings.winLock} on={now?.key_locks?.win_lock} set={(on) => write(() => ipc.setKeyLock('win_lock', on))} />
  <Toggle label={strings.airplane} on={now?.airplane} set={(on) => write(() => ipc.setAirplane(on))} />
  {#if controls.error}<p role="status">{strings.writeFailed} {controls.error}</p>{/if}
</Card>

<style>
  p { margin-top: 6px; font-size: 12px; color: var(--crit); }
</style>
