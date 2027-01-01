import { listen } from '@tauri-apps/api/event';
import { getHistory, getLive, type Live } from '../ipc';
import { addSample, toSample, withKept, type Sample } from './history';

/** With a window in front there is a reading every 1 to 3 seconds. */
const MISSED_MS = 5000;

class LiveStore {
  now = $state.raw<Live | null>(null);
  history = $state.raw<Sample[]>([]);

  /** Another laptop model: nothing that goes to its firmware can be used. */
  watchOnly = $derived(this.now?.known_laptop === false);

  async start(): Promise<void> {
    await listen<Live>('live:changed', ({ payload }) => this.#add(payload));
    const latest = await getLive();
    if (!this.now && latest.gpu) this.#add(latest);
  }

  #add(live: Live): void {
    this.now = live;
    // The accent colour follows the mode (tokens.css).
    if (live.power_mode) document.documentElement.dataset.mode = live.power_mode;
    const time = Date.now();
    const last = this.history.at(-1)?.time ?? 0;
    this.history = addSample(this.history, toSample(live, time));
    // Just opened, or back from the taskbar: the backend went on reading.
    if (time - last > MISSED_MS) void getHistory().then((kept) => (this.history = withKept(kept, this.history)), () => undefined);
  }
}

export const live = new LiveStore();
