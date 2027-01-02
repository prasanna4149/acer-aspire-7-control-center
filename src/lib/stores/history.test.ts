import { expect, test } from 'vitest';
import type { Live } from '../ipc';
import { HISTORY_MS, addSample, calm, extremes, runs, toSample, withKept, type Sample } from './history';

const sample = (time: number, cpuTemp: number | null): Sample => ({
  time, cpuTemp, gpuTemp: null, cpuLoad: null, gpuLoad: null,
});

test('keeps only the last thirty minutes', () => {
  const history = addSample([sample(0, 50), sample(1000, 51)], sample(HISTORY_MS + 500, 52));
  expect(history.map((s) => s.cpuTemp)).toEqual([51, 52]);
});

test('a window goes on from what the backend kept', () => {
  const kept = [sample(1000, 50), sample(2000, 51)];
  // The last one came to the window a moment later, and is not shown twice.
  const own = [sample(2003, 51), sample(3003, 52)];
  expect(withKept(kept, own).map((s) => s.time)).toEqual([1000, 2000, 3003]);
  expect(withKept([], own)).toEqual(own);
});

test('readings in the tray, 10 s apart, are one line', () => {
  expect(runs([sample(1000, 50), sample(11_200, 51), sample(21_500, 52)], 'cpuTemp')).toHaveLength(1);
});

test('missing readings split the line', () => {
  const history = [sample(1, 50), sample(2, 51), sample(3, null), sample(4, 52)];
  expect(runs(history, 'cpuTemp').map((r) => r.length)).toEqual([2, 1]);
});

test('the highest and average value leave out missing readings', () => {
  expect(extremes([sample(1, 50), sample(2, null), sample(3, 61)], 'cpuTemp')).toEqual({ max: 61, average: 56 });
  expect(extremes([sample(1, 50)], 'gpuTemp')).toBeNull();
});

test('a calm line keeps the newest value and averages the rest', () => {
  const run = [0, 400, 1000, 1400, 1600].map((time, i) => ({ time, value: 50 + i * 2 }));
  expect(calm(run, 1000)).toEqual([{ time: 200, value: 51 }, { time: 1200, value: 55 }, { time: 1600, value: 58 }]);
});

test('time without readings splits the line', () => {
  const history = [sample(1000, 50), sample(4000, 51), sample(60_000, 52)];
  expect(runs(history, 'cpuTemp').map((r) => r.length)).toEqual([2, 1]);
});

test('a sleeping GPU has no temperature', () => {
  const fan = { temp_c: 46, fan_rpm: 2000, duty_pct: 28 };
  const live = { fans: { cpu: fan, gpu: fan }, gpu: { state: 'asleep' }, cpu: null } as Live;
  expect(toSample(live, 0)).toMatchObject({ cpuTemp: 46, gpuTemp: null, gpuLoad: null });
});
