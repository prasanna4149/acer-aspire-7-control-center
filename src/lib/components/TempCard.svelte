<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Dial from '../art/Dial.svelte';
  import Glide from '../art/Glide.svelte';
  import { ghz, gpuRest } from '../format';
  import { getDays } from '../ipc';
  import { CHARTS, SPANS, extremes, isLong, type Sample, type Show } from '../stores/history';
  import { live } from '../stores/live.svelte';
  import { view } from '../stores/view.svelte';
  import { strings } from '../strings';
  import Card from './Card.svelte';
  import Meter from './Meter.svelte';
  import Segment from './Segment.svelte';
  import TempChart from './TempChart.svelte';

  /** `wide` is only the chart. Otherwise the two chips with their fans come first. */
  let { wide = false }: { wide?: boolean } = $props();
  let minutes = $state<number>(5);
  let show = $state<Show>('temp');
  const SHOWS = (['temp', 'load', 'power', 'fan'] as const).map((id) => ({ id, name: strings.charts[id] }));

  /** A long span comes from the file of the backend, which gets a line every minute. */
  let days = $state.raw<Sample[]>([]);
  $effect(() => {
    if (!isLong(minutes)) return;
    const wanted = minutes;
    const read = () => getDays(wanted / 1440).then((samples) => { if (minutes === wanted) days = samples; }, () => undefined);
    days = [];
    void read();
    const timer = setInterval(read, 60_000);
    return () => clearInterval(timer);
  });
  const history = $derived(isLong(minutes) ? days : live.history);

  const now = $derived(live.now);
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const shown = $derived.by(() => {
    const from = (history.at(-1)?.time ?? 0) - minutes * 60_000;
    const recent = history.filter((s) => s.time >= from);
    const { text, ...keys } = CHARTS[show];
    return (['cpu', 'gpu'] as const).map((id) => ({ id, text, values: extremes(recent, keys[id]) }));
  });
  const chips = $derived([
    { id: 'cpu', fanName: strings.cpuFan, fan: now?.fans?.cpu, load: now?.cpu, rest: null },
    { id: 'gpu', fanName: strings.gpuFan, fan: now?.fans?.gpu, load: gpu, rest: gpuRest(now?.gpu) },
  ] as const);
</script>

{#snippet picker()}
  <div class="pick">
    <select bind:value={minutes} aria-label={strings.chartSpan}>{#each SPANS as n (n)}<option value={n}>{strings.spanName(n)}</option>{/each}</select>
  </div>
{/snippet}
{#snippet more()}<button class="icon-btn more" aria-label={strings.openPage(strings.titles.cooling)} title={strings.openPage(strings.titles.cooling)} onclick={() => view.open('cooling')}><ArrowUpRight size={18} strokeWidth={1.75} /></button>{/snippet}

{#snippet switcher()}<Segment label={strings.chartShows} options={SHOWS} value={show} choose={(id) => (show = id)} />{/snippet}
{#snippet chart()}
  <div class="chart">{#if isLong(minutes) && days.length < 2}<p class="empty">{strings.noHistory}</p>{:else}<TempChart {history} {minutes} {show} />{/if}</div>
  <div class="sums">
    {#each shown as { id, text, values } (id)}
      <p><i class={id}></i><span>{strings.parts[id]}</span>{#if values}<small>{strings.highest}</small><b>{text(values.max)}</b><small>{strings.average}</small><b>{text(values.average)}</b>{:else}<small>{strings.noData}</small>{/if}</p>
    {/each}
  </div>
{/snippet}

{#if !wide}
  <Card title={strings.heatAndFans} aside={more}>
    <div class="chips">
      {#each chips as { id, fanName, fan, load, rest } (id)}
        <div>
          <Dial kind={id} temp={fan?.temp_c ?? null} note={load ? ghz(load.clock_mhz) : ''} {rest} />
          <p><span>{fanName}</span><b>{#if fan}<Glide value={fan.fan_rpm} />{:else}{strings.noData}{/if}</b>{#if fan}<small>rpm</small>{/if}</p>
          <Meter value={fan?.duty_pct} tone="var(--{id})" height={8} />
        </div>
      {/each}
    </div>
  </Card>
{/if}
<div class={['card', { wide }]}>
  <Card title={strings.history} quiet>
    <div class="bar">{@render switcher()}{@render picker()}</div>
    {@render chart()}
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
  .bar { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .chart { flex: 1 1 0; display: flex; min-height: 0; margin-top: clamp(4px, 1.4vh, 12px); }
  .empty { margin: auto; font-size: 13px; white-space: normal; color: var(--muted); }
  .sums { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-top: 8px; }
  .sums p { gap: 5px; margin: 0; }
  .sums i { align-self: center; }
  .sums span { margin-right: auto; }
  .wide .sums span { margin: 0 8px 0 0; }
  .sums small { margin: 0; }
  .sums b { font-size: 16px; }
  @media (max-width: 1360px) {
    .sums span { display: none; }
    .card:not(.wide) .sums { gap: 8px; }
    .card:not(.wide) .sums p { gap: 4px; }
    .card:not(.wide) .sums small { font-size: 11px; }
    .card:not(.wide) .sums b { font-size: 14px; }
  }
  .more { width: 32px; height: 32px; margin: -4px -8px -4px 0; }
  .pick { display: flex; align-items: center; gap: 16px; margin-right: -8px; font-size: 13px; color: var(--sub); }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  select { height: 28px; padding: 0 30px 0 10px; border-radius: 8px; background: none; color: var(--sub); font-size: 13px; line-height: 28px; }
  select:hover { background: var(--raised); color: var(--text); }
</style>
