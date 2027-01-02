import * as ipc from '../ipc';
import type { Input } from '../ipc';
import { controls } from './controls.svelte';

/** Mouse and keyboard settings of Windows. */
class InputStore {
  now = $state.raw<Input | null>(null);

  read(): void {
    ipc.getInput().then((input) => (this.now = input), (error) => (controls.error = String(error)));
  }
  /** Shown while a slider moves, without setting it. */
  show(part: Partial<Input>): void {
    if (this.now) this.now = { ...this.now, ...part };
  }
  set(part: Partial<Input> = {}): void {
    if (!this.now) return;
    const wanted = { ...this.now, ...part };
    void controls.write('input', async () => {
      try {
        this.now = await ipc.setInput(wanted);
      } catch (error) {
        this.read();
        throw error;
      }
    });
  }
}

export const input = new InputStore();
