<script lang="ts">
  import { view } from '../stores/view.svelte';
  import { strings } from '../strings';
  import { PAGES } from './pages';
</script>

<nav aria-label={strings.sections}>
  {#each PAGES as { id, Icon } (id)}
    <button class={{ last: id === 'settings' }} aria-current={view.page === id ? 'page' : undefined} onclick={() => view.open(id)}>
      <Icon size={21} strokeWidth={1.7} />{strings.nav[id]}
    </button>
  {/each}
</nav>

<style>
  nav { width: var(--sidebar); display: flex; flex-direction: column; gap: clamp(3px, 0.7vh, 10px); padding: 15px 9px 12px; background: var(--side); border-right: 1px solid var(--line); overflow-y: auto; scrollbar-width: none; }
  button { position: relative; flex: none; flex-direction: column; gap: 6px; height: clamp(51px, 7.8vh, 75px); border-radius: 10px; color: var(--muted); font-size: 11px; line-height: 1.2; }
  .last { margin-top: auto; }
  button:hover { color: var(--text); background: var(--raised); }
  button[aria-current] { color: var(--accent); font-weight: 700; background: linear-gradient(135deg, color-mix(in srgb, var(--accent) 15%, transparent), color-mix(in srgb, var(--accent) 6%, transparent)); box-shadow: inset 0 1px color-mix(in srgb, var(--accent) 15%, transparent); }
  button[aria-current]::before { content: ''; position: absolute; left: -9px; top: calc(50% - 13px); width: 3px; height: 26px; border-radius: 0 6px 6px 0; background: var(--accent); box-shadow: 1px 0 12px var(--accent); }
  button[aria-current] :global(svg) { filter: drop-shadow(0 0 8px color-mix(in srgb, var(--accent) 35%, transparent)); }
</style>
