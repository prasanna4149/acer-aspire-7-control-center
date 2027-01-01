<script lang="ts">
  import Activity from '@lucide/svelte/icons/activity';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import Plug from '@lucide/svelte/icons/plug';
  import { drawPart } from '../../lib/art/models/parts';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Facts from '../../lib/components/Facts.svelte';
  import Later from '../../lib/components/Later.svelte';
  import { batteryHealth, batteryState, wh } from '../../lib/format';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';

  const pose = new Pose([0.28, 0.95]);
  const battery = $derived(live.now?.battery ?? null);
  const stop = $derived(live.now?.charge_stop_pct ?? null);
  const health = $derived(batteryHealth(battery));
  const energy = (mwh: number | null) => (mwh === null ? strings.noData : `${wh(mwh)} Wh`);
</script>

{#if battery}
  <Card title={strings.batteryLevel} Icon={BatteryMedium}>
    {#snippet aside()}<span class={{ state: true, plugged: battery.plugged_in }}>{#if battery.plugged_in}<Plug size={16} strokeWidth={1.75} />{/if}{batteryState(battery)}</span>{/snippet}
    <div class="head">
      <strong>{battery.level_pct}<small>%</small></strong>
      <div class="model"><Turntable label={strings.batteryModel} {pose} draw={(ctx) => drawPart(ctx, 'battery', pose.shot, battery.level_pct)} /></div>
      <Facts facts={[
        [strings.stored, energy(battery.stored_mwh)],
        [strings.voltage, battery.voltage_mv === null ? strings.noData : `${(battery.voltage_mv / 1000).toFixed(1)} V`],
        [strings.batteryPower, battery.rate_mw === null ? strings.noData : `${(battery.rate_mw / 1000).toFixed(1)} W`],
        [strings.chargeLimit, stop === null ? strings.noData : `${stop}%`],
      ]} />
    </div>
    <div class="cells" aria-hidden="true">
      {#each { length: 100 }, i (i)}<i class={{ on: i < battery.level_pct }}></i>{/each}
      {#if stop !== null && stop < 100}<span style:left="{stop}%">{strings.stop}</span>{/if}
    </div>
    <div class="scale" aria-hidden="true">{#each [0, 25, 50, 75, 100] as n (n)}<span>{n}%</span>{/each}</div>
  </Card>
  <Card title={strings.batteryHealth} Icon={Activity} aside={health === null ? strings.noData : strings.ofOriginal(health)}>
    <div class="health">
      <span>{strings.whenNew}</span><div><i class="new" style:width="100%"></i></div><b>{energy(battery.design_mwh)}</b>
      <span>{strings.current}</span><div><i style:width="{health ?? 0}%"></i></div><b>{energy(battery.full_mwh)}</b>
    </div>
  </Card>
  <Later text={strings.limitLater} />
{:else if live.now}<p>{strings.noData}</p>{/if}

<style>
  .state { display: flex; align-items: center; gap: 6px; font-size: 12px; color: var(--sub); }
  .plugged { color: var(--ok); }
  .head { display: flex; align-items: center; justify-content: space-between; gap: 24px; margin: clamp(12px, 2vh, 30px) 0; }
  strong { font: 700 clamp(64px, 6.5vw, 96px)/1 var(--font-title); letter-spacing: -0.07em; font-variant-numeric: tabular-nums; }
  strong small { margin-left: 5px; font-size: 0.55em; color: var(--muted); }
  .model { position: relative; flex: 0 1 32%; height: clamp(100px, 18vh, 200px); }
  .cells { position: relative; display: flex; gap: clamp(1px, 0.3vw, 5px); height: clamp(64px, 12vh, 142px); margin-top: 20px; }
  .cells i { flex: 1; border-radius: 3px; background: var(--raised); }
  .cells .on { background: linear-gradient(180deg, color-mix(in srgb, var(--accent) 78%, #fff), var(--accent)); }
  .cells span { position: absolute; top: -20px; bottom: -6px; padding-right: 6px; border-right: 1px solid var(--text); translate: -100%; font: 11px/1 var(--font-mono); color: var(--sub); }
  .scale { display: flex; justify-content: space-between; margin-top: 12px; font-size: 12px; color: var(--muted); }
  .health { display: grid; grid-template-columns: 100px 1fr 70px; align-items: center; gap: 14px 12px; margin-top: 16px; color: var(--sub); }
  .health b { text-align: right; color: var(--text); }
  .health div { height: 8px; border-radius: 10px; background: var(--raised); }
  .health i { display: block; height: 100%; border-radius: inherit; background: var(--accent); }
  .health .new { background: var(--muted); }
</style>
