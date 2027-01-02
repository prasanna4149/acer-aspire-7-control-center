import { listen } from '@tauri-apps/api/event';
import * as ipc from '../ipc';
import type { MouseSettings, MouseStage, MouseStatus } from '../ipc';
import { strings } from '../strings';
import { settings } from './settings.svelte';
import { view } from './view.svelte';

/** Every DPI value the mouse knows. */
export const DPI = [200, 400, 600, 800, 1000, 1200, 1400, 1600, 1800, 2000, 2400, 3200, 4000, 4800, 5600, 6400, 7200, 8000, 8800, 9600, 10400, 11200, 12800];
export const LIGHT_OFF = 13;

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** The external mouse: what is in it, and the changes that wait to be saved. */
class MouseStore {
  plugged = $state.raw<ipc.Plugged | null>(null);
  status = $state.raw<MouseStatus | null>(null);
  /** What the page shows. Changed freely, sent only with `save`. */
  draft = $state.raw<MouseSettings | null>(null);
  /** What is going on with the mouse, in words. */
  working = $state<string | null>(null);
  error = $state<string | null>(null);
  #previewing = false;
  #timer: ReturnType<typeof setTimeout> | undefined;

  readonly saved = $derived(this.status?.settings ?? null);
  /** How many settings differ from the mouse. */
  readonly changes: number = $derived.by(() => {
    const [now, draft] = [this.saved, this.draft];
    if (!now || !draft) return 0;
    const lists = [now.stages.map((s, i) => [s, draft.stages[i]]), now.buttons.map((b, i) => [b, draft.buttons[i]])].flat();
    const single = [[now.stage, draft.stage], [now.polling_hz, draft.polling_hz], [now.fire_ms, draft.fire_ms], [now.light, draft.light]];
    return [...lists, ...single].filter(([a, b]) => !same(a, b)).length;
  });
  readonly canSave = $derived(this.changes > 0 && !this.working && this.status?.backup === true && this.status.undo !== 'unfinished' && !this.status.other_program);

  /** Looks every 2 seconds if the devices are there, while the page is open and in front. */
  watch(): () => void {
    const look = async () => {
      if (!view.focused && this.plugged) return;
      const before = this.plugged?.mouse ?? false;
      this.plugged = await ipc.getPlugged().catch(() => null);
      const now = this.plugged?.mouse ?? false;
      const other_program = this.plugged?.other_program ?? false;
      if (this.status && this.status.other_program !== other_program) this.status = { ...this.status, other_program };
      if (now && !before) void this.read();
      if (!now && before) [this.status, this.draft, this.error, this.#previewing] = [null, null, null, false];
    };
    void look();
    if (this.status) void this.read();
    const timer = setInterval(look, 2000);
    // A profile changed what is in the mouse.
    const told = listen('mouse:changed', () => this.status && this.read()).catch(() => () => undefined);
    return () => {
      void told.then((stop) => stop());
      clearInterval(timer);
      this.#endPreview();
    };
  }

  /** Waiting changes stay. */
  async read(): Promise<void> {
    await this.#work(strings.readingMouse, async () => {
      const status = await ipc.readMouse();
      this.#take(status, this.changes > 0);
    });
    if (this.status && !this.status.backup && !this.error) {
      await this.#work(strings.backingUp, async () => {
        await ipc.backUpMouse();
        if (this.status) this.status = { ...this.status, backup: true };
      });
    }
  }

  change(part: Partial<MouseSettings>): void {
    if (!this.draft) return;
    this.draft = { ...this.draft, ...part };
    if (part.light || part.stages) this.#preview();
  }
  changeStage(index: number, part: Partial<MouseStage>): void {
    const stages = this.draft?.stages.map((stage, i) => (i === index ? { ...stage, ...part } : stage));
    if (stages) this.change({ stages });
  }

  save(): Promise<void> {
    const [draft, shown] = [this.draft, this.saved];
    if (!draft || !shown || !this.canSave) return Promise.resolve();
    return this.#store(strings.savingMouse, () => ipc.saveMouse(draft, shown));
  }
  undo(): Promise<void> {
    return this.#store(strings.savingMouse, ipc.undoMouse);
  }
  restore(): Promise<void> {
    return this.#store(strings.savingMouse, ipc.restoreMouse);
  }

  discard(): void {
    this.draft = this.saved;
    this.error = null;
    this.#endPreview();
  }

  saveProfile(name: string): Promise<void> {
    const draft = this.draft;
    if (!draft) return Promise.resolve();
    const all = settings.config?.mouse_profiles ?? [];
    const profile = { name, settings: draft };
    return this.#keep(all.some((p) => p.name === name) ? all.map((p) => (p.name === name ? profile : p)) : [...all, profile]);
  }
  removeProfile(name: string): Promise<void> {
    return this.#keep((settings.config?.mouse_profiles ?? []).filter((p) => p.name !== name));
  }
  #keep(profiles: ipc.MouseProfile[]): Promise<void> {
    return settings.write('mouse-profiles', () => ipc.setMouseProfiles(profiles));
  }

  #store(words: string, action: () => Promise<MouseStatus>): Promise<void> {
    clearTimeout(this.#timer);
    const before = this.draft;
    return this.#work(words, async () => {
      const status = await action();
      // What was changed while the mouse was busy still waits to be saved.
      const more = this.draft !== before;
      this.#take(status, more);
      this.#previewing = false;
      const [now, draft] = [status.settings, this.draft];
      if (more && !(same(now.light, draft?.light) && same(now.stages, draft?.stages))) this.#preview();
    });
  }

  #take(status: MouseStatus, keepDraft: boolean): void {
    this.status = status;
    if (!keepDraft) this.draft = status.settings;
  }

  /** One thing at a time. After a failure the mouse is read again, as part of a change may be in it. */
  async #work(words: string, action: () => Promise<void>): Promise<void> {
    if (this.working) return;
    this.working = words;
    this.error = null;
    try {
      await action();
    } catch (error) {
      this.error = String(error);
      if (words === strings.savingMouse) await ipc.readMouse().then((status) => this.#take(status, true), () => undefined);
    } finally {
      this.working = null;
    }
  }

  /** At most a few times a second, as a colour field sends a change for every step. */
  #preview(): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      if (!this.draft || this.working || this.status?.other_program) return;
      this.#previewing = true;
      ipc.previewMouseLight(this.draft.light, this.draft.stages).catch((error) => (this.error = String(error)));
    }, 150);
  }
  #endPreview(): void {
    clearTimeout(this.#timer);
    if (this.#previewing) ipc.previewMouseLight(null, this.draft?.stages ?? []).catch(() => undefined);
    this.#previewing = false;
  }
}

export const mouse = new MouseStore();
