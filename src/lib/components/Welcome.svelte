<script lang="ts">
  import * as ipc from '../ipc';
  import { live } from '../stores/live.svelte';
  import { settings } from '../stores/settings.svelte';
  import { system } from '../stores/system';
  import { strings } from '../strings';

  let dialog = $state<HTMLDialogElement>();
  $effect(() => {
    if (settings.config && !settings.config.welcome_seen) dialog?.showModal();
    else dialog?.close();
  });
  const done = () => settings.write(() => ipc.setOption('welcome_seen', true));
</script>

<dialog bind:this={dialog} aria-labelledby="welcome" onclose={done}>
  <h2 id="welcome">{strings.welcomeTitle}</h2>
  {#await system() then found}
    <p>{strings.welcomeFound(found.model, found.cpu.name)}</p>
  {/await}
  <p>{live.now?.old_app_running ? strings.welcomeOldRuns : strings.welcomeOldClosed}</p>
  <p>{strings.welcomeSafe}</p>
  <div><button class="btn primary" onclick={done}>{strings.welcomeStart}</button></div>
</dialog>

<style>
  dialog { width: min(92vw, 460px); margin: auto; padding: var(--pad); border: 1px solid var(--line); border-radius: var(--round); background: var(--panel); color: var(--text); }
  dialog::backdrop { background: #05081185; }
  p { margin-top: 10px; color: var(--sub); }
  div { display: flex; justify-content: flex-end; margin-top: 20px; }
</style>
