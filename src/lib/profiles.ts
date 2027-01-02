import { DEFAULT_CURVE } from './curve';
import type { Boost, ChargeChoice, Curve, FanMode, Light, PowerMode, Profile, ProfileResult } from './ipc';
import { MODES } from './modes';
import { strings } from './strings';

export interface Now {
  power_mode: PowerMode | null;
  fan_mode: FanMode | null;
  curve: Curve | null;
  light: Light;
  refresh_hz: number | null;
  screen_pct: number | null;
  boost: Boost | null;
  charge: ChargeChoice | null;
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** Without a limit its numbers mean nothing. */
const limit = (charge: ChargeChoice | null | undefined) => (charge ? (charge.on ? [charge.start, charge.stop] : []) : null);

/** Worked out from the choices, never stored, so it is right after a change by hand. */
export function inUse(profile: Profile, now: Now): boolean {
  const { colour, zones, brightness, breathing, effect } = profile.light;
  const pairs: [unknown, unknown][] = [
    [profile.power_mode, now.power_mode],
    [profile.fan_mode, now.fan_mode],
    [profile.curve, now.curve ?? DEFAULT_CURVE],
    [colour, now.light.colour],
    [zones, now.light.zones],
    [brightness, now.light.brightness],
    [breathing, now.light.breathing],
    // With a colour and no effect the profile means a still light.
    [effect ?? (colour ? 'still' : null), now.light.effect ?? 'still'],
    [profile.refresh_hz, now.refresh_hz],
    [profile.screen_pct ?? null, now.screen_pct],
    [profile.boost ?? null, now.boost],
    [limit(profile.charge), limit(now.charge)],
    // The mouse is left out: it would have to be read each time.
  ];
  const set = pairs.filter(([wanted]) => wanted !== null);
  return set.length > 0 && set.every(([wanted, is]) => same(wanted, is));
}

export function summary(profile: Profile): string {
  const { colour, brightness, effect } = profile.light;
  return [
    MODES.find((mode) => mode.id === profile.power_mode)?.name,
    profile.fan_mode && strings.fansOn(strings.fanModes[profile.fan_mode]),
    brightness === 0 ? strings.lightOff : (effect ? strings.lightOn(strings.effects[effect].name) : colour && strings.lightOn(strings.colourNames[colour])),
    profile.refresh_hz && strings.hz(profile.refresh_hz),
    profile.screen_pct != null && strings.screenOn(profile.screen_pct),
    profile.boost && strings.boostIn,
    profile.charge && strings.chargeTo(profile.charge.on ? profile.charge.stop : 100),
    profile.mouse && strings.mouseIn(profile.mouse),
  ]
    .filter(Boolean)
    .join(' · ');
}

export function profileIssue(result: ProfileResult): string | null {
  if (result.interrupted) return 'Profile interrupted. Review the last attempt in Modes before making changes.';
  if (result.running) return null;
  const failed = result.rows.filter((r) => r.status === 'Failed' || r.status === 'Unknown');
  if (failed.length) return failed.map((r) => r.detail).join(' ');
  if (result.rows.some((r) => r.status === 'Restored' || (r.status === 'Skipped' && r.part !== 'Gpu'))) {
    return 'Some settings were restored or skipped. Review the last attempt in Modes.';
  }
  return null;
}
