import { expect, test, vi } from 'vitest';
import type { MouseSettings, MouseStatus } from '../ipc';

const ipc = vi.hoisted(() => ({ readMouse: vi.fn(), saveMouse: vi.fn(), getPlugged: vi.fn(), previewMouseLight: vi.fn(async () => undefined), backUpMouse: vi.fn() }));
vi.mock('../ipc', () => ipc);
import { mouse } from './mouse.svelte';

const settings = { stages: [], stage: 0, polling_hz: 1000, fire_ms: 17, light: { mode: 1 }, buttons: [] } as unknown as MouseSettings;
const status = (part: Partial<MouseSettings> = {}): MouseStatus => ({ settings: { ...settings, ...part }, undo: 'none', backup: true, other_program: false });

test('a change made during a save is not lost', async () => {
  ipc.readMouse.mockResolvedValue(status());
  await mouse.read();
  mouse.change({ polling_hz: 125 });
  let finish = (_: MouseStatus) => {};
  ipc.saveMouse.mockReturnValue(new Promise<MouseStatus>((r) => (finish = r)));
  const saving = mouse.save();
  mouse.change({ fire_ms: 50 });
  finish(status({ polling_hz: 125 }));
  await saving;
  expect(mouse.draft?.fire_ms).toBe(50);
  expect(mouse.changes).toBe(1);
  mouse.discard();
});

test("saving works again once the maker's program is closed", async () => {
  ipc.readMouse.mockResolvedValue({ ...status(), other_program: true });
  ipc.getPlugged.mockResolvedValue({ mouse: true, keyboard: true, other_program: false });
  await mouse.read();
  mouse.change({ polling_hz: 250 });
  expect(mouse.canSave).toBe(false);
  mouse.plugged = { mouse: true, keyboard: true } as never;
  const stop = mouse.watch();
  ipc.readMouse.mockReturnValue(new Promise(() => {}));
  await vi.waitFor(() => expect(mouse.status?.other_program).toBe(false));
  stop();
});
