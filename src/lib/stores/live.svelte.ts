import { listen } from '@tauri-apps/api/event';
import { getLive, type Live } from '../ipc';
import { addSample, toSample, type Sample } from './history';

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
    this.history = addSample(this.history, toSample(live, Date.now()));
  }
}

export const live = new LiveStore();
