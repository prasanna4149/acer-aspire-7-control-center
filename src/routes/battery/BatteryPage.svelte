<script lang="ts">
  import Plug from '@lucide/svelte/icons/plug';
  import { drawPart } from '../../lib/art/models/parts';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Meter from '../../lib/components/Meter.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Stat from '../../lib/components/Stat.svelte';
  import { batteryHealth, batteryState, batteryTime, wh } from '../../lib/format';
  import * as ipc from '../../lib/ipc';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';
  import GpuApps from './GpuApps.svelte';
  import HealthChart from './HealthChart.svelte';

  const pose = new Pose([0.3, 0.8]);
  const battery = $derived(live.now?.battery ?? null);
  const limit = $derived(live.now?.charge_limit ?? null);

  const time = $derived(batteryTime(live.now));
  const once = $derived(settings.config?.charge_once ?? null);
  let days = $state.raw<ipc.BatteryDay[]>([]);
  void ipc.getBatteryDays().then((kept) => (days = kept), () => undefined);
  const chargeOnce = (on: boolean) => void settings.write('charging', () => ipc.setChargeOnce(on));

  const KINDS = ['full', 'recommended', 'custom'] as const;
  /** Open until Full or Recommended is chosen, also when the values are still the recommended ones. */
  let choosing = $state(false);
  const recommended = $derived(!!limit?.on && limit.start_pct === 70 && limit.stop_pct === 80);
  const chosen = $derived(
    limit === null || once ? null : choosing ? 'custom' : !limit.on ? 'full' : recommended ? 'recommended' : 'custom',
  );
  function choose(kind: (typeof KINDS)[number]) {
    choosing = kind === 'custom';
    if (kind === 'full') controls.setChargeLimit(null);
    if (kind === 'recommended') controls.setChargeLimit([70, 80]);
  }
  const percent = (list: number[], blocked: (n: number) => boolean) => list.map((id) => ({ id, name: `${id}%`, disabled: blocked(id) }));
  const health = $derived(batteryHealth(battery));
  const tone = $derived(battery?.charging ? 'var(--ok)' : battery && battery.level_pct <= 20 ? 'var(--warn)' : 'var(--accent)');
  const energy = (mwh: number | null) => mwh !== null && wh(mwh);
</script>

<PageHead title={strings.titles.battery} />
{#if battery}
  <section style:--tone={tone}>
    <div class="level">
      <strong><span class="sr">{strings.batteryLevel}</span>{battery.level_pct}<small>%</small></strong>
      <p>{#if battery.plugged_in}<Plug size={18} strokeWidth={1.75} />{/if}{batteryState(battery)}{#if time}<span class="time">{time}</span>{/if}</p>
    </div>
    <div class="model"><Turntable label={strings.batteryModel} {pose} draw={(ctx) => drawPart(ctx, 'battery', pose.shot, battery.level_pct)} /></div>
    <div class="facts">
      <Stat label={strings.stored} value={energy(battery.stored_mwh)} unit="Wh" />
      <Stat label={strings.voltage} value={battery.voltage_mv !== null && (battery.voltage_mv / 1000).toFixed(1)} unit="V" />
      <Stat label={strings.batteryPower} value={battery.rate_mw !== null && (battery.rate_mw / 1000).toFixed(1)} unit="W" />
    </div>
  </section>
  <div class="charge">
    <Meter value={battery.level_pct} {tone} height={56} flow={battery.charging} />
    {#if limit?.on}
      <i class="zone" style:left="{limit.start_pct}%" style:width="{limit.stop_pct - limit.start_pct}%"></i>
      <span style:left="{limit.start_pct}%">{strings.start} {limit.start_pct}%</span><span class="end" style:left="{limit.stop_pct}%">{strings.stop} {limit.stop_pct}%</span>
    {/if}
    <div class="scale" aria-hidden="true">{#each [0, 25, 50, 75, 100] as n (n)}<small>{n}%</small>{/each}</div>
  </div>
  <Notice />
  <div class="cards">
    <Card title={strings.chargingLimits}>
      {#if limit}
        <div class="limits" role="group" aria-label={strings.chargingLimits}>
          {#each KINDS as kind (kind)}
            <button aria-pressed={chosen === kind} onclick={() => choose(kind)}><b>{strings.limits[kind].name}</b><small>{strings.limits[kind].text}</small></button>
          {/each}
        </div>
        {#if once}<div class="once"><p>{strings.chargeOnceOn(once.start, once.stop)}</p><button class="btn" onclick={() => chargeOnce(false)}>{strings.chargeOnceStop}</button></div>
        {:else if limit.on}<div class="once"><p>{strings.chargeOnceWhy}</p><button class="btn" onclick={() => chargeOnce(true)}>{strings.chargeOnce}</button></div>{/if}
        {#if chosen === 'custom'}
          <div class="custom">
            <span>{strings.startBelow}</span>
            <Segment label={strings.startBelow} options={percent(limit.starts, (n) => n >= limit.stop_pct)} value={limit.start_pct} choose={(n) => controls.setChargeLimit([n, limit.stop_pct])} />
            <span>{strings.stopAt}</span>
            <Segment label={strings.stopAt} options={percent(limit.stops, (n) => n <= limit.start_pct)} value={limit.stop_pct} choose={(n) => controls.setChargeLimit([limit.start_pct, n])} />
          </div>
        {/if}
      {:else}<p class="none">{strings.noData}</p>{/if}
    </Card>
    <Card title={strings.batteryHealth}>
      <div class="health">
        <Stat value={health} unit="%" size={44} note={strings.ofOriginalShort} />
        <div>
          <p>{strings.current}<b>{energy(battery.full_mwh) ? `${energy(battery.full_mwh)} Wh` : strings.noData}</b></p>
          <Meter value={health} height={8} />
          <p>{strings.whenNew}<b>{energy(battery.design_mwh) ? `${energy(battery.design_mwh)} Wh` : strings.noData}</b></p>
          <Meter value={100} tone="var(--muted)" height={8} />
        </div>
      </div>
      {#if days.length > 1}<HealthChart {days} />{:else}<p class="none">{strings.healthStarts}</p>{/if}
    </Card>
    <div class="apps"><GpuApps /></div>
  </div>
{:else if live.now}<p>{strings.noData}</p>{/if}

<style>
  section { position: relative; isolation: isolate; flex: 1 0 auto; display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 24px; height: clamp(190px, 36vh, 420px); margin-top: -12px; }
  section::before { content: ''; position: absolute; inset: -40px 0; z-index: -1; background: radial-gradient(ellipse 36% 46% at 54% 52%, color-mix(in srgb, var(--tone) 24%, transparent), transparent); }
  strong { display: block; font: 600 clamp(120px, 26vh, 260px)/0.82 var(--font-num); font-variant-numeric: tabular-nums; letter-spacing: -0.02em; transform: skewX(-8deg); transform-origin: 0 100%; color: transparent; background: linear-gradient(180deg, color-mix(in srgb, var(--tone) 25%, var(--text)) 12%, var(--tone) 92%); background-clip: text; padding: 0 0.06em 0.04em 0; }
  strong small { margin-left: 0.06em; font-size: 0.36em; letter-spacing: 0; }
  .level p { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin: 14px 0 0 4px; font-size: 16px; color: var(--sub); }
  .level p :global(svg) { color: var(--tone); }
  .model { position: relative; height: 100%; min-width: 0; }
  .facts { display: grid; gap: clamp(10px, 2.4vh, 24px); min-width: 116px; }
  .charge { position: relative; padding-top: 22px; --pieces: repeating-linear-gradient(108deg, #000 0 15px, #0000 15.6px 19.4px, #000 20px); }
  .charge > span { position: absolute; top: 0; translate: -100%; padding-right: 6px; font-size: 12px; line-height: 16px; color: var(--sub); white-space: nowrap; }
  .charge > .end { translate: 0; padding: 0 0 0 6px; }
  .zone { position: absolute; top: 4px; bottom: 22px; border: solid var(--ok); border-width: 0 2px; }
  .zone::before { content: ''; position: absolute; inset: 7px 0 auto; height: 3px; background: var(--ok); }
  .scale { display: flex; justify-content: space-between; margin-top: 6px; font-size: 12px; line-height: 16px; color: var(--muted); }
  .scale small { font-size: inherit; }
  .cards { display: grid; grid-template-columns: minmax(0, 1.7fr) minmax(300px, 1fr); gap: var(--gap); }
  .limits { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; margin-top: 14px; }
  .limits button { position: relative; flex-direction: column; align-items: flex-start; justify-content: flex-start; gap: 4px; padding: 14px 16px 14px 24px; text-align: left; border-radius: 12px; background: var(--raised); color: var(--sub); }
  .limits button:hover { background: var(--elevated); color: var(--text); }
  .limits button[aria-pressed='true'] { color: var(--text); background: color-mix(in srgb, var(--accent) 15%, var(--raised)); }
  .limits button[aria-pressed='true']::before { content: ''; position: absolute; left: 10px; top: 14px; width: 4px; height: 20px; border-radius: 1px; background: var(--accent); transform: skewX(-18deg); }
  .limits b { font-family: var(--font-title); }
  .limits small { font-size: 12px; line-height: 1.4; color: var(--muted); }
  .custom { display: grid; grid-template-columns: auto 1fr; align-items: center; gap: 10px 18px; margin-top: 14px; font-size: 13px; color: var(--sub); }
  .health { flex: 1; display: grid; grid-template-columns: auto 1fr; align-items: center; gap: 28px; margin-top: 8px; }
  .health p { display: flex; justify-content: space-between; margin: 10px 0 6px; font-size: 12px; color: var(--sub); }
  .health p b { font: 600 16px/1.2 var(--font-num); color: var(--text); }
  .none { margin-top: 12px; font-size: 12px; color: var(--muted); }
  .time { color: var(--text); }
  .once { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-top: 14px; font-size: 13px; color: var(--sub); }
  .once button { flex: none; }
  .apps { grid-column: 1 / -1; display: grid; }
  @media (max-width: 1160px) { .cards { grid-template-columns: 1fr; } }
</style>
