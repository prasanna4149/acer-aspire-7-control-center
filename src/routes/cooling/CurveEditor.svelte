<script lang="ts">
  import { DEFAULT_CURVE, FIRST, HOT, LAST, PRESETS, allowed, lowest, place } from '../../lib/curve';
  import Card from '../../lib/components/Card.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Curve } from '../../lib/ipc';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const FANS = ['cpu', 'gpu'] as const;
  const names = { cpu: strings.cpuFan, gpu: strings.gpuFan };
  const READY = (['quiet', 'balanced', 'cool'] as const).map((id) => ({ id, name: strings.presets[id] }));

  let fan = $state<'cpu' | 'gpu'>('cpu');
  let stored = $state.raw<Curve | null>(null);
  let failed = $state(false);
  ipc.getFanCurve().then(
    (curve) => (stored = curve),
    () => (failed = true),
  );

  // Without an own curve, the one in the laptop is what Custom follows.
  const saved = $derived(settings.config && (settings.config.curve ?? stored));
  /** Empty until something is moved. */
  let draft = $state.raw<Curve | null>(null);
  const shown = $derived(draft ?? saved);
  const changed = $derived(!!draft && JSON.stringify(draft) !== JSON.stringify(saved));

  const ready = $derived(READY.find(({ id }) => JSON.stringify(PRESETS[id]) === JSON.stringify(shown))?.id ?? null);

  let width = $state(600);
  let svg = $state<SVGSVGElement>();
  let dragging = $state<0 | 1 | null>(null);
  let height = $state(300);
  const LEFT = 38;
  const RIGHT = 14;
  const TOP = 14;
  const BOTTOM = 24;
  const x = $derived((temp: number) => LEFT + ((Math.max(40, Math.min(100, temp)) - 40) / 60) * (width - LEFT - RIGHT));
  const y = $derived((duty: number) => TOP + (1 - duty / 100) * (height - TOP - BOTTOM));
  const path = (points: [number, number][]) => points.map(([t, d], i) => `${i ? 'L' : 'M'}${x(t).toFixed(1)} ${y(d).toFixed(1)}`).join('');
  const line = (curve: Curve, which: 'cpu' | 'gpu') =>
    path([[40, FIRST.duty_pct], ...[FIRST, ...curve[which], LAST].map((p): [number, number] => [p.temp_c, p.duty_pct])]);

  function move(index: 0 | 1, temp: number, duty: number) {
    if (shown) draft = { ...shown, [fan]: place(shown[fan], index, temp, duty) };
  }

  function drag(index: 0 | 1, event: PointerEvent) {
    if (dragging !== index || !svg) return;
    const box = svg.getBoundingClientRect();
    move(
      index,
      40 + ((event.clientX - box.left - LEFT) / (width - LEFT - RIGHT)) * 60,
      (1 - (event.clientY - box.top - TOP) / (height - TOP - BOTTOM)) * 100,
    );
  }

  function key(index: 0 | 1, event: KeyboardEvent) {
    const steps: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };
    const step = steps[event.key];
    if (!step || !shown) return;
    event.preventDefault();
    const size = event.shiftKey ? 5 : 1;
    const point = shown[fan][index];
    move(index, point.temp_c + step[0] * size, point.duty_pct + step[1] * size);
  }

  function typed(index: 0 | 1, part: 'temp_c' | 'duty_pct', field: HTMLInputElement) {
    if (!shown) return;
    const point = { ...shown[fan][index] };
    if (field.value && Number.isFinite(field.valueAsNumber)) point[part] = field.valueAsNumber;
    move(index, point.temp_c, point.duty_pct);
    // The limits may have moved it, or put it back where it was.
    field.value = String(shown[fan][index][part]);
  }

  async function apply() {
    const curve = shown;
    if (!curve) return;
    await settings.write('fans', async () => {
      await ipc.setFanCurve(curve);
      controls.fanMode = 'custom';
      draft = null;
    });
  }
</script>

{#snippet which()}<Segment label={strings.curveOf} options={FANS.map((id) => ({ id, name: names[id], dot: id }))} value={fan} choose={(id) => (fan = id)} />{/snippet}

<Card title={strings.ownCurve} aside={which}>
<p>{strings.curveWhy}</p>

{#if shown}
  <div class="ready"><Segment label={strings.readyCurves} options={READY} value={ready} choose={(id) => (draft = PRESETS[id])} /></div>
  <div class="chart" bind:clientWidth={width} bind:clientHeight={height}>
    <svg bind:this={svg} {width} {height} role="group" aria-label={strings.curveChart}>
      <defs><linearGradient id="under" x2="0" y2="1"><stop stop-color="var(--{fan})" stop-opacity=".34" /><stop offset="1" stop-color="var(--{fan})" stop-opacity=".02" /></linearGradient>
        <pattern id="slow" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(24)"><rect width="1.4" height="7" /></pattern></defs>
      {#each [0, 25, 50, 75, 100] as duty (duty)}
        <line class="grid" x1={LEFT} x2={width - RIGHT} y1={y(duty)} y2={y(duty)} /><text x={LEFT - 8} y={y(duty) + 4} text-anchor="end">{duty}%</text>
      {/each}
      {#each [40, 50, 60, 70, 80, 90, 100] as temp (temp)}
        <text x={x(temp)} y={height - 5} text-anchor={temp === 100 ? 'end' : 'middle'}>{temp} °C</text>
      {/each}
      <path fill="url(#under)" d="{line(shown, fan)}L{x(100)} {y(0)}L{x(40)} {y(0)}Z" />
      <path class="bare" d="{path([[HOT, 0], [HOT, lowest(HOT)], [100, lowest(100)], [100, 0]])}Z" />
      <path class="no" d="{path([[HOT, 0], [HOT, lowest(HOT)], [100, lowest(100)], [100, 0]])}Z" />
      <text class="slow" x={x(90)} y={y(8)} text-anchor="middle">{strings.tooSlow}</text>
      {#each FANS.filter((id) => id !== fan).concat(fan) as id (id)}
        {#if id === fan}<path class={['halo', id]} d={line(shown, id)} />{/if}
        <path class={['line', id, { other: id !== fan }]} d={line(shown, id)} />
      {/each}
      {#each FANS as id (id)}
        {const now = $derived(live.now?.fans?.[id])}
        {#if now?.temp_c != null}<circle class={['now', id]} cx={x(now.temp_c)} cy={y(now.duty_pct)} r="4.5"><title>{strings.nowAt(names[id], now.temp_c, now.duty_pct)}</title></circle>{/if}
      {/each}
      {#each [FIRST, LAST] as end (end.temp_c)}<circle class={['end', fan]} cx={x(end.temp_c)} cy={y(end.duty_pct)} r="3.5" />{/each}
      {#each [0, 1] as const as index (index)}
        {const point = $derived(shown[fan][index])}
        <g role="slider" tabindex="0" aria-label={strings.handle(names[fan], index + 1)} aria-orientation="vertical"
          aria-valuemin={place(shown[fan], index, point.temp_c, 0)[index].duty_pct} aria-valuemax={place(shown[fan], index, point.temp_c, 100)[index].duty_pct} aria-valuenow={point.duty_pct} aria-valuetext={strings.curveAt(point.temp_c, point.duty_pct)}
          class={[fan, { held: dragging === index }]}
          onpointerdown={(e) => { e.currentTarget.setPointerCapture(e.pointerId); dragging = index; }}
          onpointermove={(e) => drag(index, e)} onlostpointercapture={() => (dragging = null)} onkeydown={(e) => key(index, e)}>
          <path class="guide" d="M{LEFT} {y(point.duty_pct)}H{x(point.temp_c)}V{y(0)}" />
          <circle class="reach" cx={x(point.temp_c)} cy={y(point.duty_pct)} r="18" />
          <circle class="dot" cx={x(point.temp_c)} cy={y(point.duty_pct)} r="8" />
          <text class="value" x={x(point.temp_c)} y={y(point.duty_pct) - 17} text-anchor="middle">{strings.curveAt(point.temp_c, point.duty_pct)}</text>
        </g>
      {/each}
    </svg>
  </div>
  <div class="bottom">
    {#each [0, 1] as const as index (index)}
      <fieldset>
        <legend>{strings.point(index + 1)}</legend>
        <label><input class="field" type="number" aria-label={strings.pointTemp(index + 1)} value={shown[fan][index].temp_c} onchange={(e) => typed(index, 'temp_c', e.currentTarget)} />°C</label>
        <label><input class="field" type="number" aria-label={strings.pointDuty(index + 1)} value={shown[fan][index].duty_pct} onchange={(e) => typed(index, 'duty_pct', e.currentTarget)} />%</label>
      </fieldset>
    {/each}
    <div class="actions">
      <span role="status">{changed ? strings.curveChanged : ''}</span>
      <button class="btn" onclick={() => (draft = DEFAULT_CURVE)}>{strings.curveReset}</button>
      <button class="btn" disabled={!changed} onclick={() => (draft = null)}>{strings.undo}</button>
      <button class="btn primary" disabled={controls.isBusy('fans') || !allowed(shown.cpu) || !allowed(shown.gpu) || (!changed && controls.fanMode === 'custom')} onclick={apply}>{strings.apply}</button>
    </div>
  </div>
  <p>{strings.curveLimits}</p>
{:else if failed}<p>{strings.curveFailed}</p>{/if}
</Card>

<style>
  p { margin-top: 4px; font-size: 13px; color: var(--muted); }
  .ready { display: flex; margin-top: 12px; }
  .chart { position: relative; flex: 1; min-height: clamp(220px, 36vh, 420px); margin-top: 16px; }
  svg { position: absolute; inset: 0; display: block; overflow: visible; }
  text { font: 11px var(--font-body); fill: var(--muted); font-variant-numeric: tabular-nums; }
  .slow { font-size: 12px; fill: var(--text); paint-order: stroke; stroke: var(--panel); stroke-width: 6px; }
  .grid { stroke: var(--line); }
  .bare { fill: var(--panel); }
  rect { fill: var(--crit); opacity: 0.45; }
  .no { fill: url(#slow); stroke: color-mix(in srgb, var(--crit) 45%, transparent); stroke-width: 1; }
  .line { fill: none; stroke-width: 2.5; stroke-linejoin: round; }
  .line.other { opacity: 0.5; stroke-width: 2; stroke-dasharray: 5 4; }
  .halo { fill: none; stroke-width: 10; stroke-linejoin: round; opacity: 0.14; }
  .halo.cpu { stroke: var(--cpu); }
  .halo.gpu { stroke: var(--gpu); }
  .line.cpu { stroke: var(--cpu); }
  .line.gpu { stroke: var(--gpu); }
  .now { fill: var(--panel); stroke-width: 2; }
  .now.cpu { stroke: var(--cpu); }
  .now.gpu { stroke: var(--gpu); }
  .end.cpu, g.cpu .dot { fill: var(--cpu); }
  .end.gpu, g.gpu .dot { fill: var(--gpu); }
  g { cursor: grab; touch-action: none; outline: none; }
  g.held { cursor: grabbing; }
  /* Where the point stands on both scales, while it is moved. */
  .guide { fill: none; stroke: var(--text); stroke-dasharray: 3 4; opacity: 0; pointer-events: none; }
  g.held .guide, g:focus-visible .guide { opacity: 0.55; }
  .reach { fill: transparent; }
  .dot { stroke: var(--panel); stroke-width: 3; }
  g:hover .reach, g.held .reach { fill: color-mix(in srgb, var(--text) 10%, transparent); }
  g:focus-visible .reach { stroke: var(--accent); stroke-width: 2; }
  .value { font: 600 15px var(--font-num); fill: var(--text); paint-order: stroke; stroke: var(--panel); stroke-width: 4px; }
  .bottom { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 12px 24px; margin: 16px 0 12px; }
  fieldset { display: flex; gap: 8px; border: 0; }
  legend { margin-bottom: 4px; font-size: 12px; color: var(--sub); }
  label { display: flex; align-items: center; gap: 6px; font-size: 13px; color: var(--muted); }
  input { width: 64px; }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-left: auto; }
  .actions span { margin-right: 4px; font-size: 13px; color: var(--warn); }
</style>
