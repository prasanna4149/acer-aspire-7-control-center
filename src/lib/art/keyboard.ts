/** The laptop's key layout, in units of one letter key. Three light zones: left, middle, right. */
type Key = [text: string, width: number];
const ones = (text: string): Key[] => [...text].map((c) => [c, 1]);

const MAIN: Key[][] = [
  ['Esc', ...Array.from({ length: 12 }, (_, i) => `F${i + 1}`), 'Ins', 'Prt', 'Del'].map((t): Key => [t, 0.9375]),
  [...ones('`1234567890-='), ['Back', 2]],
  [['Tab', 1.5], ...ones('QWERTYUIOP[]'), ['\\', 1.5]],
  [['Caps', 1.75], ...ones("ASDFGHJKL;'"), ['Enter', 2.25]],
  [['Shift', 2.25], ...ones('ZXCVBNM,./'), ['Shift', 1.75], ['↑', 1]],
  [['Ctrl', 1.25], ['Fn', 1], ['Win', 1], ['Alt', 1.25], ['', 5.5], ['Alt', 1], ['Ctrl', 1], ...ones('←↓→')],
];
const PAD: Key[][] = [
  [['Home', 1], ['End', 1], ['PgUp', 1], ['PgDn', 1]],
  [['Num', 1], ...ones('/*−')],
  ones('789+'),
  ones('456+'),
  [...ones('123'), ['Ent', 1]],
  [['0', 2], ['.', 1], ['Ent', 1]],
];
const PAD_START = 15.35;
export const TOTAL_WIDTH = 19.35;

export const keys = MAIN.flatMap((main, row) => {
  const place = (list: Key[], start: number) => {
    let x = start;
    return list.map(([text, width]) => {
      const zone = Math.min(Math.floor(((x + width / 2) / TOTAL_WIDTH) * 3), 2) + 1;
      const key = { row, x, width, text, zone };
      x += width;
      return key;
    });
  };
  return [...place(main, 0), ...place(PAD[row] ?? [], PAD_START)];
});
