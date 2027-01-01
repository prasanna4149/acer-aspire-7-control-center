<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Dial from '../art/Dial.svelte';
  import { ghz, gpuRest } from '../format';
  import { SPANS } from '../stores/history';
  import { live } from '../stores/live.svelte';
  import { view } from '../stores/view.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import Meter from './Meter.svelte';
  import TempChart from './TempChart.svelte';

  /** `wide` is only the chart, with its scale and a legend. Otherwise each chip comes with its fan. */
  let { wide = false }: { wide?: boolean } = $props();
  let minutes = $state<number>(5);

  const now = $derived(live.now);
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const chips = $derived([
    { id: 'cpu', fanName: strings.cpuFan, fan: now?.fans?.cpu, load: now?.cpu, rest: null },
    { id: 'gpu', fanName: strings.gpuFan, fan: now?.fans?.gpu, load: gpu, rest: gpuRest(now?.gpu) },
  ] as const);
</script>

{#snippet picker()}
  <div class="pick">
    {#if wide}<span><i class="cpu"></i>CPU</span><span><i class="gpu"></i>GPU</span>{/if}
    <select bind:value={minutes} aria-label={strings.chartSpan}>{#each SPANS as n (n)}<option value={n}>{strings.minutes(n)}</option>{/each}</select>
  </div>
{/snippet}
{#snippet more()}<button class="icon-btn more" aria-label={strings.openPage(strings.titles.cooling)} title={strings.openPage(strings.titles.cooling)} onclick={() => view.open('cooling')}><ArrowUpRight size={18} strokeWidth={1.75} /></button>{/snippet}

<div class="card">
  <Card title={wide ? strings.temperatures : strings.heatAndFans} aside={wide ? picker : more}>
    {#if !wide}
      <div class="chips">
        {#each chips as { id, fanName, fan, load, rest } (id)}
          <div>
            <Dial kind={id} temp={fan?.temp_c ?? null} note={load ? `${load.load_pct}% · ${ghz(load.clock_mhz)}` : ''} {rest} />
            <p><span>{fanName}</span><b>{fan ? fan.fan_rpm.toLocaleString('en-US') : strings.noData}</b>{#if fan}<small>rpm</small>{/if}</p>
            <Meter value={fan?.duty_pct} tone="var(--{id})" height={8} />
          </div>
        {/each}
      </div>
      <div class="bar"><h3>{strings.history}</h3>{@render picker()}</div>
    {/if}
    <div class={['chart', { wide }]}><TempChart history={live.history} {minutes} /></div>
  </Card>
</div>

<style>
  .card { flex: 1 1 0; display: flex; min-width: 0; min-height: 0; }
  .card > :global(article) { flex: 1; }
  .chips { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-top: 4px; }
  .chips > div { min-width: 0; }
  p { display: flex; align-items: baseline; margin: clamp(4px, 1.2vh, 12px) 0 6px; white-space: nowrap; }
  p span { margin-right: auto; font-size: 12px; color: var(--sub); }
  b { font: 600 20px/1 var(--font-num); font-variant-numeric: tabular-nums; }
  small { margin-left: 4px; font-size: 12px; color: var(--muted); }
  .bar { display: flex; align-items: center; justify-content: space-between; margin-top: clamp(8px, 2vh, 20px); padding-top: clamp(4px, 1.2vh, 12px); border-top: 1px solid var(--line); }
  h3 { font-size: 13px; color: var(--sub); }
  .chart { flex: 1 1 0; display: flex; min-height: 0; }
  .chart.wide { margin-top: 8px; }
  .more { width: 32px; height: 32px; margin: -4px -8px -4px 0; }
  .pick { display: flex; align-items: center; gap: 16px; margin-right: -8px; font-size: 13px; color: var(--sub); }
  .pick span { display: flex; align-items: center; gap: 8px; }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  select { height: 28px; padding: 0 30px 0 10px; border-radius: 8px; background: none; color: var(--sub); font-size: 13px; line-height: 28px; }
  select:hover { background: var(--raised); color: var(--text); }
</style>
