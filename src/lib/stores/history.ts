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

/** Longer without a sample means nothing was read, as while the window is minimised. */
const GAP_MS = 10_000;

export type Series = 'cpuTemp' | 'gpuTemp' | 'cpuLoad' | 'gpuLoad';

/** The highest and the average value, or null when there is no reading. */
export function extremes(history: Sample[], key: Series): { max: number; average: number } | null {
  const values = history.map((s) => s[key]).filter((n) => n !== null);
  if (!values.length) return null;
  return { max: Math.max(...values), average: Math.round(values.reduce((sum, n) => sum + n, 0) / values.length) };
}

/** Splits a series where readings are missing, so a gap is drawn as a gap. */
export function runs(history: Sample[], key: Series): { time: number; value: number }[][] {
  const out: { time: number; value: number }[][] = [];
  let run: { time: number; value: number }[] = [];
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
