<script lang="ts">
  import { strings } from '../strings';

  /** An on/off row. `on: null` means there is nothing to switch. */
  let { label, hint, on, set }: { label: string; /** One short line under the name. */ hint?: string; on: boolean | null | undefined; set: (on: boolean) => void } = $props();
</script>

<button class="switch" role="switch" aria-checked={on === true} aria-label={on == null ? `${label}, ${strings.noData}` : undefined} disabled={on == null} onclick={() => set(!on)}><span>{label}{#if hint}<small>{hint}</small>{/if}</span><i></i></button>

<style>
  button { width: 100%; min-height: var(--row, 48px); }
  span { flex: 1; min-width: 0; }
  small { display: block; padding-bottom: 6px; font-size: 12px; line-height: 1.4; color: var(--muted); }
  span:has(small) { padding-top: 8px; }
  button:disabled { color: var(--muted); }
</style>
