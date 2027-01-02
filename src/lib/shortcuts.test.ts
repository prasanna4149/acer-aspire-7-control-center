import { expect, test } from 'vitest';
import { actionName, choices, keyNames, pressed } from './shortcuts';

const press = (keyCode: number, held = '') => pressed({ ctrlKey: held.includes('c'), altKey: held.includes('a'), shiftKey: held.includes('s'), metaKey: held.includes('w'), keyCode });

test('a modifier alone is not a key yet', () => {
  expect(press(0x11, 'c').key).toBe(0);
  expect(keyNames(press(0x12, 'ca'))).toEqual(['Ctrl', 'Alt']);
  expect(keyNames(press(0x51, 'caws'))).toEqual(['Windows', 'Ctrl', 'Alt', 'Shift', 'Q']);
});

test('keys have the name that is on them', () => {
  expect([0x7c, 0x87, 0x62, 0x6b, 0x26, 0xbf, 0x35].map((key) => keyNames(press(key))[0])).toEqual(['F13', 'F24', 'Num 2', 'Num +', 'Up', '/', '5']);
});

test('every choice has its own name, and no group is empty', () => {
  const names = choices(['Night', 'Game']).flatMap(({ actions }) => actions.map(actionName));
  expect(new Set(names).size).toBe(names.length);
  expect(choices([]).every(({ actions }) => actions.length > 0)).toBe(true);
});
