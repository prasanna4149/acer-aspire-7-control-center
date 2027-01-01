import { expect, test } from 'vitest';
import type { Live } from '../ipc';
import { HISTORY_MS, addSample, extremes, runs, toSample, type Sample } from './history';

const sample = (time: number, cpuTemp: number | null): Sample => ({
  time, cpuTemp, gpuTemp: null, cpuLoad: null, gpuLoad: null,
});

test('keeps only the last thirty minutes', () => {
  const history = addSample([sample(0, 50), sample(1000, 51)], sample(HISTORY_MS + 500, 52));
  expect(history.map((s) => s.cpuTemp)).toEqual([51, 52]);
});

test('missing readings split the line', () => {
  const history = [sample(1, 50), sample(2, 51), sample(3, null), sample(4, 52)];
  expect(runs(history, 'cpuTemp').map((r) => r.length)).toEqual([2, 1]);
});

test('the highest and average value leave out missing readings', () => {
  expect(extremes([sample(1, 50), sample(2, null), sample(3, 61)], 'cpuTemp')).toEqual({ max: 61, average: 56 });
  expect(extremes([sample(1, 50)], 'gpuTemp')).toBeNull();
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
