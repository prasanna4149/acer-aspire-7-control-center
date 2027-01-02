/** The same limits as src-tauri/src/curve.rs, so that the handles stop where they must. The backend decides. */
import type { Curve, CurvePoint } from './ipc';

export type Pair = [CurvePoint, CurvePoint];

export const FIRST: CurvePoint = { temp_c: 45, duty_pct: 28 };
export const LAST: CurvePoint = { temp_c: 100, duty_pct: 100 };
export const HOT = 80;
/** What the laptop goes back to by itself. */
export const DEFAULT_CURVE: Curve = {
  cpu: [{ temp_c: 60, duty_pct: 50 }, { temp_c: 80, duty_pct: 66 }],
  gpu: [{ temp_c: 60, duty_pct: 58 }, { temp_c: 80, duty_pct: 66 }],
};
const TEMP_STEP = 5;

const points = (t2: number, d2: number, t3: number, d3: number): Pair => [{ temp_c: t2, duty_pct: d2 }, { temp_c: t3, duty_pct: d3 }];
/** Ready curves. Quiet starts later, Cool speeds up early. None of them is measured yet (docs/product/cooling.md). */
export const PRESETS = {
  quiet: { cpu: points(60, 40, 80, 66), gpu: points(60, 45, 80, 66) },
  balanced: { cpu: points(55, 50, 75, 75), gpu: points(55, 55, 75, 75) },
  cool: { cpu: points(55, 55, 75, 90), gpu: points(55, 60, 75, 90) },
} satisfies Record<string, Curve>;

/** The slowest the fans may be: as the laptop's own curve, 66% at 80 °C up to 100% at 100 °C. */
export const lowest = (temp: number): number => (temp < HOT ? 0 : 66 + (temp - HOT) * 1.7);

export function dutyAt(pair: Pair, temp: number): number {
  const points = [FIRST, ...pair, LAST];
  if (temp <= FIRST.temp_c) return FIRST.duty_pct;
  const i = points.findIndex((p) => temp <= p.temp_c);
  if (i < 0) return LAST.duty_pct;
  const [from, to] = [points[i - 1]!, points[i]!];
  return from.duty_pct + ((temp - from.temp_c) / (to.temp_c - from.temp_c)) * (to.duty_pct - from.duty_pct);
}

export function allowed(pair: Pair): boolean {
  const points = [FIRST, ...pair, LAST];
  const rises = points.every((p, i) => {
    const before = points[i - 1];
    return !before || (p.temp_c >= before.temp_c + TEMP_STEP && p.duty_pct > before.duty_pct);
  });
  return rises && [HOT, pair[0].temp_c, pair[1].temp_c].every((t) => dutyAt(pair, t) >= lowest(t) - 1e-9);
}

/** Moves one point to the nearest place it may have: never past its neighbours, and faster when it must be. */
export function place(pair: Pair, index: 0 | 1, temp: number, duty: number): Pair {
  const before = index ? pair[0] : FIRST;
  const after = index ? LAST : pair[1];
  const between = (value: number, low: number, high: number) => Math.max(low, Math.min(high, Math.round(value)));
  const temp_c = between(temp, before.temp_c + TEMP_STEP, after.temp_c - TEMP_STEP);
  for (let duty_pct = between(duty, before.duty_pct + 1, after.duty_pct - 1); duty_pct < after.duty_pct; duty_pct++) {
    const moved: Pair = index ? [pair[0], { temp_c, duty_pct }] : [{ temp_c, duty_pct }, pair[1]];
    if (allowed(moved)) return moved;
  }
  return pair;
}
