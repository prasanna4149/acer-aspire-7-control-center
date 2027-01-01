<script lang="ts" generics="T extends string | number | boolean">
  import type { Component } from 'svelte';

  interface Option { id: T; name: string; Icon?: Component<{ size?: number; strokeWidth?: number }>; dot?: 'cpu' | 'gpu'; disabled?: boolean }
  /** One choice out of a few. `value: null` marks nothing. The arrow keys only move the focus, as a choice may write to the laptop. */
  let { label, options, value, choose, wide = false }: { label: string; options: readonly Option[]; value: T | null | undefined; choose: (id: T) => void; wide?: boolean } = $props();

  const at = $derived(options.findIndex((o) => o.id === value));
  function key(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const buttons = [...e.currentTarget.querySelectorAll<HTMLElement>('button:not(:disabled)')];
    buttons[(buttons.indexOf(document.activeElement as HTMLElement) + step + buttons.length) % buttons.length]?.focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class={{ wide }} role="group" aria-label={label} style:--n={options.length} style:--at={at} onkeydown={key}>
  {#if at >= 0}<span></span>{/if}
  {#each options as { id, name, Icon, dot, disabled } (id)}
    <button aria-pressed={id === value} {disabled} onclick={() => choose(id)}>{#if Icon}<Icon size={16} strokeWidth={1.75} />{/if}{#if dot}<i class={dot}></i>{/if}{name}</button>
  {/each}
</div>

<style>
  div { position: relative; display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; width: max-content; max-width: 100%; padding: 4px; border-radius: 12px; background: var(--well); }
  .wide { width: 100%; }
  /* The mark slides to the choice. */
  span { position: absolute; top: 4px; bottom: 4px; left: 4px; width: calc((100% - 8px) / var(--n)); border-radius: 8px; background: var(--elevated); transform: translateX(calc(var(--at) * 100%)); transition: transform var(--t-entry) var(--ease); }
  :global(:root[data-theme='light']) span { background: var(--panel); box-shadow: 0 1px 3px #1a203030; }
  span::after { content: ''; position: absolute; left: calc(50% - 9px); bottom: 2px; width: 18px; height: 3px; background: var(--accent); transform: skewX(-36deg); }
  button { position: relative; min-width: 0; height: 32px; padding: 0 14px; border-radius: 8px; color: var(--sub); font-size: 13px; white-space: nowrap; }
  button:hover:not(:disabled), button[aria-pressed='true'] { color: var(--text); }
  button:disabled { opacity: 0.35; }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
</style>
