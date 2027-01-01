import { DEFAULT_CURVE } from './curve';
import type { Curve, FanMode, Light, PowerMode, Profile } from './ipc';
import { MODES } from './modes';
import { strings } from './strings';

export interface Now {
  power_mode: PowerMode | null;
  fan_mode: FanMode | null;
  curve: Curve | null;
  light: Light;
  refresh_hz: number | null;
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** Worked out from the choices, never stored, so it is right after a change by hand. */
export function inUse(profile: Profile, now: Now): boolean {
  const { colour, zones, brightness, breathing } = profile.light;
  const pairs: [unknown, unknown][] = [
    [profile.power_mode, now.power_mode],
    [profile.fan_mode, now.fan_mode],
    [profile.curve, now.curve ?? DEFAULT_CURVE],
    [colour, now.light.colour],
    [zones, now.light.zones],
    [brightness, now.light.brightness],
    [breathing, now.light.breathing],
    [profile.refresh_hz, now.refresh_hz],
  ];
  const set = pairs.filter(([wanted]) => wanted !== null);
  return set.length > 0 && set.every(([wanted, is]) => same(wanted, is));
}

export function summary(profile: Profile): string {
  const { colour, brightness } = profile.light;
  return [
    MODES.find((mode) => mode.id === profile.power_mode)?.name,
    profile.fan_mode && strings.fansOn(strings.fanModes[profile.fan_mode]),
    brightness === 0 ? strings.lightOff : colour && strings.lightOn(strings.colourNames[colour]),
    profile.refresh_hz && strings.hz(profile.refresh_hz),
  ]
    .filter(Boolean)
    .join(' · ');
}
