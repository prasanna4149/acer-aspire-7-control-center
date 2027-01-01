<script lang="ts">
  import Fan from '@lucide/svelte/icons/fan';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import CoolingModel from '../../lib/art/CoolingModel.svelte';
  import Rotor from '../../lib/art/Rotor.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';
  import CurveEditor from './CurveEditor.svelte';

  const fans = $derived(live.now?.fans ?? null);
</script>

<div class="grid">
  <TempCard wide />
  <Card title={strings.fans} Icon={Fan}>
    <div class="model"><CoolingModel /></div>
    <div class="fans"><Rotor kind="cpu" fan={fans?.cpu ?? null} /><Rotor kind="gpu" fan={fans?.gpu ?? null} /></div>
  </Card>
</div>
<Notice />
<Card title={strings.fanMode} Icon={SlidersHorizontal}>
  <div class="segment" role="group" aria-label={strings.fanMode}>
    {#each ['automatic', 'maximum', 'custom'] as const as mode (mode)}
      <button aria-pressed={controls.fanMode === mode} onclick={() => controls.setFanMode(mode)}>{strings.fanModes[mode]}</button>
    {/each}
  </div>
  <CurveEditor />
</Card>

<style>
  .grid { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(330px, 1fr); gap: var(--gap); height: clamp(420px, 66vh, 720px); }
  .model { position: relative; flex: 1; min-height: 120px; margin: 8px 0; }
  .fans { display: grid; grid-template-columns: 1fr 1fr; gap: 0 24px; }
  .segment { align-self: flex-start; margin-top: 12px; }
</style>
