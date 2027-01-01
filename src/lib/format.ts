import type { Battery, Gpu } from './ipc';
import { strings } from './strings';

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
/** What is left of the original capacity, in percent. */
export const batteryHealth = (b: Battery | null) =>
  b?.full_mwh && b.design_mwh ? Math.round((b.full_mwh / b.design_mwh) * 100) : null;

/** The word shown in place of GPU readings while the chip is asleep or switched off. */
export const gpuRest = (gpu: Gpu | null | undefined) =>
  gpu?.state === 'asleep' ? strings.asleep : gpu?.state === 'off' ? strings.gpuIsOff : null;
