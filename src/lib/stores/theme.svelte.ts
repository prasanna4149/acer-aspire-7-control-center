import { getConfig, setTheme } from '../ipc';

export type Theme = 'dark' | 'light';
export type ThemeChoice = Theme | 'windows';

/** A saved choice wins; without one the app follows Windows (docs/design/DESIGN.md). */
export function parseTheme(saved: string | null): ThemeChoice {
  return saved === 'light' || saved === 'dark' ? saved : 'windows';
}

const KEY = 'theme';

class ThemeStore {
  choice = $state<ThemeChoice>('windows');
  #windowsIsLight = $state(false);
  readonly shown: Theme = $derived(this.choice === 'windows' ? (this.#windowsIsLight ? 'light' : 'dark') : this.choice);

  /** The copy in localStorage shows at once; the saved settings then decide. */
  start(): void {
    const windows = matchMedia('(prefers-color-scheme: light)');
    this.#windowsIsLight = windows.matches;
    windows.addEventListener('change', () => {
      this.#windowsIsLight = windows.matches;
      this.#apply();
    });
    // Another window changed it. The popup stays loaded for a minute, so it has to follow.
    addEventListener('storage', ({ key, newValue }) => {
      if (key === KEY) this.#show(parseTheme(newValue));
    });
    this.#show(parseTheme(localStorage.getItem(KEY)));
    this.load();
  }

  /** Takes over the saved choice, unless another was made meanwhile. */
  load(): void {
    const before = this.choice;
    getConfig().then(
      ({ theme }) => {
        if (this.choice !== before) return;
        if (theme) this.#show(theme);
        else this.set(this.choice);
      },
      () => undefined,
    );
  }

  set(choice: ThemeChoice): void {
    this.#show(choice);
    // If it cannot be saved, the local copy still holds it.
    void setTheme(choice).catch(() => undefined);
  }

  #show(choice: ThemeChoice): void {
    this.choice = choice;
    localStorage.setItem(KEY, choice);
    this.#apply();
  }

  #apply(): void {
    document.documentElement.dataset.theme = this.shown;
  }
}

export const theme = new ThemeStore();
