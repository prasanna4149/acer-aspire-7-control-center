import type { Effect, Zones } from './ipc';

/** All effects, in the order shown. The keyboard runs breathing and random by itself. */
export const MOVING: Effect[] = ['random', 'heartbeat', 'spectrum', 'wave'];
export const FOLLOWING: Effect[] = ['temperature', 'battery', 'mode', 'screen', 'music'];

/** Plays with the chosen colours instead of its own. */
export const usesColours = (effect: Effect) => effect === 'heartbeat' || effect === 'music';

const channel = (turn: number, shift: number) => {
  const part = (((turn - shift) % 1) + 1) % 1;
  return Math.round(Math.min(1, Math.max(0, Math.abs(part - 0.5) * 6 - 1)) * 255);
};
const hue = (turn: number) => [channel(turn, 0), channel(turn, 1 / 3), channel(turn, 2 / 3)] as [number, number, number];

/** What the picture shows for an effect with colours of its own, with the same speeds as `effects.rs`. */
export function preview(effect: Effect, seconds: number): Zones | null {
  if (effect === 'spectrum') return [hue(seconds / 14), hue(seconds / 14), hue(seconds / 14)];
  if (effect === 'wave') return [hue(seconds / 6), hue(seconds / 6 - 0.2), hue(seconds / 6 - 0.4)];
  // Nobody can say which colours the keyboard picks.
  if (effect === 'random') return [hue(Math.floor(seconds) * 0.38), hue(Math.floor(seconds) * 0.38), hue(Math.floor(seconds) * 0.38)];
  return null;
}

/** Light of the heartbeat, 0.2 to 1. */
export function beat(seconds: number): number {
  const at = seconds % 1.6;
  const pulse = (start: number, length: number) => {
    const part = (at - start) / length;
    return part >= 0 && part < 1 ? (1 - Math.cos(part * Math.PI * 2)) / 2 : 0;
  };
  return 0.2 + 0.8 * Math.max(pulse(0, 0.4), 0.7 * pulse(0.4, 0.5));
}
