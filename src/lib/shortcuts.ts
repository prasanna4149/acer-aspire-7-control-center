import type { ShortcutAction, ShortcutKeys } from './ipc';
import { MODES } from './modes';
import { strings } from './strings';

/** Windows key codes with a name that is not the character itself. */
const NAMES: Record<number, string> = {
  0x20: 'Space', 0x21: 'Page Up', 0x22: 'Page Down', 0x23: 'End', 0x24: 'Home', 0x25: 'Left', 0x26: 'Up', 0x27: 'Right', 0x28: 'Down',
  0x2d: 'Insert', 0x2e: 'Delete', 0x6a: 'Num *', 0x6b: 'Num +', 0x6d: 'Num -', 0x6e: 'Num .', 0x6f: 'Num /',
  0xba: ';', 0xbb: '=', 0xbc: ',', 0xbd: '-', 0xbe: '.', 0xbf: '/', 0xc0: '`', 0xdb: '[', 0xdc: '\\', 0xdd: ']', 0xde: "'", 0xe2: '\\',
};

export function vkName(key: number): string {
  if (NAMES[key]) return NAMES[key];
  if ((key >= 0x30 && key <= 0x39) || (key >= 0x41 && key <= 0x5a)) return String.fromCharCode(key);
  if (key >= 0x60 && key <= 0x69) return `Num ${key - 0x60}`;
  if (key >= 0x70 && key <= 0x87) return `F${key - 0x6f}`;
  return `Key ${key}`;
}

/** A key of 0 is not pressed yet. */
export function keyNames(keys: ShortcutKeys): string[] {
  const { win, ctrl, alt, shift } = strings.modifiers;
  return [keys.win && win, keys.ctrl && ctrl, keys.alt && alt, keys.shift && shift, keys.key > 0 && vkName(keys.key)].filter((name) => name !== false);
}

type Press = Pick<KeyboardEvent, 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey' | 'keyCode'>;
/** Shift, Ctrl, Alt, both Windows keys, and Alt Gr as some browsers report it. */
const MODIFIERS = [0x10, 0x11, 0x12, 0x5b, 0x5c, 0xe1];

/** `keyCode` is the Windows key code, which is what Windows asks for. It follows the keyboard layout, unlike `code`. */
export const pressed = (e: Press): ShortcutKeys => ({
  ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey, win: e.metaKey, key: MODIFIERS.includes(e.keyCode) ? 0 : e.keyCode,
});

export const sameKeys = (a: ShortcutKeys, b: ShortcutKeys) =>
  a.key === b.key && a.ctrl === b.ctrl && a.alt === b.alt && a.shift === b.shift && a.win === b.win;

/** Do not record until Windows has released the existing shortcuts. */
export async function pauseForRecording(pause: (on: boolean) => Promise<void>, stillHere: () => boolean): Promise<boolean> {
  await pause(true);
  if (stillHere()) return true;
  await pause(false);
  return false;
}

export function actionName(action: ShortcutAction): string {
  switch (action.kind) {
    case 'mode': return MODES.find((mode) => mode.id === action.mode)?.name ?? action.mode;
    case 'next-mode': return strings.nextMode;
    case 'fan': return strings.fansOn(strings.fanModes[action.mode]);
    case 'full-speed': return strings.fullStart;
    case 'light-up': return strings.lightUp;
    case 'light-down': return strings.lightDown;
    case 'light-switch': return strings.lightSwitch;
    case 'profile': return strings.shortcutProfile(action.name);
    case 'window': return strings.openApp;
    case 'overlay': return strings.shortcutOverlay;
    case 'open': return action.target || strings.shortcutOpen;
    case 'type': return action.text ? `${strings.shortcutType}: ${action.text}` : strings.shortcutType;
  }
}

/** Everything a shortcut can do, in groups. `open` and `type` still need their text. */
export function choices(profiles: readonly string[]): { group: string; actions: ShortcutAction[] }[] {
  const groups = strings.shortcutGroups;
  const all: { group: string; actions: ShortcutAction[] }[] = [
    { group: groups.modes, actions: [...MODES.map(({ id }) => ({ kind: 'mode' as const, mode: id })), { kind: 'next-mode' }] },
    { group: groups.fans, actions: [{ kind: 'fan', mode: 'automatic' }, { kind: 'fan', mode: 'maximum' }, { kind: 'fan', mode: 'custom' }, { kind: 'full-speed' }] },
    { group: groups.light, actions: [{ kind: 'light-up' }, { kind: 'light-down' }, { kind: 'light-switch' }] },
    { group: groups.profiles, actions: profiles.map((name) => ({ kind: 'profile' as const, name })) },
    { group: groups.more, actions: [{ kind: 'window' }, { kind: 'overlay' }, { kind: 'open', target: '' }, { kind: 'type', text: '' }] },
  ];
  return all.filter(({ actions }) => actions.length > 0);
}
