<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  interface Props {
    title: string;
    Icon?: Component<{ size?: number; strokeWidth?: number }>;
    /** A small coloured dot instead of a heading, for cards named after a part. */
    dot?: 'cpu' | 'gpu' | 'none';
    aside?: string | Snippet;
    /** The name is only for screen readers: the card starts with its controls. */
    quiet?: boolean;
    children: Snippet;
  }
  let { title, Icon, dot, aside, quiet = false, children }: Props = $props();
</script>

<article aria-label={quiet ? title : undefined}>
  {#if !quiet}<header>
    {#if dot}<span>{#if dot !== 'none'}<i class={dot}></i>{/if}{title}</span>
    {:else}<h2>{#if Icon}<Icon size={18} strokeWidth={1.75} />{/if}{title}</h2>{/if}
    {#if typeof aside === 'string'}<em>{aside}</em>{:else}{@render aside?.()}{/if}
  </header>{/if}
  {@render children()}
</article>

<style>
  article { display: flex; flex-direction: column; min-width: 0; min-height: 0; padding: var(--pad); border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 24px; }
  h2 { display: flex; align-items: center; gap: 8px; }
  h2 :global(svg) { color: var(--muted); }
  span { display: flex; align-items: center; gap: 8px; color: var(--sub); }
  i { width: 8px; height: 8px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  em { font-style: normal; font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
