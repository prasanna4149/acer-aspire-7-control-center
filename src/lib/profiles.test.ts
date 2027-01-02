import { expect, test } from 'vitest';
import { DEFAULT_CURVE } from './curve';
import type { Profile } from './ipc';
import { inUse, type Now } from './profiles';

const now: Now = {
  power_mode: 'quiet', fan_mode: 'custom', curve: null, refresh_hz: 60, screen_pct: 40, boost: null, charge: { on: true, start: 60, stop: 80 },
  light: { colour: 'rose', zones: null, custom: null, own: [], brightness: 2, breathing: null, effect: null, sleep_s: null, restore: true, one_zone: null },
};
const empty: Profile = {
  name: 'A', power_mode: null, fan_mode: null, curve: null, refresh_hz: null, screen_pct: null, boost: null, charge: null, mouse: null,
  light: { colour: null, zones: null, brightness: null, breathing: null, effect: null },
};

test('a profile is in use when every part it has is', () => {
  const profile: Profile = { ...empty, power_mode: 'quiet', fan_mode: 'custom', curve: DEFAULT_CURVE, light: { ...empty.light, brightness: 2 } };
  expect(inUse(profile, now)).toBe(true);
  expect(inUse(profile, { ...now, power_mode: 'performance' })).toBe(false);
  expect(inUse(profile, { ...now, curve: { ...DEFAULT_CURVE, gpu: DEFAULT_CURVE.cpu } })).toBe(false);
  expect(inUse({ ...profile, light: { ...empty.light, brightness: 0 } }, now)).toBe(false);
  expect(inUse({ ...profile, refresh_hz: 144 }, now)).toBe(false);
  expect(inUse({ ...profile, screen_pct: 40, charge: { on: true, start: 60, stop: 80 } }, now)).toBe(true);
  expect(inUse({ ...profile, screen_pct: 50 }, now)).toBe(false);
  expect(inUse({ ...profile, charge: { on: false, start: 60, stop: 80 } }, now)).toBe(false);
});

test('a profile without any part is never in use', () => {
  expect(inUse(empty, now)).toBe(false);
});
