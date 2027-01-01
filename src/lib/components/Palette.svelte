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
  dialog { width: min(93vw, 530px); margin: 12vh auto 0; border: 1px solid var(--line); border-radius: var(--round); background: var(--panel); color: var(--text); box-shadow: 0 25px 110px #0005, inset 0 1px var(--shine); overflow: hidden; }
  dialog::backdrop { background: #05081185; backdrop-filter: blur(7px); }
  label { display: flex; align-items: center; gap: 13px; padding: 18px; border-bottom: 1px solid var(--line); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font-size: 16px; }
  .list { max-height: 62vh; padding: 8px; overflow: auto; scrollbar-width: thin; }
  small { display: block; margin: 11px 11px 5px; font-size: 11.5px; color: var(--muted); }
  button { width: 100%; justify-content: flex-start; gap: 13px; padding: 9px 11px; border-radius: 7px; font-size: 14px; }
  button :global(svg:last-child) { margin-left: auto; color: var(--muted); }
  button:hover { background: var(--raised); }
  .picked { background: color-mix(in srgb, var(--accent) 11%, var(--panel)); color: var(--accent); }
  p { padding: 14px; color: var(--muted); }
</style>
