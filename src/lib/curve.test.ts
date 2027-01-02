import { expect, test } from 'vitest';
import { DEFAULT_CURVE, PRESETS, allowed, place, type Pair } from './curve';

const pair = (t2: number, d2: number, t3: number, d3: number): Pair => [
  { temp_c: t2, duty_pct: d2 },
  { temp_c: t3, duty_pct: d3 },
];

// The same cases as in src-tauri/src/curve.rs.
test('has the limits of the backend', () => {
  for (const good of [pair(50, 29, 80, 66), pair(75, 65, 80, 66), pair(50, 29, 55, 30), pair(90, 83, 95, 92), pair(60, 50, 90, 83)]) {
    expect(allowed(good), JSON.stringify(good)).toBe(true);
  }
  for (const bad of [
    pair(49, 29, 80, 66), pair(76, 65, 80, 66), pair(90, 83, 96, 94), pair(50, 28, 80, 66), pair(60, 66, 80, 66),
    pair(60, 50, 80, 100), pair(60, 50, 80, 65), pair(90, 82, 95, 92), pair(70, 47, 90, 83), pair(79, 30, 95, 99),
  ]) expect(allowed(bad), JSON.stringify(bad)).toBe(false);
  expect(allowed(DEFAULT_CURVE.cpu) && allowed(DEFAULT_CURVE.gpu)).toBe(true);
});

test('a point stops at its neighbours and at the slowest allowed speed', () => {
  expect(place(DEFAULT_CURVE.cpu, 0, 99, 99)).toEqual(pair(75, 65, 80, 66));
  expect(place(DEFAULT_CURVE.cpu, 1, 80, 10)).toEqual(pair(60, 50, 80, 66));
  // Hotter needs faster.
  expect(place(DEFAULT_CURVE.cpu, 1, 90, 66)).toEqual(pair(60, 50, 90, 83));
});

test('wherever a point is dragged, the curve stays allowed', () => {
  let now = DEFAULT_CURVE.cpu;
  for (let i = 0; i < 4000; i++) {
    // A fixed walk over the whole chart and outside it.
    now = place(now, (i % 2) as 0 | 1, 30 + ((i * 37) % 80), ((i * 53) % 120) - 10);
    expect(allowed(now), JSON.stringify(now)).toBe(true);
  }
});

test('the ready curves are inside the limits', () => {
  for (const [name, curve] of Object.entries(PRESETS)) expect(allowed(curve.cpu) && allowed(curve.gpu), name).toBe(true);
});
