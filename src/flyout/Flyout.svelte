<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import ConfirmGpuOff from '../lib/components/ConfirmGpuOff.svelte';
  import * as ipc from '../lib/ipc';
  import type { FanMode } from '../lib/ipc';
  import { MODES } from '../lib/modes';
  import { controls } from '../lib/stores/controls.svelte';
  import { light } from '../lib/stores/light.svelte';
  import { live } from '../lib/stores/live.svelte';
  import { settings } from '../lib/stores/settings.svelte';
  import { theme } from '../lib/stores/theme.svelte';
  import { strings } from '../lib/strings';

  theme.start();
  live.start();
  settings.start();

  const now = $derived(live.now);
  const profiles = $derived(settings.config?.profiles ?? []);
  const inUse = $derived(profiles.find((p) => settings.inUse(p))?.name ?? '');
  const fans: FanMode[] = ['automatic', 'maximum', 'custom'];
  const temp = (t: number | undefined) => (t === undefined ? strings.noData : `${t} °C`);
</script>

<main>
  <header>
    <h2>{strings.appName}</h2>
    {#if now?.battery}<span><BatteryMedium size={18} strokeWidth={1.75} />{now.battery.level_pct}%</span>{/if}
  </header>
  <div class="modes" role="group" aria-label={strings.powerMode}>
    {#each MODES as { id, name, Icon } (id)}
      <button aria-pressed={controls.powerMode === id} onclick={() => controls.setPowerMode(id)}><Icon size={17} strokeWidth={1.75} />{name}</button>
    {/each}
  </div>
  <dl>
    <div><dt><i class="cpu"></i>CPU</dt><dd>{temp(now?.fans?.cpu.temp_c)}</dd></div>
    <div><dt><i class="gpu"></i>GPU</dt><dd>{now?.gpu?.state === 'awake' ? temp(now.fans?.gpu.temp_c) : now?.gpu?.state === 'off' ? strings.gpuIsOff : strings.asleep}</dd></div>
  </dl>
  <div class="segment" role="group" aria-label={strings.fanMode}>
    {#each fans as id (id)}<button aria-pressed={controls.fanMode === id} onclick={() => controls.setFanMode(id)}>{strings.fanModes[id]}</button>{/each}
  </div>
  <div class="light">
    <span>{strings.keyboardLight}</span>
    <div class="segment" role="group" aria-label={strings.keyboardLight}>
      {#each [0, 1, 2, 3, 4] as level (level)}<button aria-pressed={light.now.brightness === level} onclick={() => light.setBrightness(level)}>{level}</button>{/each}
    </div>
  </div>
  {#if profiles.length}
    <div class="light">
      <span>{strings.profile}</span>
      <select aria-label={strings.profile} value={inUse} onchange={(e) => {
        const profile = profiles.find((p) => p.name === e.currentTarget.value);
        // The list follows what is in use, also after Cancel or a failure.
        e.currentTarget.value = inUse;
        if (profile) void controls.applyProfile(profile);
      }}>
        <option value="" disabled hidden>{strings.chooseProfile}</option>
        {#each profiles as profile (profile.name)}<option>{profile.name}</option>{/each}
      </select>
    </div>
  {/if}
  {#if controls.error}<p role="status">{strings.writeFailed} {controls.error}</p>{/if}
  {#if now?.old_app_running}<p class="warn">{strings.oldAppChanges}</p>{/if}
  <button class="btn open" onclick={() => ipc.showMain()}>{strings.openApp}<ArrowUpRight size={16} /></button>
</main>
<ConfirmGpuOff />

<style>
  main { display: flex; flex-direction: column; gap: 12px; height: 100%; padding: 16px; background: var(--panel); overflow: auto; }
  header { display: flex; align-items: center; justify-content: space-between; }
  header span { display: flex; align-items: center; gap: 6px; font-weight: 700; }
  .modes { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .modes button { min-height: 44px; border-radius: 10px; background: var(--raised); color: var(--sub); font-size: 12px; }
  .modes button[aria-pressed='true'] { background: var(--accent); color: var(--on); font-weight: 700; }
  dl { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  dl div { padding: 9px 12px; border: 1px solid var(--line); border-radius: 10px; }
  dt { display: flex; align-items: center; gap: 7px; font-size: 12px; color: var(--sub); }
  dd { margin-top: 2px; font: 700 19px var(--font-title); font-variant-numeric: tabular-nums; }
  i { width: 7px; height: 7px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  .segment button { flex: 1; padding: 0 8px; }
  .light { display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 12.5px; color: var(--sub); }
  .light .segment, select { width: 60%; }
  select { height: 36px; padding: 0 10px; border: 1px solid var(--line); border-radius: 9px; background: var(--well); color: var(--text); font: inherit; }
  p { font-size: 12px; color: var(--crit); }
  .warn { color: var(--warn); }
  .open { margin-top: auto; min-height: 40px; }
</style>
