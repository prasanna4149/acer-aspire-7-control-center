<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import Gamepad2 from '@lucide/svelte/icons/gamepad-2';
  import Dial from '../lib/art/Dial.svelte';
  import Logo from '../lib/art/Logo.svelte';
  import ConfirmGpuOff from '../lib/components/ConfirmGpuOff.svelte';
  import Segment from '../lib/components/Segment.svelte';
  import { batteryTime, gpuRest } from '../lib/format';
  import * as ipc from '../lib/ipc';
  import { MODES } from '../lib/modes';
  import { controls } from '../lib/stores/controls.svelte';
  import { light } from '../lib/stores/light.svelte';
  import { live } from '../lib/stores/live.svelte';
  import { settings } from '../lib/stores/settings.svelte';
  import { theme } from '../lib/stores/theme.svelte';
  import { view } from '../lib/stores/view.svelte';
  import { strings } from '../lib/strings';

  theme.start();
  live.start();
  settings.start();

  const now = $derived(live.now);
  const profiles = $derived(settings.config?.profiles ?? []);
  const inUse = $derived(profiles.find((p) => settings.inUse(p))?.name ?? '');
  const at = $derived(MODES.findIndex((mode) => mode.id === controls.powerMode));
  const FANS = (['automatic', 'maximum', 'custom'] as const).map((id) => ({ id, name: strings.fanModes[id] }));
  const LEVELS = [0, 1, 2, 3, 4].map((id) => ({ id, name: id ? String(id) : strings.off }));
  const overlay = $derived(settings.config?.overlay);
  const rpm = (n: number | undefined) => (n === undefined ? '' : strings.rpm(n));
</script>

<svelte:window onfocus={() => (view.focused = true)} onblur={() => (view.focused = false)} />
<main>
  <header>
    <Logo /><h2>{strings.appName}</h2>
    {#if now?.battery}<span title={batteryTime(now)}><BatteryMedium size={18} strokeWidth={1.75} />{now.battery.level_pct}%</span>{/if}
    {#if overlay}<button class="icon-btn" aria-pressed={overlay.on} aria-label={strings.overlay} title={strings.overlay} onclick={() => settings.write('overlay', ipc.toggleOverlay)}><Gamepad2 size={18} strokeWidth={1.75} /></button>{/if}
    <button class="icon-btn" aria-label={strings.openApp} title={strings.openApp} onclick={() => ipc.showMain()}><ArrowUpRight size={18} strokeWidth={1.75} /></button>
  </header>
  <div class="dials">
    <Dial kind="cpu" temp={now?.fans?.cpu.temp_c ?? null} note={rpm(now?.fans?.cpu.fan_rpm)} />
    <Dial kind="gpu" temp={now?.fans?.gpu.temp_c ?? null} rest={gpuRest(now?.gpu)} note={rpm(now?.fans?.gpu.fan_rpm)} />
  </div>
  <fieldset disabled={live.watchOnly}>
  <div class="modes" role="group" aria-label={strings.powerMode}>
    {#if at >= 0}<i class={{ first: at === 0, last: at === 3 }} style:--at={at}></i>{/if}
    {#each MODES as { id, name, Icon } (id)}
      <button aria-pressed={controls.powerMode === id} onclick={() => controls.setPowerMode(id)}><Icon size={20} strokeWidth={1.75} />{name}</button>
    {/each}
  </div>
  <div class="row"><span>{strings.fans}</span><Segment wide label={strings.fanMode} options={FANS} value={controls.fanMode} choose={(id) => controls.setFanMode(id)} /></div>
  <div class="row"><span>{strings.fullSpeed}</span>
    {#if now?.full}<button class="btn" onclick={() => controls.setFullSpeed(false)}>{now.full.left_s === null ? strings.fullEnd : strings.fullLeftShort(now.full.left_s)}</button>
    {:else}<button class="btn" disabled={controls.fanMode === 'maximum'} onclick={() => controls.setFullSpeed(true)}>{strings.fullStartShort}</button>{/if}
  </div>
  <div class="row"><span>{strings.keyboardShort}</span><Segment wide label={strings.keyboardLight} options={LEVELS} value={light.now.brightness} choose={(level) => light.setBrightness(level)} /></div>
  {#if profiles.length}
    <div class="row">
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
  </fieldset>
  {#if controls.error}<p role="status">{strings.writeFailed} {controls.error}</p>{/if}
  {#if now?.full?.left_s === null}<p role="status" class="warn">{strings.fullHot}</p>{/if}
  {#if now?.gpu_switching}<p role="status" class="wait">{strings.gpuSwitching}</p>{/if}
  {#if now?.gpu_pending}
    {const pending = $derived(now.gpu_pending)}
    <p class="warn">{pending.reason} <button class="btn" onclick={() => controls.cancelGpuSwitch(pending.id)}>Cancel</button></p>
  {/if}
  {#if now?.firmware.problem}<p class="warn">{now.firmware.problem}</p>{/if}
  {#if live.watchOnly}<p class="warn">{strings.watchOnly}</p>{/if}
  {#if now?.old_app_notice || now?.old_app_running}<p class="warn">{now?.old_app_notice ?? strings.oldAppChanges}</p>{/if}
</main>
<ConfirmGpuOff />

<style>
  main { display: flex; flex-direction: column; justify-content: space-between; gap: 10px; height: 100%; padding: 12px 16px 16px; overflow: auto; background: radial-gradient(ellipse 90% 60% at 50% 0, color-mix(in srgb, var(--accent) 22%, transparent), transparent), var(--panel); }
  header { display: flex; align-items: center; gap: 10px; }
  header h2 { margin-right: auto; font-size: 14px; }
  header span { display: flex; align-items: center; gap: 6px; font: 600 17px/1 var(--font-num); }
  header span :global(svg) { color: var(--sub); }
  header button { margin-right: -8px; }
  header button[aria-pressed='true'] { color: var(--accent); background: var(--well); }
  .dials { --dial: 150px; display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .modes { position: relative; flex: none; margin: 0 -8px; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); overflow: hidden; border-radius: 12px; background: var(--well); }
  .modes i { position: absolute; inset: 0 auto 0 0; width: 25%; transform: translateX(calc(var(--at) * 100%)); transition: transform var(--t-entry) var(--ease); }
  .modes i::before { content: ''; position: absolute; inset: 0 -4px; background: var(--accent); transform: skewX(-12deg); }
  .modes .first::before { left: -16px; }
  .modes .last::before { right: -16px; }
  .modes button { position: relative; flex-direction: column; gap: 5px; height: 62px; color: var(--sub); font-size: 12px; letter-spacing: -0.02em; white-space: nowrap; }
  .modes button:hover:not(:disabled) { color: var(--text); }
  .modes button:disabled { opacity: 0.45; }
  .modes button:focus-visible { outline-offset: -4px; border-radius: 12px; }
  .modes button[aria-pressed='true'] { color: var(--on); font-weight: 700; letter-spacing: -0.035em; }
  .row { flex: none; display: grid; grid-template-columns: 74px minmax(0, 1fr); align-items: center; font-size: 13px; color: var(--sub); }
  .row :global(button) { padding: 0 4px; }
  p { font-size: 12px; color: var(--crit); }
  .wait { color: var(--sub); }
  .warn { color: var(--warn); }
</style>
