import { expect, test } from 'vitest';
import { chipName, ghz, heat } from './format';

test('short chip names', () => {
  expect(chipName('Intel(R) Core(TM) 5 210H')).toBe('Core 5 210H');
  expect(chipName('NVIDIA GeForce RTX 4050 Laptop GPU')).toBe('RTX 4050 Laptop');
  expect(chipName('Intel(R) Graphics')).toBe('Graphics');
});

test('clock units', () => {
  expect(ghz(210)).toBe('210 MHz');
  expect(ghz(2370)).toBe('2.37 GHz');
});

test('heat limits', () => {
  expect([74, 75, 89, 90].map(heat)).toEqual(['cool', 'warm', 'warm', 'hot']);
});
