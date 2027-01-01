<script lang="ts">
  import { view } from '../stores/view.svelte';
  import { strings } from '../strings';
  import { PAGES } from './pages';
</script>

<nav aria-label={strings.sections}>
  {#each PAGES as { id, Icon } (id)}
    <button class={{ last: id === 'settings' }} aria-current={view.page === id ? 'page' : undefined} onclick={() => view.open(id)}>
      <Icon size={20} strokeWidth={1.75} />{strings.nav[id]}
    </button>
  {/each}
  <span class="cut"></span>
</nav>

<style>
  nav { position: relative; width: var(--sidebar); display: flex; flex-direction: column; gap: 4px; padding: 8px 8px 12px; overflow-y: auto; scrollbar-width: none; }
  button { position: relative; flex: none; flex-direction: column; gap: 4px; height: clamp(52px, 7.6vh, 66px); border-radius: 12px; color: var(--muted); font-size: 12px; line-height: 1.3; }
  .last { margin-top: auto; }
  button:hover { color: var(--text); }
  button[aria-current] { color: var(--text); background: var(--raised); }
  :global(:root[data-theme='light']) button[aria-current] { background: var(--panel); box-shadow: var(--lift); }
  button[aria-current] > :global(svg) { color: var(--accent); }
  /* The slanted mark glides to the page that is open. */
  button[aria-current] { anchor-name: --open-page; }
  .cut { position: absolute; position-anchor: --open-page; left: 14px; top: calc(anchor(center) - 10px); transition: top var(--t-entry) var(--ease); }
</style>
