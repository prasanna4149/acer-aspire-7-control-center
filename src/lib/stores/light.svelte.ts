import { listen } from '@tauri-apps/api/event';
import * as ipc from '../ipc';
import { NEUTRAL_LOOK } from '../art/models/look';
import type { Look } from '../art/models/textures';
import { strings } from '../strings';
import { controls } from './controls.svelte';
import type { ColourName, Light, Rgb, Zones } from '../ipc';

/** The ready-made colours of the owner's design, left to right. */
export const PRESETS: Record<Exclude<ColourName, 'custom'>, [string, string, string]> = {
  ember: ['#ff783b', '#ff783b', '#ff783b'],
  ocean: ['#2668ff', '#2668ff', '#2668ff'],
  violet: ['#8947ff', '#8947ff', '#8947ff'],
  rose: ['#ff3982', '#ff3982', '#ff3982'],
  amber: ['#ff962b', '#ff962b', '#ff962b'],
  mint: ['#27d9a1', '#27d9a1', '#27d9a1'],
  white: ['#edf2ff', '#edf2ff', '#edf2ff'],
  tricolour: ['#ff2d55', '#22d37a', '#2f7bff'],
};
/** Where the zone pickers start before any own colour. */
const FIRST_CUSTOM: [string, string, string] = ['#ff3982', '#8947ff', '#2668ff'];

export const toRgb = (hex: string): Rgb => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as Rgb;
export const toHex = (rgb: Rgb) => `#${rgb.map((n) => n.toString(16).padStart(2, '0')).join('')}`;
const hexes = (zones: Zones) => zones.map(toHex) as [string, string, string];

/** The keyboard light as chosen here. The laptop reports none of it. */
class LightStore {
  now = $state.raw<Light>({ colour: null, zones: null, custom: null, brightness: null, breathing: null, sleep_s: null, restore: true });

  /** What the models draw. */
  readonly look: Look = $derived.by(() => {
    const { zones, brightness } = this.now;
    return {
      ...NEUTRAL_LOOK,
      zones: zones ? hexes(zones) : NEUTRAL_LOOK.zones,
      brightness: brightness === null ? NEUTRAL_LOOK.brightness : [0, 0.31, 0.57, 0.86, 1][brightness]!,
    };
  });

  readonly custom: [string, string, string] = $derived(this.now.custom ? hexes(this.now.custom) : FIRST_CUSTOM);

  readonly summary: string = $derived.by(() => {
    const { colour, brightness, breathing } = this.now;
    if (brightness === 0) return strings.lightOff;
    const parts = [
      colour && strings.colourNames[colour],
      brightness !== null && strings.levelOf(brightness),
      breathing && strings.breathingShort,
    ].filter(Boolean);
    return parts.join(' · ') || strings.lightNotSet;
  });

  start(): void {
    const read = () =>
      ipc.getConfig().then(
        (config) => (this.now = config.light),
        () => undefined,
      );
    void read();
    // A key or an import changed it.
    void listen('config:changed', read);
  }

  /** `custom` with no zones sends the own colours again. */
  setColour(name: ColourName, zones = name === 'custom' ? this.custom : PRESETS[name]): Promise<void> {
    const rgb = zones.map(toRgb) as Zones;
    return this.#change(() => ipc.setColour(name, rgb), {
      colour: name,
      zones: rgb,
      ...(name === 'custom' && { custom: rgb }),
    });
  }

  setZone(index: number, hex: string): Promise<void> {
    return this.setColour('custom', this.custom.map((old, i) => (i === index ? hex : old)) as [string, string, string]);
  }

  setBrightness(level: number): Promise<void> {
    return this.#change(() => ipc.setBrightness(level), { brightness: level });
  }

  setBreathing(on: boolean): Promise<void> {
    return this.#change(() => ipc.setBreathing(on), { breathing: on });
  }

  setSleep(seconds: number): Promise<void> {
    return this.#change(() => ipc.setLightSleep(seconds), { sleep_s: seconds });
  }

  setRestore(on: boolean): Promise<void> {
    return this.#change(() => ipc.setLightRestore(on), { restore: on });
  }

  /** Shares the one-write-at-a-time rule of the other controls. */
  #change(write: () => Promise<void>, changed: Partial<Light>): Promise<void> {
    return controls.write(async () => {
      await write();
      this.now = { ...this.now, ...changed };
    });
  }
}

export const light = new LightStore();
