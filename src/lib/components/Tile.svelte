<script lang="ts">
  import type { Component } from 'svelte';
  import { strings } from '../strings';
  /** A quick on/off switch: a big icon that is lit while on. `on: null` means there is nothing to switch. */
  interface Props { label: string; short?: string; Icon: Component<{ size?: number; strokeWidth?: number }>; on: boolean | null | undefined; set: (on: boolean) => void }
  let { label, short = label, Icon, on, set }: Props = $props();
  const state = $derived(on == null ? strings.noData : on ? strings.on : strings.off);
</script>

<button role="switch" aria-checked={on === true} aria-label={on == null ? `${label}, ${strings.noData}` : label} title="{label}: {state}" disabled={on == null} onclick={() => set(!on)}>
  <span><Icon size={20} strokeWidth={1.75} /><i></i></span>{short}
</button>

<style>
  button { flex-direction: column; gap: 6px; min-width: 0; color: var(--muted); font-size: 12px; line-height: 1.2; white-space: nowrap; }
  span { position: relative; display: grid; place-items: center; width: 100%; height: clamp(44px, 6vh, 54px); border-radius: 14px; box-shadow: inset 0 0 0 1px var(--line); transition: background var(--t-fast); }
  i { position: absolute; bottom: 6px; width: 14px; height: 3px; background: var(--rail); transform: skewX(-36deg); transition: background var(--t-fast); }
  button:hover:not(:disabled) { color: var(--text); }
  button:hover:not(:disabled) span { background: var(--elevated); }
  button[aria-checked='true'] { color: var(--text); }
  button[aria-checked='true'] span { background: color-mix(in srgb, var(--accent) 17%, var(--raised)); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 38%, transparent); color: color-mix(in srgb, var(--accent) 78%, var(--text)); }
  button[aria-checked='true']:hover span { background: color-mix(in srgb, var(--accent) 24%, var(--raised)); }
  button[aria-checked='true'] i { background: var(--accent); }
  button:disabled { opacity: 0.5; }
</style>
