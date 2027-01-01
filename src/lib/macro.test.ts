import { expect, test } from 'vitest';
import { keyName, usbCode } from './keys';
import { Recorder, actionName, stepsUsed, without } from './macro';

const A = usbCode('KeyA')!;
const SHIFT = usbCode('ShiftLeft')!;

test('records presses with their pauses and lets every key go', () => {
  const recorder = new Recorder();
  expect(recorder.press(A, false, 0)).toBe(false);
  recorder.press(SHIFT, true, 1000);
  recorder.press(A, true, 1100.4);
  expect(recorder.press(A, true, 1130)).toBe(false);
  recorder.press(A, false, 1400);
  expect(recorder.finish()).toEqual([
    { key: SHIFT, down: true, wait_ms: 100 },
    { key: A, down: true, wait_ms: 300 },
    { key: A, down: false, wait_ms: 20 },
    { key: SHIFT, down: false, wait_ms: 20 },
  ]);
  expect(stepsUsed(recorder.steps)).toBe(6);
});

test('a key goes out with both its steps', () => {
  const steps = [true, false, true, false].map((down) => ({ key: A, down, wait_ms: 1 }));
  expect(without(steps, 1)).toEqual(steps.slice(2));
  expect(without(steps, 2)).toEqual(steps.slice(0, 2));
});

test('names what a button does', () => {
  expect(actionName({ kind: 'shortcut', ctrl: true, shift: true, alt: false, win: false, key: A })).toBe('Ctrl + Shift + A');
  expect(actionName({ kind: 'macro', held: false, times: 1, steps: [{ key: A, down: true, wait_ms: 1 }, { key: A, down: false, wait_ms: 1 }] })).toBe('Macro, 1 key');
  expect([usbCode('F12'), usbCode('Digit0'), usbCode('NumpadEnter'), usbCode('ArrowUp')]).toEqual([0x45, 0x27, 0x58, 0x52]);
  expect(keyName(0x1e)).toBe('1');
});
