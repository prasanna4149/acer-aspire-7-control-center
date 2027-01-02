import * as ipc from '../ipc';
import { NEUTRAL_LOOK } from '../art/models/look';
import { FOLLOWING, usesColours } from '../effects';
import { MODES } from '../modes';
import type { Look } from '../art/models/textures';
import { strings } from '../strings';
import { controls } from './controls.svelte';
import type { ColourName, Effect, Light, Rgb, Zones } from '../ipc';
import { live } from './live.svelte';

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
  /** Filled by the settings store. */
  now = $state.raw<Light>({ colour: null, zones: null, custom: null, own: [], brightness: null, breathing: null, effect: null, sleep_s: null, restore: true, one_zone: null });

  /** What the models draw. */
  readonly look: Look = $derived.by(() => {
    const { effect, brightness } = this.now;
    // A moving light is only drawn on its own page; elsewhere the chosen colours stand for it.
    const zones = (effect && FOLLOWING.includes(effect) && live.now?.light_now) || this.now.zones;
    return {
      ...NEUTRAL_LOOK,
      accent: MODES.find((mode) => mode.id === controls.powerMode)?.colour ?? NEUTRAL_LOOK.accent,
      zones: zones ? hexes(zones) : NEUTRAL_LOOK.zones,
      brightness: brightness === null ? NEUTRAL_LOOK.brightness : [0, 0.31, 0.57, 0.86, 1][brightness]!,
    };
  });

  readonly custom: [string, string, string] = $derived.by(() => {
    const [left, middle, right] = this.now.custom ? hexes(this.now.custom) : FIRST_CUSTOM;
    return this.now.one_zone ? [left, left, left] : [left, middle, right];
  });

  /** The effect, or else the colour. */
  readonly name: string | null = $derived.by(() => {
    const { colour, zones, own, effect } = this.now;
    if (effect) return strings.effects[effect].name;
    const mine = colour === 'custom' && own.find((one) => JSON.stringify(one.zones) === JSON.stringify(zones));
    return mine ? mine.name : colour && strings.colourNames[colour];
  });

  readonly summary: string = $derived.by(() => {
    const { brightness, breathing } = this.now;
    if (brightness === 0) return strings.lightOff;
    const parts = [
      this.name,
      brightness !== null && strings.levelOf(brightness),
      breathing && strings.breathingShort,
    ].filter(Boolean);
    return parts.join(' · ') || strings.lightNotSet;
  });

  /** `custom` with no zones sends the own colours again. */
  setColour(name: ColourName, zones = name === 'custom' ? this.custom : PRESETS[name]): Promise<void> {
    const rgb = zones.map(toRgb) as Zones;
    return this.#change(() => ipc.setColour(name, rgb), {
      colour: name,
      zones: rgb,
      effect: this.now.effect && usesColours(this.now.effect) ? this.now.effect : null,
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
    return this.#change(() => ipc.setBreathing(on), { breathing: on, effect: null });
  }

  setEffect(effect: Effect | null): Promise<void> {
    return this.#change(() => ipc.setLightEffect(effect), { effect, breathing: this.now.breathing === null ? null : false });
  }

  saveOwn(name: string): Promise<void> {
    const zones = this.custom.map(toRgb) as Zones;
    const own = { name: name.trim(), zones };
    const kept = this.now.own.some((one) => one.name === own.name);
    return this.#change(() => ipc.saveColour(own.name, zones), { own: kept ? this.now.own.map((one) => (one.name === own.name ? own : one)) : [...this.now.own, own] });
  }

  deleteOwn(name: string): Promise<void> {
    return this.#change(() => ipc.deleteColour(name), { own: this.now.own.filter((one) => one.name !== name) });
  }

  setSleep(seconds: number): Promise<void> {
    return this.#change(() => ipc.setLightSleep(seconds), { sleep_s: seconds });
  }

  setRestore(on: boolean): Promise<void> {
    return this.#change(() => ipc.setLightRestore(on), { restore: on });
  }

  /** What the light was before the zone check; empty while none is running. */
  checking = $state.raw<Light | null>(null);

  /** Shows three colours, so that the owner can count them. */
  async startZoneCheck(): Promise<void> {
    const before = this.now;
    if (before.effect) await this.setEffect(null);
    await this.setColour('tricolour');
    if (this.now.colour === 'tricolour') this.checking = before;
  }

  /** Saves the answer and puts the light back. With no colour chosen before, the three stay. */
  async answerZones(one: boolean): Promise<void> {
    const before = this.checking;
    this.checking = null;
    await this.#change(() => ipc.setLightZones(one), { one_zone: one });
    if (before?.colour && before.zones) await this.setColour(before.colour, hexes(before.zones));
    // The wave needs zones.
    if (before?.effect && !(one && before.effect === 'wave')) await this.setEffect(before.effect);
  }

  /** Shares the one-write-at-a-time rule of the other controls. */
  #change(write: () => Promise<void>, changed: Partial<Light>): Promise<void> {
    return controls.write('light', async () => {
      await write();
      this.now = { ...this.now, ...changed };
    });
  }
}

export const light = new LightStore();
