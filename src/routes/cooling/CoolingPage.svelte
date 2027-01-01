<script lang="ts">
  import ChartLine from '@lucide/svelte/icons/chart-line';
  import Fan from '@lucide/svelte/icons/fan';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import CoolingModel from '../../lib/art/CoolingModel.svelte';
  import Rotor from '../../lib/art/Rotor.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Later from '../../lib/components/Later.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import Rows from '../../lib/components/Rows.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { getFanCurve, type CurvePoint } from '../../lib/ipc';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';

  const fans = $derived(live.now?.fans ?? null);
  const curve = getFanCurve();
  const rows = (points: CurvePoint[]) => points.map((p, i) => [strings.point(i + 1), strings.curveAt(p.temp_c, p.duty_pct)] as const);
</script>

<div class="grid">
  <TempCard wide />
  <Card title={strings.fans} Icon={Fan}>
    <div class="model"><CoolingModel /></div>
    <div class="fans"><Rotor kind="cpu" fan={fans?.cpu ?? null} /><Rotor kind="gpu" fan={fans?.gpu ?? null} /></div>
  </Card>
</div>
<Notice />
<div class="grid under">
  <Card title={strings.fanMode} Icon={SlidersHorizontal}>
    <div class="segment" role="group" aria-label={strings.fanMode}>
      {#each ['automatic', 'maximum', 'custom'] as const as mode (mode)}
        <button aria-pressed={controls.fanMode === mode} onclick={() => controls.setFanMode(mode)}>{strings.fanModes[mode]}</button>
      {/each}
    </div>
  </Card>
  <Card title={strings.storedCurve} Icon={ChartLine}>
    <p>{strings.curveWhy}</p>
    {#await curve then { cpu, gpu }}
      <div class="fans">
        <div><h3>{strings.cpuFan}</h3><Rows rows={rows(cpu)} /></div>
        <div><h3>{strings.gpuFan}</h3><Rows rows={rows(gpu)} /></div>
      </div>
    {:catch}<p>{strings.curveFailed}</p>{/await}
    <Later text={strings.curveLater} />
  </Card>
</div>

<style>
  .grid { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(330px, 1fr); gap: var(--gap); height: clamp(420px, 66vh, 720px); }
  .under { flex: none; height: auto; }
  .model { position: relative; flex: 1; min-height: 120px; margin: 8px 0; }
  .fans { display: grid; grid-template-columns: 1fr 1fr; gap: 0 24px; }
  .segment { align-self: flex-start; margin-top: 12px; }
  h3 { margin-top: 18px; font-size: 14px; }
  p { margin-top: 4px; color: var(--muted); }
</style>
