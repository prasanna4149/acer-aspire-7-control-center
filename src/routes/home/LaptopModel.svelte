<script lang="ts">
  import { cubicInOut } from 'svelte/easing';
  import { Tween, prefersReducedMotion } from 'svelte/motion';
  import { onMount, untrack } from 'svelte';
  import { drawPart } from '../../lib/art/models/parts';
  import { COLD, FANS, camera, drawScene, movingArea, type Kind, type Layer } from '../../lib/art/models/scene';
  import type { Angles, Pose } from '../../lib/art/pose.svelte';
  import { OPENING_MS, opening } from '../../lib/art/opening';
  import { Spin, idleSteps } from '../../lib/art/spin.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import type { System } from '../../lib/ipc';
  import { light } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { isNvidia, memoryGb } from '../../lib/stores/system';
  import { batteryHealth, chipName, gpuRest } from '../../lib/format';
  import { theme } from '../../lib/stores/theme.svelte';
  import { view, type Part } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';

  interface Props { labels: boolean; pose: Pose; system: System | null }
  let { labels, pose, system }: Props = $props();

  const START: Record<Part | 'all', Angles> = {
    all: [0.47, 0.47],
    cpu: [0.52, 0.82],
    gpu: [0.52, 0.82],
    cooling: [-0.36, 0.77],
    memory: [0.35, 0.85],
    battery: [0.33, 0.91],
    lighting: [0.19, 0.96],
  };
  const spin = new Spin();
  // The laptop opens up once, when the app starts.
  const spread = new Tween(opening.done || prefersReducedMotion.current ? 1 : 0, { easing: cubicInOut });
  onMount(() => {
    if (spread.current < 1) void spread.set(1, { duration: OPENING_MS });
    const timer = setTimeout(() => (opening.done = true), OPENING_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const start = START[view.part ?? 'all'];
    untrack(() => pose.reset(start));
  });

  const part = $derived(view.part);
  // The floor breathes: one breath in about 6 seconds.
  let breath = $state(0);
  $effect(() => {
    if (!part) return idleSteps((ms) => (breath += ms / 1000));
  });
  // In steps of 5%, as each one draws the floor and all that stands on it again.
  const glow = $derived(Math.round((0.86 + 0.14 * Math.cos(breath)) * 20) / 20);
  const ring = $derived.by(() => {
    const changed = light.look.accent !== lastAccent;
    lastAccent = light.look.accent;
    return changed ? light.look.accent : '';
  });
  const kind: Kind = $derived(part === 'cooling' ? 'cooling' : part === 'lighting' ? 'keyboard' : 'laptop');
  const fans = $derived(live.now?.fans ?? null);
  const rest = $derived(gpuRest(live.now?.gpu));
  const gpu = $derived(live.now?.gpu?.state === 'awake' ? live.now.gpu : null);
  const battery = $derived(live.now?.battery ?? null);
  /** In steps of 3 degrees, as a change draws the whole model again. */
  const warmth = (temp: number | undefined) => (temp === undefined ? null : Math.round(temp / 3) * 3);
  const cpuHeat = $derived(warmth(fans?.cpu.temp_c));
  const gpuHeat = $derived(rest ? null : warmth(fans?.gpu.temp_c));
  const shape = $derived({ kind, spread: spread.current });
  const cam = $derived(camera(pose.shot, shape, labels && !part && pose.width > 530 ? (pose.width < 720 ? 0.7 : 0.82) : 0.92));

  interface Callout { name: string; value: string; note: string; go: Part; at: readonly [number, number, number]; right: boolean; y: number; colour: string }
  const callouts: Callout[] = $derived.by(() => {
    const { colour, brightness } = light.now;
    const health = batteryHealth(battery);
    const sticks = system?.memory.sticks ?? [];
    const load = (n: number | undefined) => (n === undefined ? '' : strings.loadOf(n));
    return [
      { name: strings.parts.lighting, value: brightness === 0 ? strings.off : colour ? strings.colourNames[colour] : strings.lightNotSet, note: brightness ? strings.levelOf(brightness) : '', go: 'lighting', at: [19, 86, cam.top + 2], right: false, y: 0.3, colour: '#e8ecf8' },
      { name: strings.parts.gpu, value: chipName(system?.graphics.find(isNvidia)?.name ?? '').replace(' Laptop', '') || strings.noData, note: rest ?? load(gpu?.load_pct), go: 'gpu', at: [247, 92, -2], right: true, y: 0.46, colour: '#69c5ff' },
      { name: strings.parts.cpu, value: system ? chipName(system.cpu.name) : strings.noData, note: load(live.now?.cpu?.load_pct), go: 'cpu', at: [105, 92, -2], right: false, y: 0.56, colour: '#ff8544' },
      { name: strings.parts.battery, value: health === null ? strings.noData : `${health}%`, note: health === null ? '' : strings.health, go: 'battery', at: [91, 186, -2], right: false, y: 0.8, colour: '#55dca7' },
      { name: strings.parts.memory, value: system ? `${memoryGb(system)} GB` : strings.noData, note: sticks[0]?.kind ?? '', go: 'memory', at: [328, 99, -2], right: true, y: 0.8, colour: '#76bbff' },
    ];
  });

  const settled = $derived(spread.current > 0.9);
  const showLabels = $derived(labels && !part && pose.zoom < 1.27 && settled && pose.width > 524);
  const margin = $derived(Math.min(36, pose.width * 0.04));
  const reach = $derived(margin + (pose.width < 720 ? 96 : 122));
  const leads = $derived(
    callouts.map((c) => {
      const [x, y] = cam.point(...c.at);
      const from = c.right ? pose.width - reach : reach;
      return { name: c.name, colour: c.colour, x, y, d: `M${from} ${c.y * pose.height}H${from + (c.right ? -22 : 22)}L${x} ${y}` };
    }),
  );

  /** The part of the open laptop near a place on the canvas. */
  function near(x: number, y: number): Part | undefined {
    if (part) return;
    const spots: (readonly [Part, readonly [number, number, number]])[] = [
      ...callouts.map((c) => [c.go, c.at] as const),
      ...[FANS.cpu, FANS.gpu].map((at) => ['cooling', [at, FANS.y, cam.middle]] as const),
      ['cpu', [127, 71, 0]],
      ['gpu', [225, 71, 0]],
    ];
    return spots.find(([, at]) => {
      const [px, py] = cam.point(...at);
      return Math.hypot(px - x, py - y) < Math.max(17, pose.width * 0.024);
    })?.[0];
  }

  const still = $derived({ ...COLD, ...shape, look: { ...light.look, gpuAwake: !rest }, heat: { cpu: cpuHeat, gpu: gpuHeat }, lightTheme: theme.shown === 'light' });
  function draw(ctx: CanvasRenderingContext2D) {
    if (part && part !== 'cooling' && part !== 'lighting') return drawPart(ctx, part, pose.shot, battery?.level_pct);
    drawScene(ctx, cam, still, moving ? 'still' : undefined);
  }
  // Nothing turns while a chip is looked at.
  const moving = $derived(!part || part === 'cooling');
  const blow = $derived({ cpu: (fans?.cpu.duty_pct ?? 0) / 100, gpu: (fans?.gpu.duty_pct ?? 0) / 100 });
  const layer = (only: Layer) => (ctx: CanvasRenderingContext2D) =>
    drawScene(ctx, cam, only === 'moving' ? { ...still, blow, spin: { cpu: spin.cpu, gpu: spin.gpu }, time: part ? 0 : spin.time } : still, only);
  const motion = $derived(
    moving
      ? { area: movingArea(cam), draw: layer('moving'), over: kind === 'cooling' ? undefined : layer('over'), tick: (ms: number) => spin.step(ms, fans) }
      : undefined,
  );
</script>

<script module lang="ts">
  /** A ring of light runs over the floor when this changes, also while Home was closed. */
  let lastAccent = '';
</script>

{#if !part}<i class="platform" aria-hidden="true" style:left="{cam.floor[0]}px" style:top="{cam.floor[1]}px" style:width="{520 * cam.scale}px" style:height="{520 * cam.scale * cam.sn}px"><i class="lit" style:opacity={glow}></i>{#key ring}{#if ring}<i class="ring"></i>{/if}{/key}</i>{/if}
<Turntable label={strings.laptopModel} {pose} {draw} {motion} leans={!part}
  onpick={(x, y) => { const target = near(x, y); if (target) view.inspect(target); }} pickable={(x, y) => near(x, y) !== undefined} />

{#if showLabels}
  <svg aria-hidden="true">
    {#each leads as c (c.name)}
      <path d={c.d} pathLength="1" />
      <circle cx={c.x} cy={c.y} r="6" fill={c.colour} opacity=".24" />
      <circle cx={c.x} cy={c.y} r="3.2" fill={c.colour} stroke="#fff" stroke-width="1.1" />
    {/each}
  </svg>
  {#each callouts as c (c.name)}
    <button class={{ right: c.right }} style:top="{c.y * 100}%" onclick={() => view.inspect(c.go)}><b>{c.name}</b><span>{c.value}</span><em>{c.note}</em></button>
  {/each}
{/if}

<style>
  /* The lit floor under the laptop. It lies as flat as the laptop does. */
  .platform { position: absolute; translate: -50% -50%; border-radius: 50%; }
  .platform i { position: absolute; inset: 0; border-radius: 50%; }
  .lit { background: radial-gradient(closest-side, color-mix(in srgb, var(--accent) 52%, transparent), color-mix(in srgb, var(--accent) 20%, transparent) 66%, color-mix(in srgb, var(--accent) 5%, transparent) 98%, transparent); }
  .platform::before, .platform::after { content: ''; position: absolute; inset: 0; border: 1px solid color-mix(in srgb, var(--accent) 34%, transparent); border-radius: 50%; }
  .platform::after { inset: 11%; border-width: 2px; border-color: color-mix(in srgb, var(--accent) 62%, transparent); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .ring { border: 3px solid var(--accent); opacity: 0; animation: run 700ms var(--ease); }
  @keyframes run { from { transform: scale(0.35); opacity: 0.9; } to { transform: scale(1.12); opacity: 0; } }
  path { fill: none; stroke: var(--wire); stroke-dasharray: 1; animation: draw 480ms var(--ease); }
  circle, button { animation: show var(--t-entry) var(--ease); }
  @keyframes draw { from { stroke-dashoffset: 1; } }
  @keyframes show { from { opacity: 0; } }
  button { position: absolute; left: min(4%, 36px); flex-direction: column; align-items: flex-start; gap: 2px; min-width: 65px; border-radius: var(--small); line-height: 1.25; translate: 0 -50%; }
  .right { left: auto; right: min(4%, 36px); align-items: flex-end; }
  b { font-size: 12px; font-weight: 400; color: var(--sub); }
  span { white-space: nowrap; font: 600 20px/1.1 var(--font-num); font-variant-numeric: tabular-nums; }
  em { min-height: 15px; font-style: normal; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  button:hover span { color: var(--accent); }
</style>
