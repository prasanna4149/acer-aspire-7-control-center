import * as ipc from '../ipc';
import { live } from './live.svelte';
import type { FanMode, PowerMode } from '../ipc';

/** What was sent since the app started. The laptop reports none of it, so nothing is guessed. */
class Controls {
  // What the app has sent, from any window or a key. Shown at once after a click here.
  powerMode = $derived<PowerMode | null>(live.now?.power_mode ?? null);
  fanMode = $derived<FanMode | null>(live.now?.fan_mode ?? null);
  matchCharger = $state(false);
  busy = $state(false);
  /** True while the warning before switching the GPU off is shown. */
  asking = $state(false);
  error = $state<string | null>(null);

  start(): void {
    ipc.getConfig().then(
      (config) => (this.matchCharger = config.match_charger),
      () => undefined,
    );
  }

  setPowerMode(mode: PowerMode, agreed = false): Promise<void> {
    const closesPrograms = mode === 'power-saving' && live.now?.capabilities?.nvidia_off && live.now.gpu?.state !== 'off';
    this.asking = !!closesPrograms && !agreed;
    if (this.asking) return Promise.resolve();
    return this.write(async () => {
      this.error = await ipc.setPowerMode(mode);
      this.powerMode = mode;
    });
  }

  turnGpuOn(): Promise<void> {
    return this.write(() => ipc.turnGpuOn());
  }

  setFanMode(mode: FanMode): Promise<void> {
    return this.write(async () => {
      await ipc.setFanMode(mode);
      this.fanMode = mode;
    });
  }

  setRefreshRate(hz: number): Promise<void> {
    return this.write(() => ipc.setRefreshRate(hz));
  }

  setMatchCharger(on: boolean): Promise<void> {
    return this.write(async () => {
      // Saved first by the backend, so the switch is on even if the screen did not change.
      this.matchCharger = on;
      await ipc.setMatchCharger(on);
    });
  }

  setChargeLimit(limit: [number, number] | null): Promise<void> {
    return this.write(async () => {
      const charge_limit = await ipc.setChargeLimit(limit);
      // Shown at once; the live reading follows.
      if (live.now) live.now = { ...live.now, charge_limit };
    });
  }

  /** One change at a time. The choice only moves when the write worked. */
  async write(action: () => Promise<void>): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    this.error = null;
    try {
      await action();
    } catch (error) {
      this.error = String(error);
    } finally {
      this.busy = false;
    }
  }
}

export const controls = new Controls();
