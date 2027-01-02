import { expect, test } from 'vitest';
import type { Live } from '../ipc';
import { HISTORY_MS, sensorState, addSample, calm, extremes, gapFor, runs, scaleOf, toSample, withKept, type Sample } from './history';

const sample = (time: number, cpuTemp: number | null): Sample => ({
  time, cpuTemp, gpuTemp: null, cpuLoad: null, gpuLoad: null, cpuWatts: null, gpuWatts: null, cpuFan: null, gpuFan: null,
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

test('the highest of a long span is the highest reading, not the highest average', () => {
  expect(extremes([{ ...sample(1, 50), cpuTempMax: 93 }, sample(2, 60)], 'cpuTemp')).toEqual({ max: 93, average: 55 });
});

test('a day has a point every 3 minutes and a week every 15', () => {
  const minutes = (...at: number[]) => at.map((n) => sample(n * 60_000, 50));
  expect(runs(minutes(0, 3, 9), 'cpuTemp', gapFor(1440))).toHaveLength(1);
  expect(runs(minutes(0, 3, 12), 'cpuTemp', gapFor(1440))).toHaveLength(2);
  expect(runs(minutes(0, 15, 45, 90), 'cpuTemp', gapFor(7 * 1440))).toHaveLength(2);
});

test('the scale of power and fan speed starts at 0 and has room for the highest value', () => {
  expect(scaleOf('power', [])).toEqual({ low: 0, high: 20, marks: [0, 10, 20] });
  expect(scaleOf('power', [33, 7])).toEqual({ low: 0, high: 40, marks: [0, 20, 40] });
  expect(scaleOf('fan', [2300, 5600])).toEqual({ low: 0, high: 6000, marks: [0, 2000, 4000, 6000] });
  expect(scaleOf('temp', [44, 61])).toEqual({ low: 40, high: 70, marks: [40, 50, 60, 70] });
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
  expect(toSample(live, 0)).toMatchObject({ cpuTemp: 46, gpuTemp: null, gpuLoad: null, gpuWatts: null, gpuFan: 2000 });
});

test('cached temperatures expire without turning a stopped fan into a gap', () => {
  const fan = { temp_c: null, fan_rpm: 0, duty_pct: 0 };
  const live = { sampled_at: 1000, fans: { cpu: fan, gpu: { ...fan, temp_c: 96 } } } as Live;
  expect(sensorState(live, 1000)).toBe('valid');
  expect(sensorState(live, 6000)).toBe('stale');
  expect(sensorState({ ...live, fans: null }, 1000)).toBe('unavailable');
  expect(toSample(live, 1000)).toMatchObject({ cpuTemp: null, gpuTemp: 96, cpuFan: 0 });
});
