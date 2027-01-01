<script lang="ts">
  import { cubicOut } from 'svelte/easing';
  import { Tween, prefersReducedMotion } from 'svelte/motion';
  import { untrack } from 'svelte';
  import { drawPart } from '../../lib/art/models/parts';
  import { FANS, camera, drawScene, movingArea, type Kind, type Layer } from '../../lib/art/models/scene';
  import type { Angles, Pose } from '../../lib/art/pose.svelte';
  import { Spin } from '../../lib/art/spin.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import type { System } from '../../lib/ipc';
  import { light } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { memoryGb } from '../../lib/stores/system';
  import { gpuRest } from '../../lib/format';
  import { theme } from '../../lib/stores/theme.svelte';
  import { view, type Part } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';

  export type LaptopView = 'laptop' | 'exploded' | 'thermal';
  interface Props { shown: LaptopView; labels: boolean; pose: Pose; system: System | null }
  let { shown, labels, pose, system }: Props = $props();

  const START: Record<LaptopView | Part, Angles> = {
    laptop: [0.49, 0.55],
    exploded: [0.49, 0.55],
    thermal: [0.28, 0.68],
    cpu: [0.52, 0.82],
    gpu: [0.52, 0.82],
    cooling: [-0.36, 0.77],
    memory: [0.35, 0.85],
    battery: [0.33, 0.91],
    lighting: [0.19, 0.96],
  };
  const spread = new Tween(untrack(() => (shown === 'laptop' ? 0 : 1)), { easing: cubicOut });
  const spin = new Spin();

  $effect(() => {
    spread.set(shown === 'laptop' ? 0 : 1, { duration: prefersReducedMotion.current ? 0 : 600 });
  });
  $effect(() => {
    const start = START[view.part ?? shown];
    untrack(() => pose.reset(start));
  });

  const part = $derived(view.part);
  const kind: Kind = $derived(part === 'cooling' ? 'cooling' : part === 'lighting' ? 'keyboard' : 'laptop');
  const fans = $derived(live.now?.fans ?? null);
  const rest = $derived(gpuRest(live.now?.gpu));
  const asleep = $derived(rest !== null);
  const battery = $derived(live.now?.battery ?? null);
  const heat = $derived(
    shown === 'thermal' && !part ? { cpu: fans?.cpu.temp_c ?? null, gpu: asleep ? null : (fans?.gpu.temp_c ?? null) } : null,
  );
  const shape = $derived({ kind, spread: spread.current, heat });
  const cam = $derived(camera(pose.shot, shape, labels && !part && pose.width > 530 ? (pose.width < 720 ? 0.7 : 0.8) : 0.9));

  const degrees = (t: number | null | undefined) => (t == null ? strings.noData : `${t} °C`);
  const rpm = (n: number | undefined) => (n === undefined ? strings.noData : strings.rpm(n));

  interface Callout { name: string; value: string; go: Part | 'system'; at: readonly [number, number, number]; right: boolean; y: number; colour: string }
  const callouts: Callout[] = $derived.by(() => {
    const { top, middle } = cam;
    const cpuFan = { name: strings.cpuFan, value: rpm(fans?.cpu.fan_rpm), go: 'cooling', at: [FANS.cpu, FANS.y, middle], colour: '#66d8ff' } as const;
    const gpuFan = { name: strings.gpuFan, value: rpm(fans?.gpu.fan_rpm), go: 'cooling', at: [FANS.gpu, FANS.y, middle], colour: '#66d8ff' } as const;
    const keyboard = { name: strings.parts.lighting, value: strings.threeZones, go: 'lighting', colour: '#e8ecf8' } as const;
    if (shown === 'thermal') {
      return [
        { ...cpuFan, right: false, y: 0.16 },
        { ...gpuFan, right: true, y: 0.3 },
        { name: 'CPU', value: degrees(heat?.cpu), go: 'cpu', at: [128, 70, 1], right: false, y: 0.55, colour: '#ff8544' },
        { name: 'GPU', value: rest ?? degrees(heat?.gpu), go: 'gpu', at: [224, 70, 1], right: true, y: 0.7, colour: '#69c5ff' },
      ];
    }
    if (shown === 'laptop') {
      const hz = system?.display?.refresh_hz;
      return [
        { name: strings.display, value: hz ? `${hz} Hz` : strings.noData, go: 'system', at: [350, -33, 131], right: true, y: 0.22, colour: '#ff8149' },
        { ...keyboard, at: [35, 90, 9], right: false, y: 0.56 },
      ];
    }
    return [
      { ...keyboard, at: [19, 86, top], right: false, y: 0.156 },
      { ...gpuFan, at: [321, 86, middle + 1], right: true, y: 0.426 },
      { name: strings.parts.battery, value: battery ? `${battery.level_pct}%` : strings.noData, go: 'battery', at: [91, 182, 2], right: false, y: 0.785, colour: '#55dca7' },
      { name: strings.parts.memory, value: system ? `${memoryGb(system)} GB` : strings.noData, go: 'memory', at: [328, 99, 3], right: true, y: 0.82, colour: '#76bbff' },
    ];
  });

  const settled = $derived(Math.abs(spread.current - spread.target) < 0.04);
  const showLabels = $derived(labels && !part && pose.zoom < 1.27 && settled && pose.width > 524);
  const margin = $derived(Math.min(36, pose.width * 0.04));
  const leads = $derived(
    callouts.map((c) => {
      const [x, y] = cam.point(...c.at);
      const from = c.right ? pose.width - margin - 92 : margin + 92;
      return { name: c.name, colour: c.colour, x, y, d: `M${from} ${c.y * pose.height}H${from + (c.right ? -22 : 22)}L${x} ${y}` };
    }),
  );

  const go = (target: Part | 'system') => (target === 'system' ? view.open(target) : view.inspect(target));
  /** The callout, or chip in the open laptop, near a place on the canvas. */
  function near(x: number, y: number): Part | 'system' | undefined {
    if (part) return;
    const chips = shown === 'exploded' ? ([['cpu', [127, 71, 4]], ['gpu', [225, 71, 4]], ['cooling', [FANS.cpu, FANS.y, cam.middle]]] as const) : [];
    const spots = [...callouts.map((c) => [c.go, c.at] as const), ...chips];
    return spots.find(([, at]) => {
      const [px, py] = cam.point(...at);
      return Math.hypot(px - x, py - y) < Math.max(17, pose.width * 0.024);
    })?.[0];
  }

  const still = $derived({ ...shape, look: { ...light.look, gpuAwake: !asleep }, spin: { cpu: 0, gpu: 0 }, time: 0, lightTheme: theme.shown === 'light' });
  function draw(ctx: CanvasRenderingContext2D) {
    if (part && part !== 'cooling' && part !== 'lighting') return drawPart(ctx, part, pose.shot, battery?.level_pct);
    drawScene(ctx, cam, still, moving ? 'still' : undefined);
  }
  // Nothing turns while the lid is closed, or while a chip is looked at.
  const moving = $derived(part ? part === 'cooling' : shown !== 'laptop');
  const layer = (only: Layer) => (ctx: CanvasRenderingContext2D) =>
    drawScene(ctx, cam, only === 'moving' ? { ...still, spin: { cpu: spin.cpu, gpu: spin.gpu }, time: heat ? spin.time : 0 } : still, only);
  const motion = $derived(
    moving
      ? { area: movingArea(cam, heat !== null), draw: layer('moving'), over: heat || kind === 'cooling' ? undefined : layer('over'), tick: (ms: number) => spin.step(ms, fans) }
      : undefined,
  );
</script>

<Turntable label={strings.laptopModel} {pose} {draw} {motion}
  onpick={(x, y) => { const target = near(x, y); if (target) go(target); }} pickable={(x, y) => near(x, y) !== undefined} />

{#if showLabels}
  <svg aria-hidden="true">
    {#each leads as c (c.name)}
      <path d={c.d} />
      <circle cx={c.x} cy={c.y} r="6" fill={c.colour} opacity=".24" />
      <circle cx={c.x} cy={c.y} r="3.2" fill={c.colour} stroke="#fff" stroke-width="1.1" />
    {/each}
  </svg>
  {#each callouts as c (c.name)}
    <button class={{ right: c.right }} style:top="{c.y * 100}%" onclick={() => go(c.go)}><b>{c.name}</b><span>{c.value}</span></button>
  {/each}
{/if}

<style>
  svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  path { fill: none; stroke: var(--wire); }
  button { position: absolute; left: min(4%, 36px); flex-direction: column; align-items: flex-start; gap: 2px; min-width: 65px; border-radius: var(--small); line-height: 1.25; translate: 0 -50%; }
  .right { left: auto; right: min(4%, 36px); align-items: flex-end; }
  b { font-size: 12px; font-weight: 400; color: var(--sub); }
  span { font: 600 20px/1.1 var(--font-num); font-variant-numeric: tabular-nums; }
  button:hover span { color: var(--accent); }
</style>
