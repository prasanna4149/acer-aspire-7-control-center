import { listen } from '@tauri-apps/api/event';
import * as ipc from '../ipc';
import type { Config, Option, Profile } from '../ipc';
import { inUse } from '../profiles';
import { controls } from './controls.svelte';
import { light } from './light.svelte';
import { live } from './live.svelte';

/** The app's own settings and the quick switches. */
class SettingsStore {
  config = $state.raw<Config | null>(null);

  start(): void {
    void this.#read();
    void listen('config:changed', () => this.#read());
  }

  inUse(profile: Profile): boolean {
    return inUse(profile, {
      power_mode: controls.powerMode,
      fan_mode: controls.fanMode,
      curve: this.config?.curve ?? null,
      light: light.now,
      refresh_hz: live.now?.refresh_hz ?? null,
    });
  }

  set(option: Option, on: boolean): Promise<void> {
    return this.#write(() => ipc.setOption(option, on));
  }

  write(action: () => Promise<unknown>): Promise<void> {
    return this.#write(action);
  }

  #write(action: () => Promise<unknown>): Promise<void> {
    return controls.write(async () => {
      try {
        await action();
      } finally {
        await this.#read();
      }
    });
  }

  #read(): Promise<void> {
    return ipc.getConfig().then(
      (config) => void (this.config = config),
      () => undefined,
    );
  }
}

export const settings = new SettingsStore();
