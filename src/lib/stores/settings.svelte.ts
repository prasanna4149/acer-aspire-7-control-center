import { listen } from '@tauri-apps/api/event';
import * as ipc from '../ipc';
import type { Config, Option, Profile } from '../ipc';
import { inUse } from '../profiles';
import { controls, type Group } from './controls.svelte';
import { light } from './light.svelte';
import { live } from './live.svelte';

/** The saved settings. The one place that reads them, also for `light` and `controls`. */
class SettingsStore {
  config = $state.raw<Config | null>(null);

  start(): void {
    void this.#read();
    // A key, a rule, an import or the other window changed them.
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
    return this.write(option, () => ipc.setOption(option, on));
  }

  write(groups: Group | Group[], action: () => Promise<unknown>): Promise<void> {
    return controls.write(groups, async () => {
      try {
        await action();
      } finally {
        await this.#read();
      }
    });
  }

  #read(): Promise<void> {
    return ipc.getConfig().then(
      (config) => {
        this.config = config;
        light.now = config.light;
        controls.matchCharger = config.match_charger;
      },
      () => undefined,
    );
  }
}

export const settings = new SettingsStore();
