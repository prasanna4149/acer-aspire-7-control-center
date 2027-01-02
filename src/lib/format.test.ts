import { expect, test } from 'vitest';
import type { Live } from './ipc';
import { chipName, ghz, heat, batteryTime, healthPoints, gpuIsOn } from './format';

test('unknown GPU state is not shown as on', () => {
  expect(gpuIsOn(null)).toBe(false);
  expect(gpuIsOn({ state: 'unknown' })).toBe(false);
  expect(gpuIsOn({ state: 'off' })).toBe(false);
  expect(gpuIsOn({ state: 'asleep' })).toBe(true);
});

test('short chip names', () => {
  expect(chipName('Intel(R) Core(TM) 5 210H')).toBe('Core 5 210H');
  expect(chipName('NVIDIA GeForce RTX 4050 Laptop GPU')).toBe('RTX 4050 Laptop');
  expect(chipName('Intel(R) Graphics')).toBe('Graphics');
});

test('clock units', () => {
  expect(ghz(210)).toBe('210 MHz');
  expect(ghz(2370)).toBe('2.37 GHz');
});

test('heat limits', () => {
  expect([74, 75, 89, 90].map(heat)).toEqual(['cool', 'warm', 'warm', 'hot']);
});

test('the time left is only as exact as an estimate', () => {
  const at = (battery_min: number | null, charging = false, on = true) => batteryTime({ battery_min, battery: { charging }, charge_limit: { on, stop_pct: 80 } } as Live);
  expect([at(131), at(42), at(60), at(null), at(3000)]).toEqual(['about 2 h 10 min left', 'about 42 min left', 'about 1 h left', '', '']);
  expect([at(42, true), at(42, true, false)]).toEqual(['about 42 min to 80%', 'about 42 min to 100%']);
});

test('the health line goes from the first to the last day', () => {
  const day = (time: number, full_mwh: number) => ({ time, full_mwh, design_mwh: 100 });
  expect(healthPoints([day(0, 70), day(50, 65), day(100, 60)])).toEqual([{ x: 0, y: 1 }, { x: 0.5, y: 0.5 }, { x: 1, y: 0 }]);
  // A change of one percent does not look like a fall to nothing.
  expect(healthPoints([day(0, 66), day(100, 65)]).map((p) => p.y)).toEqual([0.6, 0.4]);
});
