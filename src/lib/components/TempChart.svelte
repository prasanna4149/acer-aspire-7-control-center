<script lang="ts">
  import { calm, runs, type Sample } from '../stores/history';
  import { strings } from '../strings';

  interface Props {
    history: Sample[];
    minutes: number;
    show?: 'temp' | 'load';
  }
  let { history, minutes, show = 'temp' }: Props = $props();

  let width = $state(240);
  let height = $state(90);
  let pointer = $state<number | null>(null);

  const BOTTOM = 22;
  const TOP = 10;
  const LEFT = 36;
  /** Room for the value at the end of each line. */
  const RIGHT = 46;
  const KINDS = ['gpu', 'cpu'] as const;
  const id = $props.id();

  const keys = $derived(show === 'temp' ? ({ cpu: 'cpuTemp', gpu: 'gpuTemp' } as const) : ({ cpu: 'cpuLoad', gpu: 'gpuLoad' } as const));
  const unit = $derived(show === 'temp' ? '°' : '%');
  const span = $derived(minutes * 60_000);
  const end = $derived(history.at(-1)?.time ?? 0);
  const recent = $derived(history.filter((s) => s.time >= end - span));
  /** Temperatures fill the height: the scale follows them in steps of ten degrees. Load is always 0 to 100. */
  const scale = $derived.by(() => {
    if (show === 'load') return { low: 0, high: 100, marks: [0, 50, 100] };
    const values = recent.flatMap((s) => [s.cpuTemp, s.gpuTemp]).filter((n) => n !== null);
    if (!values.length) return { low: 30, high: 90, marks: [30, 50, 70, 90] };
    const low = Math.floor((Math.min(...values) - 3) / 10) * 10;
    const high = Math.max(low + 30, Math.ceil((Math.max(...values) + 3) / 10) * 10);
    const step = high - low > 40 ? 20 : 10;
    return { low, high, marks: Array.from({ length: Math.floor((high - low) / step) + 1 }, (_, i) => low + i * step) };
  });
  const floor = $derived(height - BOTTOM);
  const x = $derived((time: number) => width - RIGHT - ((end - time) / span) * (width - RIGHT - LEFT));
  const y = $derived((value: number) => floor - ((value - scale.low) / (scale.high - scale.low)) * (floor - TOP));

  /** A smooth line that never goes above or below its points. */
  function curve(points: [number, number][]): string {
    const slope = points.map(([px, py], i) => {
      const [before, after] = [points[i - 1], points[i + 1]];
      if (!before || !after || (py - before[1]) * (after[1] - py) <= 0) return 0;
      const steep = (after[1] - before[1]) / (after[0] - before[0]);
      const most = 3 * Math.min(Math.abs((py - before[1]) / (px - before[0])), Math.abs((after[1] - py) / (after[0] - px)));
      return Math.sign(steep) * Math.min(Math.abs(steep), most);
    });
    return points
      .map(([px, py], i) => {
        const before = points[i - 1];
        if (!before) return `M${px.toFixed(1)} ${py.toFixed(1)}`;
        const third = (px - before[0]) / 3;
        return `C${(before[0] + third).toFixed(1)} ${(before[1] + slope[i - 1]! * third).toFixed(1)} ${(px - third).toFixed(1)} ${(py - slope[i]! * third).toFixed(1)} ${px.toFixed(1)} ${py.toFixed(1)}`;
      })
      .join('');
  }
  const series = $derived(
    KINDS.map((kind) => ({
      kind,
      lines: runs(recent, keys[kind]).map((run) => {
        const points = calm(run, (span / Math.max(width - LEFT - RIGHT, 60)) * 7).map((p): [number, number] => [x(p.time), y(p.value)]);
        const line = curve(points);
        return { line, area: `${line}L${points.at(-1)![0].toFixed(1)} ${floor}L${points[0]![0].toFixed(1)} ${floor}Z` };
      }),
    })),
  );
  /** The newest values, kept apart when the lines end close together. */
  const ends = $derived.by(() => {
    const last = recent.at(-1);
    const all = KINDS.flatMap((kind) => {
      const value = last?.[keys[kind]];
      return value == null ? [] : [{ kind, value, y: y(value), label: y(value) }];
    }).sort((a, b) => a.y - b.y);
    const [upper, lower] = all;
    if (upper && lower && lower.y - upper.y < 22) {
      const middle = Math.max(TOP + 11, Math.min(floor - 11, (upper.y + lower.y) / 2));
      upper.label = middle - 11;
      lower.label = middle + 11;
    }
    return all;
  });
  const picked = $derived.by(() => {
    const at = pointer;
    if (at === null || !recent.length) return null;
    return recent.reduce((a, b) => (Math.abs(x(b.time) - at) < Math.abs(x(a.time) - at) ? b : a));
  });
  const text = (n: number | null) => (n === null ? strings.noData : show === 'temp' ? `${n} °C` : `${n}%`);
</script>

<div class="chart" bind:clientWidth={width} bind:clientHeight={height}>
  <svg {width} {height} role="img" aria-label={show === 'temp' ? strings.tempChart : strings.loadChart}
    onpointermove={(e) => (pointer = e.offsetX)} onpointerleave={() => (pointer = null)}>
    <defs>
      {#each KINDS as kind (kind)}
        <linearGradient id="{id}-{kind}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1={TOP} y2={floor}><stop stop-color="var(--{kind})" stop-opacity=".42" /><stop offset=".55" stop-color="var(--{kind})" stop-opacity=".12" /><stop offset="1" stop-color="var(--{kind})" stop-opacity="0" /></linearGradient>
        <!-- Older values fade out. -->
        <linearGradient id="{id}-{kind}-line" gradientUnits="userSpaceOnUse" x1={LEFT} x2={width - RIGHT} y1="0" y2="0"><stop stop-color="var(--{kind})" stop-opacity=".35" /><stop offset=".6" stop-color="var(--{kind})" /></linearGradient>
      {/each}
    </defs>
    {#each scale.marks as n (n)}
      <line class={['grid', { base: n === scale.low }]} x1={LEFT} x2={width - RIGHT} y1={y(n)} y2={y(n)} />
      <text x="0" y={y(n) + 4}>{n}{unit}</text>
    {/each}
    {#if show === 'temp' && scale.high >= 90}<line class="hot" x1={LEFT} x2={width - RIGHT} y1={y(90)} y2={y(90)} />{/if}
    {#each series as { kind, lines } (kind)}
      {#each lines as l, i (i)}
        <path d={l.area} fill="url(#{id}-{kind})" />
        <path class="glow" d={l.line} stroke="var(--{kind})" />
        <path class="line" d={l.line} stroke="url(#{id}-{kind}-line)" />
      {/each}
    {/each}
    {#each ends as e (e.kind)}
      <circle cx={x(end)} cy={e.y} r="7" fill="var(--{e.kind})" opacity=".25" /><circle class="end" cx={x(end)} cy={e.y} r="4" fill="var(--{e.kind})" />
      <text class="value" x={width} y={e.label + 6} text-anchor="end">{e.value}{unit}</text>
    {/each}
    <text x={LEFT} y={height - 3}>{strings.minutesAgo(minutes)}</text>
    <text x={width - RIGHT} y={height - 3} text-anchor="end">{strings.now}</text>
    {#if picked}
      <line class="cursor" x1={x(picked.time)} x2={x(picked.time)} y1={TOP} y2={floor} />
      {#each KINDS as kind (kind)}{#if picked[keys[kind]] !== null}<circle class="end" cx={x(picked.time)} cy={y(picked[keys[kind]]!)} r="4" fill="var(--{kind})" />{/if}{/each}
    {/if}
  </svg>
  {#if picked}
    <div class="tip" style:left="{Math.min(Math.max(x(picked.time), 62), width - 56)}px">
      <span>{new Date(picked.time).toLocaleTimeString()}</span>
      <b><i class="cpu"></i>CPU {text(picked[keys.cpu])}</b>
      <b><i class="gpu"></i>GPU {text(picked[keys.gpu])}</b>
    </div>
  {/if}
</div>

<style>
  .chart { position: relative; flex: 1 1 0; min-height: 60px; }
  svg { position: absolute; inset: 0; display: block; cursor: crosshair; }
  path { fill: none; stroke-linejoin: round; stroke-linecap: round; }
  text { font: 11px var(--font-body); fill: var(--muted); font-variant-numeric: tabular-nums; }
  .value { font: 600 18px var(--font-num); fill: var(--text); }
  .grid { stroke: var(--edge); stroke-dasharray: 1 6; stroke-linecap: round; }
  .base { stroke: var(--line); stroke-dasharray: none; }
  .hot { stroke: var(--crit); stroke-dasharray: 4 5; opacity: 0.7; }
  .line { stroke-width: 2.5; }
  .glow { stroke-width: 8; opacity: 0.13; }
  .end { stroke: var(--panel); stroke-width: 2; }
  .cursor { stroke: var(--sub); stroke-dasharray: 3 3; }
  .tip { position: absolute; z-index: 1; top: 0; translate: -50% 0; display: grid; gap: 2px; padding: 8px 12px; border-radius: 10px; background: var(--raised); box-shadow: inset 0 0 0 1px var(--line), var(--float); font-size: 12px; white-space: nowrap; pointer-events: none; }
  .tip span { color: var(--muted); }
  .tip b { font-weight: 400; }
  i { display: inline-block; width: 7px; height: 7px; margin-right: 6px; border-radius: 50%; }
  i.cpu { background: var(--cpu); }
  i.gpu { background: var(--gpu); }
</style>
