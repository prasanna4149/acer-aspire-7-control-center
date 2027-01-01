<script lang="ts">
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Search from '@lucide/svelte/icons/search';
  import { PARTS, view } from '../stores/view.svelte';
  import { strings } from '../strings';
  import { PAGES, PART_INFO } from './pages';

  let dialog = $state<HTMLDialogElement>();
  let list = $state<HTMLElement>();
  let query = $state('');
  let picked = $state(0);

  const all = [
    ...PAGES.map(({ id, Icon, words }) => ({ group: strings.pages, key: `page-${id}`, name: strings.titles[id], Icon, words, go: () => view.open(id) })),
    ...PARTS.map((id) => ({ group: strings.laptopParts, key: `part-${id}`, name: strings.parts[id], Icon: PART_INFO[id].Icon, words: PART_INFO[id].words, go: () => view.inspect(id) })),
  ];
  const found = $derived(all.filter((item) => `${item.name} ${item.words}`.toLowerCase().includes(query.trim().toLowerCase())));

  export function open() {
    if (dialog?.open) return;
    query = '';
    picked = 0;
    dialog?.showModal();
  }
  function choose(item: (typeof all)[number] | undefined) {
    if (!item) return;
    item.go();
    dialog?.close();
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Enter') choose(found[picked]);
    else if (e.key === 'ArrowDown') picked = (picked + 1) % Math.max(1, found.length);
    else if (e.key === 'ArrowUp') picked = (picked + found.length - 1) % Math.max(1, found.length);
    else return;
    e.preventDefault();
  }
  // Keeps the marked line in sight while the arrow keys move it.
  $effect(() => list?.querySelector(`#find-${picked}`)?.scrollIntoView({ block: 'nearest' }));
</script>

<svelte:window onkeydown={(e) => { if (e.ctrlKey && e.key.toLowerCase() === 'k') { e.preventDefault(); open(); } }} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} aria-label={strings.find} onclick={(e) => e.target === dialog && dialog?.close()}>
  <label>
    <Search size={18} strokeWidth={1.75} />
    <input bind:value={query} oninput={() => (picked = 0)} onkeydown={key} placeholder={strings.findHint} aria-label={strings.findHint} autocomplete="off"
      role="combobox" aria-expanded="true" aria-controls="find-list" aria-activedescendant={found.length ? `find-${picked}` : undefined} />
    <kbd>Esc</kbd>
  </label>
  <div class="list" bind:this={list} id="find-list" role="listbox" aria-label={strings.find}>
    {#each found as item, i (item.key)}
      {#if item.group !== found[i - 1]?.group}<small role="presentation">{item.group}</small>{/if}
      <button id="find-{i}" role="option" aria-selected={i === picked} class={{ picked: i === picked }} onclick={() => choose(item)}><item.Icon size={18} strokeWidth={1.75} />{item.name}<ChevronRight size={15} strokeWidth={1.75} /></button>
    {:else}<p>{strings.noMatch}</p>{/each}
  </div>
</dialog>

<style>
  dialog { width: min(93vw, 560px); margin: 12vh auto 0; border: 0; border-radius: var(--round); background: radial-gradient(ellipse 90% 180px at 50% 0, color-mix(in srgb, var(--accent) 14%, transparent), transparent), var(--panel); color: var(--text); box-shadow: inset 0 0 0 1px var(--line), var(--float); overflow: hidden; }
  dialog[open] { animation: enter var(--t-entry) var(--ease); }
  dialog::backdrop { background: #05081199; }
  label { display: flex; align-items: center; gap: 14px; padding: 18px 20px; border-bottom: 1px solid var(--line); }
  label :global(svg) { color: var(--accent); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font-size: 16px; }
  input::placeholder { color: var(--muted); }
  .list { max-height: 62vh; padding: 8px; overflow: auto; }
  small { display: block; margin: 12px 12px 6px; font-size: 12px; color: var(--muted); }
  button { position: relative; width: 100%; height: 42px; justify-content: flex-start; gap: 14px; padding: 0 12px 0 24px; border-radius: 10px; color: var(--sub); }
  button :global(svg:last-child) { margin-left: auto; color: var(--muted); }
  button:hover { background: color-mix(in srgb, var(--text) 4%, transparent); color: var(--text); }
  .picked { background: var(--raised); color: var(--text); }
  .picked::before { content: ''; position: absolute; left: 10px; top: 11px; width: 4px; height: 20px; border-radius: 1px; background: var(--accent); transform: skewX(-18deg); }
  .picked > :global(svg:first-of-type) { color: var(--accent); }
  p { padding: 14px; color: var(--muted); }
  @keyframes enter { from { opacity: 0; transform: translateY(-8px) scale(0.98); } }
</style>
