import type { MacroStep, MouseAction } from './ipc';
import { keyName } from './keys';
import { strings } from './strings';

/** The mouse keeps at most this many steps for one macro. A pause takes one more for every 127 ms. */
export const MOST_STEPS = 127;
const LONGEST_MS = 10_000;

export const stepsUsed = (steps: readonly MacroStep[]) => steps.reduce((sum, step) => sum + 1 + Math.floor(step.wait_ms / MOST_STEPS), 0);

/** Writes down keys as they are pressed. Every key that went down comes up again, also when recording ends first. */
export class Recorder {
  steps: MacroStep[] = [];
  #last = 0;

  press(key: number, down: boolean, time: number): boolean {
    // A held key repeats, and a key may have gone down before recording began.
    if (this.#isDown(key) === down) return false;
    const before = this.steps.at(-1);
    if (before) before.wait_ms = Math.min(LONGEST_MS, Math.max(1, Math.round(time - this.#last)));
    this.steps.push({ key, down, wait_ms: 20 });
    this.#last = time;
    return true;
  }

  /** How long nothing but the last key has happened. */
  heldFor(time: number): number {
    return time - this.#last;
  }

  finish(): MacroStep[] {
    const held = [...new Set(this.steps.map((step) => step.key))].filter((key) => this.#isDown(key));
    for (const key of held) this.steps.push({ key, down: false, wait_ms: 20 });
    return this.steps;
  }

  #isDown = (key: number) => this.steps.findLast((step) => step.key === key)?.down ?? false;
}

/** Takes one press out, with the release that belongs to it. */
export function without(steps: readonly MacroStep[], index: number): MacroStep[] {
  const { key, down } = steps[index]!;
  const other = down ? steps.findIndex((step, i) => i > index && step.key === key) : steps.findLastIndex((step, i) => i < index && step.key === key);
  return steps.filter((_, i) => i !== index && i !== other);
}

/** What a button does, in a few words. */
export function actionName(action: MouseAction): string {
  switch (action.kind) {
    case 'plain': return strings.functions[action.function];
    case 'media': return strings.mediaKeys[action.key];
    case 'shortcut': {
      const held = (['ctrl', 'shift', 'alt', 'win'] as const).filter((name) => action[name]);
      return [...held.map((name) => strings.modifiers[name]), keyName(action.key)].join(' + ');
    }
    case 'macro': return strings.macroKeys(action.steps.filter((step) => step.down).length);
    case 'other': return strings.otherFunction;
  }
}
