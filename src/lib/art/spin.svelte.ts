import { prefersReducedMotion } from 'svelte/motion';
import type { Live } from '../ipc';
import { live } from '../stores/live.svelte';
import { view } from '../stores/view.svelte';

/** Each step repaints part of the window without a graphics process, so this decides what the app costs: 66 ms took twice as much. */
const STEP_MS = 100;
const RADIANS_PER_RPM_MS = 2.7e-7;

/** Turn of a fan in a picture, in radians. */
export const turned = (ms: number, rpm: number) => ms * rpm * RADIANS_PER_RPM_MS;

const ticks = new Set<(ms: number) => void>();
let timer: ReturnType<typeof setInterval> | undefined;

/** One clock for everything that moves, so that each step repaints the window once. */
function run() {
  let last = performance.now();
  return setInterval(() => {
    const now = performance.now();
    const ms = Math.min(200, now - last);
    last = now;
    if (!document.hidden) for (const tick of ticks) tick(ms);
  }, STEP_MS);
}

/**
 * Calls `tick` about 10 times a second while the window is in front and motion is wanted.
 * Use it inside an effect and return its result. Smooth CSS animation costs far more: it runs at the screen's rate.
 */
export function steps(tick: (ms: number) => void): (() => void) | undefined {
  if (!view.focused || prefersReducedMotion.current) return;
  ticks.add(tick);
  timer ??= run();
  return () => {
    ticks.delete(tick);
    if (ticks.size) return;
    clearInterval(timer);
    timer = undefined;
  };
}

/** Like `steps`, for what is only there to look good: on battery it stands still. */
export const idleSteps = (tick: (ms: number) => void) => (live.now?.battery?.plugged_in === false ? undefined : steps(tick));

/** Turn of the two fans in a picture. It follows the real speed, slowed down so the eye can follow. */
export class Spin {
  cpu = $state(0);
  gpu = $state(0);
  /** Total running time in milliseconds. */
  time = $state(0);

  step(ms: number, fans: Live['fans']): void {
    this.time += ms;
    if (!fans) return;
    this.cpu += turned(ms, fans.cpu.fan_rpm);
    this.gpu += turned(ms, fans.gpu.fan_rpm);
  }
}
