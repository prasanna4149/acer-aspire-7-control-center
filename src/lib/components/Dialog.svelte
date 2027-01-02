<script lang="ts">
  import type { Snippet } from 'svelte';
  import { strings } from '../strings';

  /** A question or message in front of the app. Cancel comes first, so it has the focus and Enter does no harm. */
  interface Props { open: boolean; title: string; yes: string; onyes: () => void; onclose: () => void; cancel?: boolean | string; /** For long text. */ wide?: boolean; /** More buttons, before the main one. */ extra?: Snippet; children?: Snippet }
  let { open, title, yes, onyes, onclose, cancel = true, wide = false, extra, children }: Props = $props();
  let dialog = $state<HTMLDialogElement>();
  const id = $props.id();
  $effect(() => {
    if (open) dialog?.showModal();
    else dialog?.close();
  });
</script>

<dialog class={{ wide }} bind:this={dialog} aria-labelledby="{id}-title" aria-describedby="{id}-text" {onclose}>
  <h2 id="{id}-title">{title}</h2>
  <div class="text" id="{id}-text">{@render children?.()}</div>
  <div class="actions">
    {#if cancel}<button class="btn" onclick={onclose}>{cancel === true ? strings.cancel : cancel}</button>{/if}
    {@render extra?.()}
    <!-- svelte-ignore a11y_autofocus -->
    <button class="btn primary" autofocus={!cancel} onclick={onyes}>{yes}</button>
  </div>
</dialog>

<style>
  dialog { width: min(92vw, 440px); margin: auto; padding: 24px; border: 0; border-radius: var(--round); background: var(--panel); color: var(--text); box-shadow: inset 0 0 0 1px var(--line), var(--float); }
  .wide { width: min(92vw, 760px); }
  dialog[open] { animation: enter var(--t-entry) var(--ease); }
  dialog::backdrop { background: #05081199; }
  h2 { font-size: 20px; }
  .text { display: grid; gap: 8px; margin: 12px 0 24px; color: var(--sub); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; }
  @keyframes enter { from { opacity: 0; transform: translateY(8px) scale(0.98); } }
</style>
