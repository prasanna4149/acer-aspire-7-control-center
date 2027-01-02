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
  /** A version newer than this one. */
  newVersion = $state<string | null>(null);

  start(): void {
    void this.#read();
    // A key, a rule, an import or the other window changed them.
    void listen('config:changed', () => this.#read());
  }

  inUse(profile: Profile): boolean {
    const attempt = live.now?.profile_result;
    if (attempt?.name === profile.name && (attempt.interrupted || attempt.running ||
        attempt.rows.some((r) => ['Failed', 'Unknown', 'Restored'].includes(r.status) || (r.status === 'Skipped' && r.part !== 'Gpu')))) return false;
    return inUse(profile, {
      power_mode: controls.powerMode,
      fan_mode: controls.fanMode,
      curve: this.config?.curve ?? null,
      light: light.now,
      refresh_hz: live.now?.refresh_hz ?? null,
      screen_pct: live.now?.screen_pct ?? null,
      boost: this.config?.boost ?? null,
      charge: this.config?.charge ?? null,
    });
  }

  set(option: Option, on: boolean): Promise<void> {
    return this.write(option, () => ipc.setOption(option, on));
  }

  /** Opens a page in the browser or in the Windows settings. */
  open(link: ipc.Link | 'release'): void {
    void controls.write('link', () => (link === 'release' ? ipc.openRelease() : ipc.openLink(link)));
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
    void ipc.getNewVersion().then((version) => (this.newVersion = version), () => undefined);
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
