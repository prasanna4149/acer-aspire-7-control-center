import { listen } from '@tauri-apps/api/event';
import { getHistory, getLive, type Live } from '../ipc';
import { MISSED_MS, sensorState, addSample, toSample, withKept, type Sample } from './history';

class LiveStore {
  #expiry?: ReturnType<typeof setTimeout>;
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
    const time = live.sampled_at;
    const now = Date.now();
    const stale = sensorState(live, now) === 'stale';
    clearTimeout(this.#expiry);
    this.now = stale ? { ...live, fans: null } : live;
    if (!stale && live.fans) {
      this.#expiry = setTimeout(() => {
        this.now = { ...live, fans: null };
      }, MISSED_MS - (now - time));
    }
    // The accent colour follows the mode (tokens.css).
    if (live.power_mode) document.documentElement.dataset.mode = live.power_mode;
    const last = this.history.at(-1)?.time ?? 0;
    if (!stale && time !== last) this.history = addSample(this.history, toSample(live, time));
    // Just opened, or back from the taskbar: the backend went on reading.
    if (stale || time - last > MISSED_MS) void getHistory().then((kept) => (this.history = withKept(kept, this.history)), () => undefined);
  }
}

export const live = new LiveStore();
