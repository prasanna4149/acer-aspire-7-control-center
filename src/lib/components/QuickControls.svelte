<script lang="ts">
  import Camera from '@lucide/svelte/icons/camera';
  import KeyRound from '@lucide/svelte/icons/lock-keyhole';
  import Grid from '@lucide/svelte/icons/grid-2x2';
  import Plane from '@lucide/svelte/icons/plane';
  import Touchpad from '@lucide/svelte/icons/touchpad';
  import * as ipc from '../ipc';
  import { controls } from '../stores/controls.svelte';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import Tile from './Tile.svelte';

  const now = $derived(live.now);
  const write = (action: () => Promise<void>) => void controls.write(action);
</script>

<Card title={strings.quickControls}>
  <div>
    <Tile label={strings.touchpad} Icon={Touchpad} on={now?.touchpad} set={(on) => write(() => ipc.setTouchpad(on))} />
    <Tile label={strings.camera} Icon={Camera} on={now?.camera} set={(on) => write(() => ipc.setCamera(on))} />
    <Tile label={strings.fnLock} Icon={KeyRound} on={now?.key_locks?.fn_lock} set={(on) => write(() => ipc.setKeyLock('fn_lock', on))} />
    <Tile label={strings.winLock} short={strings.winLockShort} Icon={Grid} on={now?.key_locks?.win_lock} set={(on) => write(() => ipc.setKeyLock('win_lock', on))} />
    <Tile label={strings.airplane} Icon={Plane} on={now?.airplane} set={(on) => write(() => ipc.setAirplane(on))} />
  </div>
</Card>

<style>
  div { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 12px; }
  div > :global(:last-child) { grid-column: span 2; }
</style>
