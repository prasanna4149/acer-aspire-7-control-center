<script lang="ts">
  import type { Snippet } from 'svelte';
  /** The top of a page: its name, what is going on in one line, and its main control on the right. */
  let { title, state, children }: { title: string; state?: string; children?: Snippet } = $props();
</script>

<header>
  <div><h1>{title}</h1>{#if state}<p>{state}</p>{/if}</div>
  {@render children?.()}
</header>

<style>
  header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 24px; min-height: 52px; }
  p { margin-top: 2px; color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
