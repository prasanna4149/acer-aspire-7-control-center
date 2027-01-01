import type { Page } from '../strings';

export const PARTS = ['cpu', 'gpu', 'cooling', 'memory', 'battery', 'lighting'] as const;
export type Part = (typeof PARTS)[number];

/** What the window shows: the page, and on Home the part of the laptop being looked at. */
class ViewStore {
  page = $state<Page>('home');
  part = $state<Part | null>(null);
  /** True while the window is in front. Pictures only move then. */
  focused = $state(true);

  open(page: Page): void {
    this.page = page;
    this.part = null;
  }
  inspect(part: Part): void {
    this.page = 'home';
    this.part = part;
  }
}

export const view = new ViewStore();
