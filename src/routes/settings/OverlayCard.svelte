<script lang="ts">
  import Gamepad2 from '@lucide/svelte/icons/gamepad-2';
  import Card from '../../lib/components/Card.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Overlay } from '../../lib/ipc';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const CORNERS = (['top-left', 'top-right', 'bottom-left', 'bottom-right'] as const).map((id) => ({ id, name: strings.overlayCorners[id] }));
  const SIZES = (['small', 'medium', 'large'] as const).map((id) => ({ id, name: strings.overlaySizes[id] }));
  const READINGS = ['temp', 'load', 'watts', 'fans'] as const;
  const look = $derived(settings.config?.overlay);
  const last = $derived(!!look && READINGS.filter((id) => look[id]).length === 1);
  const set = (change: Partial<Overlay>) => {
    if (look) void settings.write('overlay', () => ipc.setOverlay({ ...look, ...change }));
  };
</script>

<Card title={strings.overlay} Icon={Gamepad2}>
  <p>{strings.overlayWhy}</p>
  <div class="sides">
    <div>
      <Toggle label={strings.overlayShow} on={look?.on} set={(on) => set({ on })} />
      <div class="row">{strings.overlayCorner}<Segment label={strings.overlayCorner} options={CORNERS} value={look?.corner} choose={(corner) => set({ corner })} /></div>
      <div class="row">{strings.overlaySize}<Segment label={strings.overlaySize} options={SIZES} value={look?.size} choose={(size) => set({ size })} /></div>
    </div>
    <div>
      {#each READINGS as id (id)}
        <Toggle label={strings.overlayReadings[id]} hint={last && look?.[id] ? strings.overlayLast : undefined} on={look?.[id]} set={(on) => { if (on || !last) set({ [id]: on }); }} />
      {/each}
    </div>
  </div>
</Card>

<style>
  p { margin-top: 4px; font-size: 13px; color: var(--sub); }
  .sides { display: grid; grid-template-columns: 1fr 1fr; gap: calc(var(--gap) + 2 * var(--pad)); align-items: start; margin-top: 4px; }
  .sides :global(button.switch + button.switch) { border-top: 1px solid var(--line); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 56px; border-top: 1px solid var(--line); }
  @media (max-width: 1360px) { .row :global(button) { padding: 0 8px; } }
</style>
