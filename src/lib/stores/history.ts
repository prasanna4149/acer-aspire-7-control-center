import type { Live } from '../ipc';

export interface Sample {
  /** Milliseconds since 1970. */
  time: number;
  cpuTemp: number | null;
  gpuTemp: number | null;
  cpuLoad: number | null;
  gpuLoad: number | null;
}

/** How much is kept, in minutes. The chart shows one of these spans. */
export const SPANS = [1, 5, 15, 30] as const;
export const HISTORY_MS = 30 * 60 * 1000;

/** The temperature stays empty while the NVIDIA GPU sleeps: there is no reading to show. */
export function toSample(live: Live, time: number): Sample {
  return {
    time,
    cpuTemp: live.fans?.cpu.temp_c ?? null,
    gpuTemp: live.gpu?.state === 'asleep' || live.gpu?.state === 'off' ? null : (live.fans?.gpu.temp_c ?? null),
    cpuLoad: live.cpu?.load_pct ?? null,
    gpuLoad: live.gpu?.state === 'awake' ? live.gpu.load_pct : null,
  };
}

export function addSample(history: Sample[], sample: Sample): Sample[] {
  return [...history.filter((s) => s.time > sample.time - HISTORY_MS), sample];
}

/** What the backend kept, and then only what came after it. */
export function withKept(kept: Sample[], own: Sample[]): Sample[] {
  const last = kept.at(-1)?.time ?? 0;
  return [...kept, ...own.filter((s) => s.time > last + 500)];
}

/** Longer without a sample means nothing was read, as while the laptop sleeps. In the tray there is one every 10 s. */
const GAP_MS = 15_000;

export type Series = 'cpuTemp' | 'gpuTemp' | 'cpuLoad' | 'gpuLoad';

/** The highest and the average value, or null when there is no reading. */
export function extremes(history: Sample[], key: Series): { max: number; average: number } | null {
  const values = history.map((s) => s[key]).filter((n) => n !== null);
  if (!values.length) return null;
  return { max: Math.max(...values), average: Math.round(values.reduce((sum, n) => sum + n, 0) / values.length) };
}

type Point = { time: number; value: number };

/** Fewer points, each the average of `step` milliseconds, so the line is calm. The newest stays as it is. */
export function calm(run: Point[], step: number): Point[] {
  const out: Point[] = [];
  let group: Point[] = [];
  const close = () => {
    if (!group.length) return;
    const mean = (pick: (p: Point) => number) => group.reduce((sum, p) => sum + pick(p), 0) / group.length;
    out.push({ time: mean((p) => p.time), value: mean((p) => p.value) });
    group = [];
  };
  for (const point of run.slice(0, -1)) {
    // Groups stay in place while time goes on; otherwise the line would shiver.
    if (group[0] && Math.floor(point.time / step) !== Math.floor(group[0].time / step)) close();
    group.push(point);
  }
  close();
  return [...out, ...run.slice(-1)];
}

/** Splits a series where readings are missing, so a gap is drawn as a gap. */
export function runs(history: Sample[], key: Series): Point[][] {
  const out: Point[][] = [];
  let run: Point[] = [];
  for (const s of history) {
    const value = s[key];
    const last = run.at(-1);
    if (last && (value === null || s.time - last.time > GAP_MS)) {
      out.push(run);
      run = [];
    }
    if (value !== null) run.push({ time: s.time, value });
  }
  if (run.length) out.push(run);
  return out;
}
