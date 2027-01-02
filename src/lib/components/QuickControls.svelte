<script lang="ts">
  import Camera from '@lucide/svelte/icons/camera';
  import KeyRound from '@lucide/svelte/icons/lock-keyhole';
  import Grid from '@lucide/svelte/icons/grid-2x2';
  import Plane from '@lucide/svelte/icons/plane';
  import Touchpad from '@lucide/svelte/icons/touchpad';
  import * as ipc from '../ipc';
  import { controls, type Group } from '../stores/controls.svelte';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import Tile from './Tile.svelte';

  const now = $derived(live.now);
  const write = (group: Group, action: () => Promise<void>) => void controls.write(group, action);
</script>

<Card title={strings.quickControls}>
  <div>
    <Tile label={strings.touchpad} Icon={Touchpad} on={now?.touchpad} set={(on) => write('touchpad', () => ipc.setTouchpad(on))} />
    <Tile label={strings.camera} Icon={Camera} on={now?.camera} set={(on) => write('camera', () => ipc.setCamera(on))} />
    <Tile label={strings.fnLock} Icon={KeyRound} on={now?.key_locks?.fn_lock} set={(on) => write('keys', () => ipc.setKeyLock('fn_lock', on))} />
    <Tile label={strings.winLock} short={strings.winLockShort} Icon={Grid} on={now?.key_locks?.win_lock} set={(on) => write('keys', () => ipc.setKeyLock('win_lock', on))} />
    <Tile label={strings.airplane} short={strings.airplaneShort} Icon={Plane} on={now?.airplane} set={(on) => write('airplane', () => ipc.setAirplane(on))} />
  </div>
</Card>

<style>
  div { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 8px; margin-top: 12px; }
</style>
