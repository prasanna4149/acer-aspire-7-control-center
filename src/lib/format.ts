import type { Battery, BatteryDay, Gpu, Live } from './ipc';
import { strings } from './strings';

/** Unknown readings are not evidence that the GPU is on. */
export const gpuIsOn = (gpu: Gpu | null | undefined) => gpu?.state === 'awake' || gpu?.state === 'asleep';

/** Numbers to text. `null` means the laptop gave no reading. */
export const ghz = (mhz: number) => (mhz >= 1000 ? `${(mhz / 1000).toFixed(2)} GHz` : `${mhz} MHz`);
export const gb = (mb: number) => (mb / 1024).toFixed(1);
export const wh = (mwh: number) => (mwh / 1000).toFixed(1);

/** "Intel(R) Core(TM) 5 210H" to "Core 5 210H". */
export const chipName = (name: string) =>
  name
    .replace(/\((R|TM)\)/gi, '')
    .replace(/^\s*(Intel|NVIDIA|AMD)\s+/i, '')
    .replace(/\s*(CPU|Processor|GPU)\b.*$/i, '')
    .replace(/^GeForce\s+/i, '')
    .replace(/\s+/g, ' ')
    .trim();

export type Heat = 'cool' | 'warm' | 'hot';
/** Limits from docs/design/DESIGN.md. */
export const heat = (temp: number): Heat => (temp >= 90 ? 'hot' : temp >= 75 ? 'warm' : 'cool');

export const batteryState = (b: Battery) =>
  b.charging ? strings.charging : b.plugged_in ? strings.pluggedIn : strings.onBattery;
/** "about 2 h 10 min left" or "about 40 min to 80%". Empty while it is not known. */
export function batteryTime(live: Live | null): string {
  if (live?.battery_min == null) return '';
  // In steps of 5 above an hour: it is an estimate.
  const min = live.battery_min > 60 ? Math.round(live.battery_min / 5) * 5 : live.battery_min;
  if (min < 1 || min > 24 * 60) return '';
  const limit = live.charge_limit;
  return live.battery?.charging ? strings.aboutTo(strings.time(min), limit?.on ? limit.stop_pct : 100) : strings.aboutLeft(strings.time(min));
}

/** The health of each day, from 0 to 1 in both directions. */
export function healthPoints(days: BatteryDay[]): { x: number; y: number }[] {
  const values = days.map((d) => (d.full_mwh / d.design_mwh) * 100);
  const [from, to] = [days[0]?.time ?? 0, days.at(-1)?.time ?? 0];
  const middle = (Math.min(...values) + Math.max(...values)) / 2;
  const height = Math.max(5, Math.max(...values) - Math.min(...values));
  return days.map((d, i) => ({ x: to > from ? (d.time - from) / (to - from) : 0, y: (values[i]! - middle) / height + 0.5 }));
}

/** What is left of the original capacity, in percent. */
export const batteryHealth = (b: Battery | null) =>
  b?.full_mwh && b.design_mwh ? Math.round((b.full_mwh / b.design_mwh) * 100) : null;

/** The word shown in place of GPU readings while the chip is asleep or switched off. */
export const gpuRest = (gpu: Gpu | null | undefined) =>
  gpu?.state === 'asleep' ? strings.asleep : gpu?.state === 'off' ? strings.gpuIsOff : null;
