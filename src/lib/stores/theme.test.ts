import { expect, test } from 'vitest';
import { parseTheme } from './theme.svelte';

test('starts dark, and only a known saved choice changes that', () => {
  expect(parseTheme(null)).toBe('dark');
  expect(parseTheme('junk')).toBe('dark');
  expect(parseTheme('light')).toBe('light');
  expect(parseTheme('windows')).toBe('windows');
});
