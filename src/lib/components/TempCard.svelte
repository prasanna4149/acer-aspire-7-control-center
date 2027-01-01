<script lang="ts">
  import Dial from '../art/Dial.svelte';
  import { ghz, gpuRest } from '../format';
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

<div class={['card', { wide }]}><Card title={strings.temperatures} aside={picker}>
  {#if !wide}
    <div class="dials">
      <Dial kind="cpu" temp={now?.fans?.cpu.temp_c ?? null} note={now?.cpu ? note(now.cpu.load_pct, now.cpu.clock_mhz) : ''} />
      <Dial kind="gpu" temp={now?.fans?.gpu.temp_c ?? null} note={gpu ? note(gpu.load_pct, gpu.clock_mhz) : ''} rest={gpuRest(now?.gpu)} />
    </div>
  {/if}
  <div class="chart"><TempChart history={live.history} {minutes} scale={wide} /></div>
</Card></div>

<style>
  .card { flex: 1 1 0; display: flex; min-width: 0; min-height: 0; }
  .card > :global(article) { flex: 1; }
  .dials { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin: 8px 0; }
  .chart { flex: 1 1 0; display: flex; min-height: 0; margin-top: 8px; }
  .pick { display: flex; align-items: center; gap: 16px; margin: -4px -8px -4px 0; font-size: 13px; color: var(--sub); }
  .pick span { display: flex; align-items: center; gap: 8px; }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  select { height: 32px; padding: 0 30px 0 10px; line-height: 32px; border-radius: 8px; background: none; color: var(--sub); font-size: 13px; }
  /* No room for a chart one can read. */
  @media (max-height: 760px) { .card:not(.wide) .chart, .card:not(.wide) .pick { display: none; } .dials { flex: 1; align-items: center; } }
  select:hover { background: var(--raised); color: var(--text); }
</style>
