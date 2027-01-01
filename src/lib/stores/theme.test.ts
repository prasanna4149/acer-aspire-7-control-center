import { expect, test } from 'vitest';
import { parseTheme } from './theme.svelte';

test('follows Windows, and only a known saved choice changes that', () => {
  expect(parseTheme(null)).toBe('windows');
  expect(parseTheme('junk')).toBe('windows');
  expect(parseTheme('light')).toBe('light');
  expect(parseTheme('dark')).toBe('dark');
  expect(parseTheme('windows')).toBe('windows');
});
