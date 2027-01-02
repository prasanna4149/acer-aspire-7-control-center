import { SvelteSet } from 'svelte/reactivity';
import * as ipc from '../ipc';
import { profileIssue } from '../profiles';
import { gpuIsOn } from '../format';
import { live } from './live.svelte';
import type { FanMode, PowerMode, Profile } from '../ipc';

/** Things that can change at the same time. Within one, a second click is ignored until the first is done. */
export type Group =
  | 'mode' | 'fans' | 'light' | 'screen' | 'charging' | 'keys' | 'touchpad' | 'camera' | 'airplane'
  | 'profiles' | 'mouse-profiles' | 'input' | 'autostart' | 'old-app' | 'backup' | 'boost' | 'gpu-app' | 'shortcuts' | 'link' | 'overlay' | ipc.Option;

/** All a profile can set. */
const PROFILE: Group[] = ['mode', 'fans', 'light', 'screen', 'boost', 'charging'];
/** All an imported backup can set. */
export const BACKUP: Group[] = [...PROFILE, 'keys', 'profiles', 'mouse-profiles', 'overlay', 'shortcuts', 'backup'];

/** What was sent since the app started. The laptop reports none of it, so nothing is guessed. */
class Controls {
  // What the app has sent, from any window or a key. Shown at once after a click here.
  powerMode = $derived<PowerMode | null>(live.now?.power_mode ?? null);
  fanMode = $derived<FanMode | null>(live.now?.fan_mode ?? null);
  /** Filled by the settings store. */
  matchCharger = $state(false);
  #busy = new SvelteSet<Group>();
  /** What to do once the warning before switching the GPU off is accepted. */
  asking = $state.raw<(() => Promise<void>) | null>(null);
  error = $state<string | null>(null);

  setPowerMode(mode: PowerMode): Promise<void> {
    return this.#ask(mode, () =>
      this.write('mode', async () => {
        const warning = await ipc.setPowerMode(mode);
        this.powerMode = mode;
        if (warning) throw warning;
      }),
    );
  }

  applyProfile(profile: Profile): Promise<void> {
    return this.#ask(profile.power_mode, () => this.#profile(() => ipc.applyProfile(profile.name)));
  }

  retryProfile(id: number): Promise<void> {
    return this.#profile(() => ipc.retryProfile(id));
  }

  #profile(send: () => Promise<ipc.ProfileResult>): Promise<void> {
    return this.write(PROFILE, async () => {
      const result = await send();
      if (live.now) live.now = { ...live.now, profile_result: result };
      this.error = profileIssue(result);
    });
  }

  agree(): void {
    void this.asking?.();
    this.asking = null;
  }

  /** Warns first when the mode closes programs, also before the first reading says what the laptop can do. */
  #ask(mode: PowerMode | null, action: () => Promise<void>): Promise<void> {
    const closesPrograms = mode === 'power-saving' && live.now?.capabilities?.nvidia_off !== false && live.now?.gpu?.state !== 'off';
    // Real switches are confirmed by the backend against a fresh process list.
    if (!live.now?.sample || !closesPrograms) return action();
    this.asking = action;
    return Promise.resolve();
  }

  /** Off, and this app may switch it on. */
  readonly gpuIsOff = $derived(!live.watchOnly && live.now?.gpu?.state === 'off' && !live.now.gpu_switching);

  /** As after a restart, which always brings the GPU back. */
  readonly gpuIsLeftOn = $derived(
    this.powerMode === 'power-saving' && live.now?.capabilities?.nvidia_off === true && !live.now.gpu_switching && gpuIsOn(live.now.gpu),
  );

  cancelGpuSwitch(id: number): Promise<void> {
    return this.write('mode', () => ipc.cancelGpuSwitch(id));
  }

  turnGpuOn(): Promise<void> {
    return this.write('mode', () => ipc.turnGpuOn());
  }

  setFanMode(mode: FanMode): Promise<void> {
    return this.write('fans', async () => {
      await ipc.setFanMode(mode);
      this.fanMode = mode;
    });
  }

  /** For a minute. Off also ends it when the laptop was too hot. */
  setFullSpeed(on: boolean): Promise<void> {
    return this.write('fans', () => ipc.setFullSpeed(on));
  }

  setRefreshRate(hz: number): Promise<void> {
    return this.write('screen', () => ipc.setRefreshRate(hz));
  }

  setMatchCharger(on: boolean): Promise<void> {
    return this.write('screen', async () => {
      // Saved first by the backend, so the switch is on even if the screen did not change.
      this.matchCharger = on;
      await ipc.setMatchCharger(on);
    });
  }

  setChargeLimit(limit: [number, number] | null): Promise<void> {
    return this.write('charging', async () => {
      const charge_limit = await ipc.setChargeLimit(limit);
      // Shown at once; the live reading follows.
      if (live.now) live.now = { ...live.now, charge_limit };
    });
  }

  isBusy(group: Group): boolean {
    return this.#busy.has(group);
  }

  /** One change at a time in each group, so that a slow one does not hold up the others. The choice
      only moves when the write worked. */
  async write(groups: Group | Group[], action: () => Promise<void>): Promise<void> {
    const mine = [groups].flat();
    if (mine.some((group) => this.#busy.has(group))) return;
    for (const group of mine) this.#busy.add(group);
    this.#showBusy();
    this.error = null;
    try {
      await action();
    } catch (error) {
      // Another one may have failed since this one began.
      this.error = this.error ? `${this.error}. ${String(error)}` : String(error);
    } finally {
      for (const group of mine) this.#busy.delete(group);
      this.#showBusy();
    }
  }

  /** The pointer shows it too (base.css). */
  #showBusy(): void {
    document.documentElement.toggleAttribute('data-busy', this.#busy.size > 0);
  }
}

export const controls = new Controls();
