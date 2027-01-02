<script lang="ts">
  import Fan from '@lucide/svelte/icons/fan';
  import CoolingModel from '../../lib/art/CoolingModel.svelte';
  import Dial from '../../lib/art/Dial.svelte';
  import Rotor from '../../lib/art/Rotor.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Meter from '../../lib/components/Meter.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { ghz, gpuRest } from '../../lib/format';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';
  import CurveEditor from './CurveEditor.svelte';

  const MODES = (['automatic', 'maximum', 'custom'] as const).map((id) => ({ id, name: strings.fanModes[id] }));

  const now = $derived(live.now);
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const rest = $derived(gpuRest(now?.gpu));
  const parts = $derived([
    { id: 'cpu', name: strings.processor, fan: now?.fans?.cpu, temp: now?.fans?.cpu.temp_c ?? null, rest: null, load: now?.cpu, slow: now?.cpu_held ? strings.cpuHeld : null },
    { id: 'gpu', name: strings.graphics, fan: now?.fans?.gpu, temp: now?.fans?.gpu.temp_c ?? null, rest, load: gpu, slow: gpu?.slow ? strings.gpuSlow[gpu.slow] : null },
  ] as const);
</script>

<PageHead title={strings.titles.cooling} state={controls.fanMode ? strings.fansAre[controls.fanMode] : strings.fansUnknown}>
  <fieldset disabled={live.watchOnly}><div class="modes">
    <button class="btn" disabled={!!now?.full || controls.fanMode === 'maximum'} onclick={() => controls.setFullSpeed(true)}><Fan size={16} strokeWidth={1.75} />{strings.fullStart}</button>
    <Segment label={strings.fanMode} options={MODES} value={controls.fanMode} choose={(mode) => controls.setFanMode(mode)} />
  </div></fieldset>
</PageHead>
<Notice />
<div class="grid">
  <!-- `inert` too: the points of the curve are not form fields. -->
  <fieldset disabled={live.watchOnly} inert={live.watchOnly}><CurveEditor /></fieldset>
  <div class="now">
    {#each parts as { id, name, fan, temp, rest, load, slow } (id)}
      <Card title={name} dot={id} aside={load ? [`${load.load_pct}%`, ghz(load.clock_mhz), load.power_w !== null && strings.watts(load.power_w)].filter(Boolean).join(' · ') : undefined}>
        <div class="part">
          <Dial kind={id} {temp} {rest} note="" />
          <Rotor kind={id} fan={fan ?? null} />
        </div>
        <div class="fan">
          <span><b>{fan ? fan.fan_rpm.toLocaleString('en-US') : strings.noData}</b>{#if fan}<small>rpm</small>{/if}</span><em>{fan ? strings.dutyOf(fan.duty_pct) : ''}</em>
          <Meter value={fan?.duty_pct} tone="var(--{id})" />
        </div>
        {#if slow}<p class="slow" role="status">{slow}</p>{/if}
      </Card>
    {/each}
  </div>
  <div class="history"><TempCard wide /></div>
  <Card title={strings.fansAndPipes}><div class="model"><CoolingModel /></div></Card>
</div>

<style>
  .grid { display: grid; grid-template-columns: minmax(0, 1.9fr) minmax(300px, 1fr); gap: var(--gap); }
  .now { display: grid; gap: var(--gap); }
  .part { --dial: 164px; --wheel: 104px; flex: 1; display: grid; grid-template-columns: 1fr 1fr; align-items: center; justify-items: center; gap: 12px; margin-top: 4px; }
  .part > :global(.dial) { width: 100%; margin-bottom: -20px; }
  .fan { display: grid; grid-template-columns: 1fr auto; align-items: baseline; gap: 8px; margin-top: 8px; }
  .fan > :global(div) { grid-column: span 2; }
  b { font: 600 20px/1 var(--font-num); font-variant-numeric: tabular-nums; }
  small { margin-left: 4px; font-size: 13px; color: var(--muted); }
  em { font-style: normal; font-size: 12px; color: var(--muted); }
  .modes { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; }
  .slow { margin-top: 8px; font-size: 12px; color: var(--warn); }
  .history { display: flex; min-width: 0; height: clamp(240px, 34vh, 340px); }
  .model { position: relative; flex: 1; min-height: 180px; }
</style>
