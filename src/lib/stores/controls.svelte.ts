import * as ipc from '../ipc';
import { live } from './live.svelte';
import type { FanMode, PowerMode, Profile } from '../ipc';

/** What was sent since the app started. The laptop reports none of it, so nothing is guessed. */
class Controls {
  // What the app has sent, from any window or a key. Shown at once after a click here.
  powerMode = $derived<PowerMode | null>(live.now?.power_mode ?? null);
  fanMode = $derived<FanMode | null>(live.now?.fan_mode ?? null);
  /** Filled by the settings store. */
  matchCharger = $state(false);
  busy = $state(false);
  /** What to do once the warning before switching the GPU off is accepted. */
  asking = $state.raw<(() => Promise<void>) | null>(null);
  error = $state<string | null>(null);

  setPowerMode(mode: PowerMode): Promise<void> {
    return this.#ask(mode, () =>
      this.write(async () => {
        this.error = await ipc.setPowerMode(mode);
        this.powerMode = mode;
      }),
    );
  }

  applyProfile(profile: Profile): Promise<void> {
    return this.#ask(profile.power_mode, () => this.write(() => ipc.applyProfile(profile.name)));
  }

  agree(): void {
    void this.asking?.();
    this.asking = null;
  }

  /** Warns first when the mode closes programs, also before the first reading says what the laptop can do. */
  #ask(mode: PowerMode | null, action: () => Promise<void>): Promise<void> {
    const closesPrograms = mode === 'power-saving' && live.now?.capabilities?.nvidia_off !== false && live.now?.gpu?.state !== 'off';
    if (!closesPrograms) return action();
    this.asking = action;
    return Promise.resolve();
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
    this.#setBusy(true);
    this.error = null;
    try {
      await action();
    } catch (error) {
      this.error = String(error);
    } finally {
      this.#setBusy(false);
    }
  }

  /** The pointer shows it too (base.css). */
  #setBusy(busy: boolean): void {
    this.busy = busy;
    document.documentElement.toggleAttribute('data-busy', busy);
  }
}

export const controls = new Controls();
