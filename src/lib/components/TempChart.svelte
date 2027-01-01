<script lang="ts">
  import { runs, type Sample } from '../stores/history';
  import { strings } from '../strings';

  interface Props {
    history: Sample[];
    minutes: number;
    /** Also write the temperatures beside the lines of the grid. */
    scale?: boolean;
  }
  let { history, minutes, scale = false }: Props = $props();

  let width = $state(240);
  let height = $state(90);
  let pointer = $state<number | null>(null);

  const BOTTOM = 20;
  const TOP = 6;
  const LOW = 30;
  const HIGH = 100;
  const left = $derived(scale ? 34 : 2);
  const span = $derived(minutes * 60_000);
  const end = $derived(history.at(-1)?.time ?? 0);
  const recent = $derived(history.filter((s) => s.time >= end - span));
  const x = $derived((time: number) => width - 8 - ((end - time) / span) * (width - 8 - left));
  const y = $derived((temp: number) => {
    const share = (Math.max(LOW, Math.min(HIGH, temp)) - LOW) / (HIGH - LOW);
    return height - BOTTOM - share * (height - BOTTOM - TOP);
  });
  const series = $derived(
    (['gpu', 'cpu'] as const).map((kind) => ({
      kind,
      lines: runs(recent, kind === 'cpu' ? 'cpuTemp' : 'gpuTemp').map((run) => {
        const line = run.map((p, i) => `${i ? 'L' : 'M'}${x(p.time).toFixed(1)} ${y(p.value).toFixed(1)}`).join('');
        const floor = height - BOTTOM;
        const [first, last] = [run[0]!, run.at(-1)!];
        return { line, area: `${line}L${x(last.time)} ${floor}L${x(first.time)} ${floor}Z`, last };
      }),
    })),
  );
  const picked = $derived.by(() => {
    const at = pointer;
    if (at === null || !recent.length) return null;
    return recent.reduce((a, b) => (Math.abs(x(b.time) - at) < Math.abs(x(a.time) - at) ? b : a));
  });
  const degrees = (t: number | null) => (t === null ? strings.noData : `${t} °C`);
  const id = $props.id();
</script>

<div class="chart" bind:clientWidth={width} bind:clientHeight={height}>
  <svg {width} {height} role="img" aria-label={strings.tempChart}
    onpointermove={(e) => (pointer = e.offsetX)} onpointerleave={() => (pointer = null)}>
    <defs>
      {#each ['cpu', 'gpu'] as kind (kind)}
        <linearGradient id="{id}-{kind}" x2="0" y2="1"><stop stop-color="var(--{kind})" stop-opacity=".25" /><stop offset="1" stop-color="var(--{kind})" stop-opacity=".01" /></linearGradient>
      {/each}
    </defs>
    {#each [30, 50, 70, 90] as t (t)}
      <line class="grid" x1={left} x2={width} y1={y(t)} y2={y(t)} />
      {#if scale}<text x="0" y={y(t) + 4}>{t}°</text>{/if}
    {/each}
    {#each series as { kind, lines } (kind)}
      {#each lines as l, i (i)}
        <path d={l.area} fill="url(#{id}-{kind})" />
        <path class={['line', kind]} d={l.line} />
        {#if l.last.time === end}
          <circle class={kind} cx={x(end)} cy={y(l.last.value)} r="6.5" opacity=".22" /><circle class={kind} cx={x(end)} cy={y(l.last.value)} r="3.5" />
        {/if}
      {/each}
    {/each}
    <text x={left} y={height - 3}>{strings.minutesAgo(minutes)}</text>
    <text x={width - 4} y={height - 3} text-anchor="end">{strings.now}</text>
    {#if picked}<line class="cursor" x1={x(picked.time)} x2={x(picked.time)} y1={TOP} y2={height - BOTTOM} />{/if}
  </svg>
  {#if picked}
    <div class="tip" style:left="{Math.min(Math.max(x(picked.time), 62), width - 56)}px">
      <span>{new Date(picked.time).toLocaleTimeString()}</span>
      <b><i class="cpu"></i>CPU {degrees(picked.cpuTemp)}</b>
      <b><i class="gpu"></i>GPU {degrees(picked.gpuTemp)}</b>
    </div>
  {/if}
</div>

<style>
  .chart { position: relative; flex: 1 1 0; min-height: clamp(60px, 8.65vh, 116px); }
  svg { position: absolute; inset: 0; display: block; cursor: crosshair; }
  text { font: 10.5px var(--font-body); fill: var(--muted); font-variant-numeric: tabular-nums; }
  .grid { stroke: var(--edge); stroke-width: 0.8; stroke-dasharray: 4 5; }
  .cursor { stroke: var(--sub); stroke-dasharray: 3 3; }
  .line { fill: none; stroke-width: 2.15; stroke-linejoin: round; stroke-linecap: round; }
  .line.cpu { stroke: var(--cpu); }
  .line.gpu { stroke: var(--gpu); }
  circle.cpu { fill: var(--cpu); }
  circle.gpu { fill: var(--gpu); }
  .tip { position: absolute; z-index: 1; top: 0; translate: -50% 0; display: grid; gap: 2px; padding: 7px 11px; border: 1px solid var(--edge); border-radius: 10px; background: var(--raised); box-shadow: 0 8px 18px #0002; font-size: 11px; white-space: nowrap; pointer-events: none; }
  .tip span { color: var(--muted); }
  .tip b { font-weight: 400; }
  i { display: inline-block; width: 7px; height: 7px; margin-right: 6px; border-radius: 50%; }
  i.cpu { background: var(--cpu); }
  i.gpu { background: var(--gpu); }
</style>
