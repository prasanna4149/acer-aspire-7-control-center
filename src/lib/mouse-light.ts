import type { MouseSettings, Rgb } from './ipc';

/** Modes that show one colour: the colour of the DPI stage in use. */
export const ONE_COLOUR = [0, 2, 4];
/** Modes that run around the mouse. */
export const MOVING = [3, 4, 5, 6, 7, 9, 10, 11];
export const LIGHT_OFF = 13;
const PRESS = 12;

/** What the picture of the mouse shows. Brightness 0 is still a little light. */
export function shownColours({ light, stages, stage }: MouseSettings): Rgb[] {
  if (light.mode === LIGHT_OFF) return [];
  const own = light.colours.filter((c) => c.on).map((c) => c.rgb);
  const colours = ONE_COLOUR.includes(light.mode) ? [stages[stage]!.colour] : light.mode === PRESS ? own.slice(0, 1) : own;
  const level = 0.3 + (light.brightness / 7) * 0.7;
  return colours.map((rgb) => rgb.map((part) => Math.round(part * level)) as Rgb);
}
