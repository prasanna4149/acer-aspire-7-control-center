<script lang="ts">
  import AppWindow from '@lucide/svelte/icons/app-window';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import Copy from '@lucide/svelte/icons/copy';
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import HardDrive from '@lucide/svelte/icons/hard-drive';
  import MemoryStick from '@lucide/svelte/icons/memory-stick';
  import Monitor from '@lucide/svelte/icons/monitor';
  import { drawPart } from '../../lib/art/models/parts';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Stat from '../../lib/components/Stat.svelte';
  import { batteryHealth, chipName, ghz, gpuRest, wh } from '../../lib/format';
  import type { System } from '../../lib/ipc';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { isNvidia, memoryGb, system } from '../../lib/stores/system';
  import { strings } from '../../lib/strings';
  import { describe, makerName } from './describe';

  let copyText = $state<string>(strings.copyDetails);

  const now = $derived(live.now);
  const battery = $derived(now?.battery ?? null);
  const health = $derived(batteryHealth(battery));
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const rest = $derived(gpuRest(now?.gpu));
  const poses = { cpu: new Pose([0.5, 0.78]), gpu: new Pose([-0.5, 0.78]) };
  for (const pose of Object.values(poses)) pose.zoomTo(1.2);
  const shortName = (name: string) => name.replace(/\((R|TM)\)/gi, '');

  const chips = $derived.by(() => (s: System) => {
    const other = s.graphics.find((g) => !isNvidia(g));
    return [
      { id: 'cpu', kind: strings.processor, name: chipName(s.cpu.name), note: strings.coresAndThreads(s.cpu.cores.reduce((a, b) => a + b, 0), s.cpu.threads), temp: now?.fans?.cpu.temp_c, load: now?.cpu?.load_pct, clock: now?.cpu?.clock_mhz, power: now?.cpu?.power_w, rest: null },
      { id: 'gpu', kind: strings.graphics, name: chipName(s.graphics.find(isNvidia)?.name ?? '') || strings.noData, note: other ? strings.alsoHas(shortName(other.name)) : '', temp: now?.fans?.gpu.temp_c, load: gpu?.load_pct, clock: gpu?.clock_mhz, power: gpu?.power_w, rest },
    ] as const;
  });
  type Row = { Icon: typeof Copy; name: string; value: string; note: string; state: string; good?: boolean; acer?: boolean };
  const rows = $derived.by(() => (s: System): Row[] => {
    const sticks = s.memory.sticks;
    const screen = s.display;
    return [
      { Icon: MemoryStick, name: strings.memory, value: `${memoryGb(s)} GB ${sticks[0]?.kind ?? ''}`, note: sticks.map((m) => `${m.size_gb} GB ${makerName(m.maker)}`).join(' + '), state: [sticks[0] && strings.speedMts(sticks[0].speed_mts), strings.slots(sticks.length, s.memory.slots)].filter(Boolean).join(' · ') },
      ...s.drives.map((d, i) => ({ Icon: HardDrive, name: strings.drive(i + 1), value: `${d.size_gb} GB`, note: d.name, state: d.health ? `${d.health.healthy ? strings.healthy : strings.needsAttention} · ${d.health.temp_c} °C · ${strings.wear(d.health.wear_pct)}` : strings.noData, good: d.health?.healthy })),
      { Icon: Monitor, name: strings.display, value: screen ? strings.hz(screen.refresh_hz) : strings.noData, note: screen ? strings.screenOf(screen.width, screen.height) : '', state: screen ? screen.rates.map(strings.hz).join(', ') : '' },
      { Icon: BatteryMedium, name: strings.titles.battery, value: battery?.full_mwh ? `${wh(battery.full_mwh)} Wh` : strings.noData, note: battery?.design_mwh && battery.voltage_mv ? strings.batteryOf((battery.voltage_mv / 1000).toFixed(1), wh(battery.design_mwh)) : '', state: health === null ? '' : `${health}% ${strings.health.toLowerCase()}` },
      { Icon: AppWindow, name: strings.software, value: s.windows.replace(/^.*?Windows/, 'Windows'), note: '', state: strings.bios(s.bios), acer: now?.known_laptop },
    ];
  });

  async function copy(s: System) {
    try {
      await navigator.clipboard.writeText(describe(s, battery));
      copyText = strings.copied;
    } catch {
      copyText = strings.copyFailed;
    }
    setTimeout(() => (copyText = strings.copyDetails), 2000);
  }
</script>

{#await system() then s}
  <PageHead title={strings.titles.system} state="{s.maker} {s.model}">
    <button class="btn copy" onclick={() => copy(s)}><Copy size={16} strokeWidth={1.75} /><span role="status">{copyText}</span></button>
  </PageHead>
  <div class="chips">
    {#each chips(s) as chip (chip.id)}
      <article class={chip.id}>
        <div class="model"><Turntable label={strings.chipModel(chip.name)} pose={poses[chip.id]} draw={(ctx) => drawPart(ctx, chip.id, poses[chip.id].shot)} /></div>
        <div class="text">
          <span>{chip.kind}</span><h2>{chip.name}</h2><p>{chip.note}</p>
          {#if chip.rest}<div class="facts"><Stat label={strings.temperature} value={chip.rest} /></div>
          {:else}
            <div class="facts">
              <Stat label={strings.temperature} value={chip.temp} unit="°C" />
              <Stat label={strings.load} value={chip.load} unit="%" />
              <Stat label={strings.clock} value={chip.clock !== undefined && ghz(chip.clock).split(' ')[0]} unit={chip.clock !== undefined ? ghz(chip.clock).split(' ')[1] : ''} />
              <Stat label={strings.power} value={chip.power != null && strings.watts(chip.power).split(' ')[0]} unit="W" />
            </div>
          {/if}
        </div>
      </article>
    {/each}
  </div>
  <dl>
    {#each rows(s) as { Icon, name, value, note, state, good, acer } (name)}
      <div><dt><i><Icon size={18} strokeWidth={1.75} /></i>{name}</dt><dd class="value">{value}</dd><dd title={note}>{note}</dd><dd class={{ good, bad: good === false }}>{state}{#if acer}<button class="link" title={strings.acerSupportWhy} onclick={() => settings.open('acer_support')}>{strings.acerSupport}<ExternalLink size={14} strokeWidth={1.75} /></button>{/if}</dd></div>
    {/each}
  </dl>
  <Notice />
{:catch}
  <PageHead title={strings.titles.system} />
  <p>{strings.systemFailed}</p>
{/await}

<style>
  .copy { min-width: 144px; }
  .chips { flex: 1 0 auto; display: grid; grid-template-columns: 1fr 1fr; gap: var(--gap); min-height: clamp(230px, 40vh, 460px); }
  article { --tone: var(--cpu); position: relative; isolation: isolate; display: grid; grid-template-columns: minmax(0, 1fr) auto; overflow: hidden; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  .gpu { --tone: var(--gpu); }
  article::before { content: ''; position: absolute; inset: 0; z-index: -1; background: radial-gradient(ellipse 50% 70% at 30% 50%, color-mix(in srgb, var(--tone) 30%, transparent), transparent); }
  .model { position: relative; min-width: 0; margin: -6px -30px -6px -10px; }
  .text { z-index: 1; display: flex; flex-direction: column; justify-content: center; max-width: 300px; padding: var(--pad); pointer-events: none; }
  .text > span { font-size: 13px; color: color-mix(in srgb, var(--tone) 74%, var(--text)); }
  h2 { font: 600 clamp(28px, 2.7vw, 44px)/1.05 var(--font-num); letter-spacing: 0; }
  p { margin-top: 6px; font-size: 12px; color: var(--muted); }
  .facts { display: grid; grid-template-columns: repeat(2, max-content); gap: 14px 32px; margin-top: clamp(14px, 3vh, 32px); }
  dl { padding: 6px var(--pad); border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  dl > div { display: grid; grid-template-columns: 1fr 1.5fr 1.6fr 1.6fr; align-items: center; gap: 16px; min-height: 52px; }
  dl > div + div { border-top: 1px solid var(--line); }
  dt { display: flex; align-items: center; gap: 12px; color: var(--sub); }
  dt i { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; background: color-mix(in srgb, var(--accent) 13%, var(--raised)); color: color-mix(in srgb, var(--accent) 80%, var(--text)); }
  dd { overflow: hidden; font-size: 13px; color: var(--muted); text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
  dd:last-child { text-align: right; color: var(--sub); }
  .value { font: 600 18px/1.2 var(--font-num); color: var(--text); }
  .link { min-height: 32px; gap: 6px; margin-left: 8px; padding: 0 8px; border-radius: var(--small); color: var(--text); }
  .link:hover { background: var(--raised); }
  dd.good { color: var(--ok); }
  dd.bad { color: var(--crit); }
  @media (max-width: 1160px) { article { grid-template: minmax(90px, 1fr) auto / 1fr; } .text { padding-top: 0; } .model { margin: 0; } .facts { gap: 8px 16px; margin-top: 10px; } }
</style>
