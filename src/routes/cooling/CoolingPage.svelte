<script lang="ts">
  import Fan from '@lucide/svelte/icons/fan';
  import CoolingModel from '../../lib/art/CoolingModel.svelte';
  import Rotor from '../../lib/art/Rotor.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Later from '../../lib/components/Later.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';
  const fans = $derived(live.now?.fans ?? null);
</script>

<div class="grid">
  <TempCard wide />
  <Card title={strings.fans} Icon={Fan}>
    <div class="model"><CoolingModel /></div>
    <div class="fans"><Rotor kind="cpu" fan={fans?.cpu ?? null} /><Rotor kind="gpu" fan={fans?.gpu ?? null} /></div>
  </Card>
</div>
<Later text={strings.fansLater} />

<style>
  .grid { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(330px, 1fr); gap: var(--gap); height: clamp(420px, 66vh, 720px); }
  .model { position: relative; flex: 1; min-height: 120px; margin: 8px 0; }
  .fans { display: grid; grid-template-columns: 1fr 1fr; }
</style>
