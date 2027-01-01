<script lang="ts">
  import type { Component, Snippet } from 'svelte';
  interface Props {
    title: string;
    Icon?: Component<{ size?: number; strokeWidth?: number }>;
    /** A small coloured dot instead of a heading, for cards named after a part. */
    dot?: 'cpu' | 'gpu' | 'none';
    aside?: string | Snippet;
    children: Snippet;
  }
  let { title, Icon, dot, aside, children }: Props = $props();
</script>

<article>
  <header>
    {#if dot}<span>{#if dot !== 'none'}<i class={dot}></i>{/if}{title}</span>
    {:else}<h2>{#if Icon}<Icon size={17} strokeWidth={1.8} />{/if}{title}</h2>{/if}
    {#if typeof aside === 'string'}<em>{aside}</em>{:else}{@render aside?.()}{/if}
  </header>
  {@render children()}
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    padding: var(--card-pad, var(--pad));
    border: 1px solid var(--line);
    border-radius: var(--round);
    background: linear-gradient(155deg, color-mix(in srgb, var(--text) 2%, transparent), transparent 50%), var(--panel);
    box-shadow: 0 3px 12px #00000008, inset 0 1px var(--shine);
  }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 23px; }
  h2 { display: flex; align-items: center; gap: 9px; font-size: 16px; }
  h2 :global(svg) { color: var(--muted); }
  span { display: flex; align-items: center; gap: 7px; color: var(--sub); }
  i { width: 7px; height: 7px; border-radius: 50%; }
  .cpu { background: var(--cpu); }
  .gpu { background: var(--gpu); }
  em { font-style: normal; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
