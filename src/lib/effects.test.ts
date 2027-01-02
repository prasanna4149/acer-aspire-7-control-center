import { expect, test } from 'vitest';
import { FOLLOWING, MOVING, beat, preview, usesColours } from './effects';
import { strings } from './strings';

test('effects with colours of their own have a picture, the others show the chosen ones', () => {
  expect(preview('spectrum', 0)).toEqual([[255, 0, 0], [255, 0, 0], [255, 0, 0]]);
  // Runs to the right.
  expect(preview('wave', 3 + 1.2)![1]).toEqual(preview('wave', 3)![0]);
  for (const effect of [...MOVING, ...FOLLOWING]) {
    if (usesColours(effect)) expect(preview(effect, 1)).toBeNull();
    expect(strings.effects[effect].name).toBeTruthy();
  }
  expect(beat(0.2)).toBeCloseTo(1);
  expect(beat(1.2)).toBeCloseTo(0.2);
});
