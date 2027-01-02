<script lang="ts">
  import Zap from '@lucide/svelte/icons/zap';
  import Card from '../../lib/components/Card.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Boost } from '../../lib/ipc';
  import { MODES } from '../../lib/modes';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const KEYS = { quiet: 'quiet', 'power-saving': 'power_saving', entertainment: 'entertainment', performance: 'performance' } as const;
  const boost = $derived(settings.config?.boost);
  const set = (key: keyof Boost, on: boolean) => {
    if (boost) void settings.write('boost', () => ipc.setBoost({ ...boost, [key]: on }));
  };
</script>

<Card title={strings.boost} Icon={Zap}>
  <p>{strings.boostWhy}</p>
  <div>
    {#each MODES as { id, name } (id)}<Toggle label={name} on={live.watchOnly ? null : boost?.[KEYS[id]]} set={(on) => set(KEYS[id], on)} />{/each}
    <Toggle label={strings.boostOffOnBattery} on={live.watchOnly ? null : boost?.off_on_battery} set={(on) => set('off_on_battery', on)} />
  </div>
</Card>

<style>
  p { margin-top: 4px; font-size: 13px; color: var(--sub); }
  div { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 0 32px; margin-top: 4px; }
  @media (max-width: 1360px) { div { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
</style>
