<script lang="ts">
  import { strings } from '../strings';

  /** An on/off row. `on: null` means there is nothing to switch. */
  let { label, on, set }: { label: string; on: boolean | null | undefined; set: (on: boolean) => void } = $props();
</script>

<button class="switch" role="switch" aria-checked={on === true} aria-label={on == null ? `${label}, ${strings.noData}` : undefined} disabled={on == null} onclick={() => set(!on)}>{label}<i></i></button>

<style>
  button { width: 100%; min-height: var(--row, 48px); }
  button:disabled { color: var(--muted); }
</style>
