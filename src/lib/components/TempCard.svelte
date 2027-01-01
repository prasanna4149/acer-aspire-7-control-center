<script lang="ts">
  import Activity from '@lucide/svelte/icons/activity';
  import Dial from '../art/Dial.svelte';
  import { ghz } from '../format';
  import { SPANS } from '../stores/history';
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import TempChart from './TempChart.svelte';

  /** `wide` leaves out the dials and gives the chart its scale and a legend. */
  let { wide = false }: { wide?: boolean } = $props();
  let minutes = $state<number>(5);

  const now = $derived(live.now);
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const note = (load: number, mhz: number) => `${load}% · ${ghz(mhz)}`;
</script>

{#snippet picker()}
  <div class="pick">
    {#if wide}<span><i class="cpu"></i>CPU</span><span><i class="gpu"></i>GPU</span>{/if}
    <select bind:value={minutes} aria-label={strings.chartSpan}>{#each SPANS as n (n)}<option value={n}>{strings.minutes(n)}</option>{/each}</select>
  </div>
{/snippet}

<Card title={strings.temperatures} Icon={Activity} aside={picker}>
  {#if !wide}
    <div class="dials">
      <Dial kind="cpu" temp={now?.fans?.cpu.temp_c ?? null} note={now?.cpu ? note(now.cpu.load_pct, now.cpu.clock_mhz) : ''} />
      <Dial kind="gpu" temp={now?.fans?.gpu.temp_c ?? null} note={gpu ? note(gpu.load_pct, gpu.clock_mhz) : ''} asleep={now?.gpu?.state === 'asleep'} />
    </div>
  {:else}<div class="gap"></div>{/if}
  <TempChart history={live.history} {minutes} scale={wide} />
</Card>

<style>
  .dials { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin: clamp(8px, 1.55vh, 20px) 0; }
  .gap { height: 18px; }
  .pick { display: flex; align-items: center; gap: 14px; font-size: 12px; color: var(--sub); }
  .pick span { display: flex; align-items: center; gap: 7px; }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  select { padding: 2px 0; border: 0; background: transparent; color: var(--muted); font: 12px var(--font-body); cursor: pointer; }
  select:hover { color: var(--text); }
  option { background: var(--panel); color: var(--text); }
</style>
