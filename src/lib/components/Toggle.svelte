<script lang="ts">
  /** An on/off row. `on: null` means there is nothing to switch. */
  let { label, on, set }: { label: string; on: boolean | null | undefined; set: (on: boolean) => void } = $props();
</script>

<button class="switch" role="switch" aria-checked={on === true} disabled={on === null || on === undefined} onclick={() => set(!on)}>{label}<i></i></button>

<style>
  button { width: 100%; min-height: var(--row, 44px); }
  button:disabled { color: var(--muted); }
</style>
