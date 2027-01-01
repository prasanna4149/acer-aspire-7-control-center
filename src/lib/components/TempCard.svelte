<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Dial from '../art/Dial.svelte';
  import Glide from '../art/Glide.svelte';
  import { ghz, gpuRest } from '../format';
  import { SPANS, extremes } from '../stores/history';
  import { live } from '../stores/live.svelte';
  import { view } from '../stores/view.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import Meter from './Meter.svelte';
  import Segment from './Segment.svelte';
  import TempChart from './TempChart.svelte';

  /** `wide` is only the chart, with its scale and a legend. Otherwise each chip comes with its fan. */
  let { wide = false }: { wide?: boolean } = $props();
  let minutes = $state<number>(5);
  let show = $state<'temp' | 'load'>('temp');
  const SHOWS = [{ id: 'temp', name: strings.temperature }, { id: 'load', name: strings.load }] as const;

  const now = $derived(live.now);
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const shown = $derived.by(() => {
    const from = (live.history.at(-1)?.time ?? 0) - minutes * 60_000;
    const recent = live.history.filter((s) => s.time >= from);
    const unit = show === 'temp' ? '°' : '%';
    return (['cpu', 'gpu'] as const).map((id) => ({ id, unit, values: extremes(recent, show === 'temp' ? `${id}Temp` : `${id}Load`) }));
  });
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
            <Dial kind={id} temp={fan?.temp_c ?? null} note={load ? ghz(load.clock_mhz) : ''} {rest} />
            <p><span>{fanName}</span><b>{#if fan}<Glide value={fan.fan_rpm} />{:else}{strings.noData}{/if}</b>{#if fan}<small>rpm</small>{/if}</p>
            <Meter value={fan?.duty_pct} tone="var(--{id})" height={8} />
          </div>
        {/each}
      </div>
      <div class="bar"><Segment label={strings.chartShows} options={SHOWS} value={show} choose={(id) => (show = id)} />{@render picker()}</div>
    {/if}
    <div class={['chart', { wide }]}><TempChart history={live.history} {minutes} {show} /></div>
    {#if !wide}
      <div class="sums">
        {#each shown as { id, unit, values } (id)}
          <p><i class={id}></i><span>{strings.parts[id]}</span>{#if values}<small>{strings.highest}</small><b>{values.max}{unit}</b><small>{strings.average}</small><b>{values.average}{unit}</b>{:else}<small>{strings.noData}</small>{/if}</p>
        {/each}
      </div>
    {/if}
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
  .chart { flex: 1 1 0; display: flex; min-height: 0; margin-top: clamp(4px, 1.4vh, 12px); }
  .chart.wide { margin-top: 8px; }
  .sums { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-top: 8px; }
  .sums p { gap: 5px; margin: 0; }
  .sums i { align-self: center; }
  .sums span { margin-right: auto; }
  .sums small { margin: 0; }
  .sums b { font-size: 16px; }
  @media (max-width: 1360px) { .sums span { display: none; } }
  .more { width: 32px; height: 32px; margin: -4px -8px -4px 0; }
  .pick { display: flex; align-items: center; gap: 16px; margin-right: -8px; font-size: 13px; color: var(--sub); }
  .pick span { display: flex; align-items: center; gap: 8px; }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  select { height: 28px; padding: 0 30px 0 10px; border-radius: 8px; background: none; color: var(--sub); font-size: 13px; line-height: 28px; }
  select:hover { background: var(--raised); color: var(--text); }
</style>
