export type Theme = 'dark' | 'light';
export type ThemeChoice = Theme | 'windows';

/** A saved choice wins; without one the app starts dark (docs/design/DESIGN.md). */
export function parseTheme(saved: string | null): ThemeChoice {
  return saved === 'light' || saved === 'windows' ? saved : 'dark';
}

const KEY = 'theme';

class ThemeStore {
  choice = $state<ThemeChoice>('dark');
  #windowsIsLight = $state(false);
  readonly shown: Theme = $derived(this.choice === 'windows' ? (this.#windowsIsLight ? 'light' : 'dark') : this.choice);

  // shortcut: kept in localStorage until config.json exists (phase 2)
  start(): void {
    const windows = matchMedia('(prefers-color-scheme: light)');
    this.#windowsIsLight = windows.matches;
    windows.addEventListener('change', () => {
      this.#windowsIsLight = windows.matches;
      this.#apply();
    });
    this.set(parseTheme(localStorage.getItem(KEY)));
  }

  set(choice: ThemeChoice): void {
    this.choice = choice;
    localStorage.setItem(KEY, choice);
    this.#apply();
  }

  #apply(): void {
    document.documentElement.dataset.theme = this.shown;
  }
}

export const theme = new ThemeStore();
