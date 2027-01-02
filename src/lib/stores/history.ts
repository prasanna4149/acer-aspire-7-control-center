import type { Live } from '../ipc';

export interface Sample {
  /** Milliseconds since 1970. */
  time: number;
  cpuTemp: number | null;
  gpuTemp: number | null;
  cpuLoad: number | null;
  gpuLoad: number | null;
  cpuWatts: number | null;
  gpuWatts: number | null;
  /** Turns a minute. */
  cpuFan: number | null;
  gpuFan: number | null;
  /** Only from the backend, where a sample stands for more than one reading. */
  cpuTempMax?: number | null;
  gpuTempMax?: number | null;
}

/** In minutes. The chart shows one of these spans. Above 30 they come from the file the backend keeps. */
export const SPANS = [1, 5, 15, 30, 1440, 7 * 1440] as const;
export const HISTORY_MS = 30 * 60 * 1000;

/** A watched window normally receives an update every two to three seconds. */
export const MISSED_MS = 5000;

export function sensorState(live: Live, now: number): 'valid' | 'unavailable' | 'stale' {
  const age = now - live.sampled_at;
  if (age < 0 || age >= MISSED_MS) return 'stale';
  return live.fans ? 'valid' : 'unavailable';
}

/** The temperature stays empty while the NVIDIA GPU sleeps: there is no reading to show. */
export function toSample(live: Live, time: number): Sample {
  return {
    time,
    cpuTemp: live.fans?.cpu.temp_c ?? null,
    gpuTemp: live.gpu?.state === 'asleep' || live.gpu?.state === 'off' ? null : (live.fans?.gpu.temp_c ?? null),
    cpuLoad: live.cpu?.load_pct ?? null,
    gpuLoad: live.gpu?.state === 'awake' ? live.gpu.load_pct : null,
    cpuWatts: live.cpu?.power_w ?? null,
    gpuWatts: live.gpu?.state === 'awake' ? live.gpu.power_w : null,
    cpuFan: live.fans?.cpu.fan_rpm ?? null,
    gpuFan: live.fans?.gpu.fan_rpm ?? null,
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
/** `POINTS` in `src-tauri/src/history.rs`: a long span has one point for every few minutes. */
const LONG_POINTS = 700;
export const isLong = (minutes: number) => minutes * 60_000 > HISTORY_MS;
/** The longest time between two points of one line. */
export const gapFor = (minutes: number) => (isLong(minutes) ? Math.ceil(minutes / LONG_POINTS) * 60_000 * 2.5 : GAP_MS);

export type Show = 'temp' | 'load' | 'power' | 'fan';
export type Series = 'cpuTemp' | 'gpuTemp' | 'cpuLoad' | 'gpuLoad' | 'cpuWatts' | 'gpuWatts' | 'cpuFan' | 'gpuFan';
/** What each chart draws, and how its numbers are written. */
export const CHARTS: Record<Show, { cpu: Series; gpu: Series; text: (n: number) => string }> = {
  temp: { cpu: 'cpuTemp', gpu: 'gpuTemp', text: (n) => `${n}°` },
  load: { cpu: 'cpuLoad', gpu: 'gpuLoad', text: (n) => `${n}%` },
  power: { cpu: 'cpuWatts', gpu: 'gpuWatts', text: (n) => `${Math.round(n)} W` },
  fan: { cpu: 'cpuFan', gpu: 'gpuFan', text: (n) => n.toLocaleString('en-US') },
};

/** Temperatures fill the height: the scale follows them in steps of ten degrees. Load is always 0 to 100.
    Power and fan speed start at 0 and end at a round number. */
export function scaleOf(show: Show, values: number[]): { low: number; high: number; marks: number[] } {
  if (show === 'load') return { low: 0, high: 100, marks: [0, 50, 100] };
  if (show !== 'temp') {
    const most = Math.max(show === 'power' ? 15 : 3000, ...values);
    const step = (show === 'power' ? [10, 20, 50, 100] : [1000, 2000, 5000]).find((n) => most <= n * 3) ?? most / 2;
    const count = Math.ceil(most / step);
    return { low: 0, high: count * step, marks: Array.from({ length: count + 1 }, (_, i) => i * step) };
  }
  if (!values.length) return { low: 30, high: 90, marks: [30, 50, 70, 90] };
  const low = Math.floor((Math.min(...values) - 3) / 10) * 10;
  const high = Math.max(low + 30, Math.ceil((Math.max(...values) + 3) / 10) * 10);
  const step = high - low > 40 ? 20 : 10;
  return { low, high, marks: Array.from({ length: Math.floor((high - low) / step) + 1 }, (_, i) => low + i * step) };
}

/** The highest and the average value, or null when there is no reading. */
export function extremes(history: Sample[], key: Series): { max: number; average: number } | null {
  const values = history.map((s) => s[key]).filter((n) => n !== null);
  if (!values.length) return null;
  const highest = key === 'cpuTemp' || key === 'gpuTemp' ? history.map((s) => s[`${key}Max`] ?? null).filter((n) => n !== null) : [];
  return { max: Math.max(...values, ...highest), average: Math.round(values.reduce((sum, n) => sum + n, 0) / values.length) };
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
export function runs(history: Sample[], key: Series, gap = GAP_MS): Point[][] {
  const out: Point[][] = [];
  let run: Point[] = [];
  for (const s of history) {
    const value = s[key];
    const last = run.at(-1);
    if (last && (value === null || s.time - last.time > gap)) {
      out.push(run);
      run = [];
    }
    if (value !== null) run.push({ time: s.time, value });
  }
  if (run.length) out.push(run);
  return out;
}
