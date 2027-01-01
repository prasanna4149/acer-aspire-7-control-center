<script lang="ts">
  import type { Component } from 'svelte';
  import { strings } from '../strings';
  /** A quick on/off switch. `on: null` means there is nothing to switch. */
  interface Props { label: string; short?: string; Icon: Component<{ size?: number; strokeWidth?: number }>; on: boolean | null | undefined; set: (on: boolean) => void }
  let { label, short = label, Icon, on, set }: Props = $props();
</script>

<button role="switch" aria-checked={on === true} aria-label={on == null ? `${label}, ${strings.noData}` : label} title={label} disabled={on == null} onclick={() => set(!on)}>
  <Icon size={18} strokeWidth={1.75} /><b>{short}</b><small>{on == null ? strings.noData : on ? strings.on : strings.off}</small>
</button>

<style>
  button { display: grid; grid-template-columns: auto 1fr; gap: 0 10px; min-width: 0; padding: 8px 12px; border-radius: var(--radius); box-shadow: inset 0 0 0 1px var(--line); color: var(--muted); text-align: left; }
  button > :global(svg) { grid-row: span 2; }
  b { overflow: hidden; font-size: 13px; font-weight: 400; line-height: 1.3; color: var(--sub); text-overflow: ellipsis; white-space: nowrap; }
  small { font-size: 12px; line-height: 1.3; }
  button:hover:not(:disabled) { background: var(--raised); }
  button[aria-checked='true'] { background: var(--raised); box-shadow: none; }
  button[aria-checked='true']:hover { background: var(--elevated); }
  button[aria-checked='true'] > :global(svg), button[aria-checked='true'] b { color: var(--text); }
  button:disabled { opacity: 0.6; }
</style>
