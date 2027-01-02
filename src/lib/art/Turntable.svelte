<script lang="ts">
  import type { Area } from './models/scene';
  import type { Angles, Pose } from './pose.svelte';
  import { idleSteps, steps } from './spin.svelte';

  type Draw = (ctx: CanvasRenderingContext2D) => void;
  interface Props {
    label: string;
    pose: Pose;
    /** Called again whenever something it reads changes. With `motion` it draws only what stands still. */
    draw: Draw;
    /**
     * A part that keeps moving. It gets a small canvas of its own, with another on top for what is in front of it,
     * because drawing the whole model for every step costs several times more.
     */
    motion?: { area: Area; draw: Draw; over?: Draw; tick: (ms: number) => void };
    onpick?: (x: number, y: number) => void;
    /** True when a click at this place does something. */
    pickable?: (x: number, y: number) => boolean;
    /** Lean a little towards the pointer. */
    leans?: boolean;
  }
  let { label, pose, draw, motion, onpick, pickable, leans = false }: Props = $props();

  let canvas = $state<HTMLCanvasElement>();
  let start = $state.raw<{ x: number; y: number; yaw: number; pitch: number } | null>(null);
  let pointing = $state(false);
  const whole = $derived<Area>({ x: 0, y: 0, width: pose.width, height: pose.height });

  function render(target: HTMLCanvasElement | undefined, { x, y, width, height }: Area, picture: Draw) {
    const ctx = target?.getContext('2d');
    if (!target || !ctx || !width || !height) return;
    const density = Math.max(1.4, Math.min(2, devicePixelRatio * 1.38));
    const [w, h] = [Math.round(width * density), Math.round(height * density)];
    if (target.width !== w || target.height !== h) {
      target.width = w;
      target.height = h;
    }
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.setTransform(w / width, 0, 0, h / height, (-x * w) / width, (-y * h) / height);
    picture(ctx);
  }
  /** Draws on the canvas it is attached to, again whenever something it reads changes. */
  const picture = (area: Area, draw: Draw) => (target: HTMLCanvasElement) => render(target, area, draw);

  const place = ({ x, y, width, height }: Area) => `left:${x}px;top:${y}px;width:${width}px;height:${height}px`;

  $effect(() => render(canvas, whole, draw));
  $effect(() => {
    if (motion) return steps(motion.tick);
  });

  const MOST = 0.07; // 4 degrees
  let goal = $state.raw<Angles>([0, 0]);
  $effect(() => {
    const [yaw, pitch] = goal;
    if (!leans && !yaw && !pitch) return;
    const stop = idleSteps(() => {
      const [y, p] = pose.lean;
      const far = Math.hypot(yaw - y, pitch - p) > 0.003;
      pose.lean = far ? [y + (yaw - y) * 0.42, p + (pitch - p) * 0.42] : goal;
      if (!far) stop?.();
    });
    if (!stop) pose.lean = [0, 0];
    return stop;
  });
  const leanTo = (x: number, y: number) => {
    if (leans) goal = [-x * MOST, y * MOST];
  };

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    start = { x: e.clientX, y: e.clientY, yaw: pose.yaw, pitch: pose.pitch };
    canvas?.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (start) pose.turn(start.yaw - (e.clientX - start.x) * 0.006, start.pitch + (e.clientY - start.y) * 0.005);
    else {
      pointing = pickable?.(e.offsetX, e.offsetY) ?? false;
      leanTo((e.offsetX / pose.width) * 2 - 1, (e.offsetY / pose.height) * 2 - 1);
    }
  }
  function up(e: PointerEvent) {
    if (start && Math.hypot(e.clientX - start.x, e.clientY - start.y) <= 5) onpick?.(e.offsetX, e.offsetY);
  }
  function key(e: KeyboardEvent) {
    const turns: Record<string, [number, number]> = { ArrowLeft: [0.09, 0], ArrowRight: [-0.09, 0], ArrowUp: [0, 0.08], ArrowDown: [0, -0.08] };
    const turn = turns[e.key];
    if (!turn) return;
    e.preventDefault();
    pose.turn(pose.yaw + turn[0], pose.pitch + turn[1]);
  }
</script>

<div bind:clientWidth={pose.width} bind:clientHeight={pose.height}>
  <!-- svelte-ignore a11y_no_interactive_element_to_noninteractive_role, a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <canvas bind:this={canvas} tabindex="0" role="img" aria-label={label} class={{ turning: start !== null, pointing }}
    onpointerdown={down} onpointermove={move} onpointerup={up} onpointerleave={() => leanTo(0, 0)} onlostpointercapture={() => (start = null)}
    ondblclick={() => pose.reset()} onkeydown={key}></canvas>
  {#if motion}
    <canvas class="layer" aria-hidden="true" style={place(motion.area)}
      {@attach picture(motion.area, motion.draw)}></canvas>
    {#if motion.over}<canvas class="layer" aria-hidden="true" {@attach picture(whole, motion.over)}></canvas>{/if}
  {/if}
</div>

<style>
  div { position: absolute; inset: 0; overflow: hidden; }
  canvas { display: block; width: 100%; height: 100%; cursor: grab; touch-action: none; outline-offset: -3px; }
  .layer { position: absolute; inset: 0; pointer-events: none; }
  .pointing { cursor: pointer; }
  .turning { cursor: grabbing; }
</style>
