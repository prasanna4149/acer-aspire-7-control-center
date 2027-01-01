<script lang="ts">
  import { controls } from '../stores/controls.svelte';
  import { strings } from '../strings';

  let dialog = $state<HTMLDialogElement>();
  $effect(() => {
    if (controls.asking) dialog?.showModal();
    else dialog?.close();
  });
</script>

<!-- Cancel comes first, so it has the focus and Enter does no harm. -->
<dialog bind:this={dialog} aria-labelledby="confirm-gpu" aria-describedby="confirm-gpu-text" onclose={() => (controls.asking = null)}>
  <h2 id="confirm-gpu">{strings.confirmTitle}</h2>
  <p id="confirm-gpu-text">{strings.confirmText}</p>
  <div>
    <button class="btn" onclick={() => (controls.asking = null)}>{strings.cancel}</button>
    <button class="btn primary" onclick={() => controls.agree()}>{strings.confirmYes}</button>
  </div>
</dialog>

<style>
  dialog { width: min(92vw, 420px); margin: auto; padding: var(--pad); border: 1px solid var(--line); border-radius: var(--round); background: var(--panel); color: var(--text); }
  dialog::backdrop { background: #05081185; }
  p { margin: 10px 0 20px; color: var(--sub); }
  div { display: flex; justify-content: flex-end; gap: 10px; }
</style>
