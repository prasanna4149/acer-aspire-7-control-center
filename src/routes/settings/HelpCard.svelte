<script lang="ts">
  import FileText from '@lucide/svelte/icons/file-text';
  import Card from '../../lib/components/Card.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const news = $derived(settings.config?.news);
  let open = $state(false);
  let text = $state<string>('');
  let ready = $state(false);
  let copyText = $state<string>(strings.copy);

  async function report() {
    open = true;
    ready = false;
    text = strings.reportLoading;
    copyText = strings.copy;
    try {
      text = await ipc.getReport();
      ready = true;
    } catch {
      text = strings.reportFailed;
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      copyText = strings.copied;
    } catch {
      copyText = strings.copyFailed;
    }
    setTimeout(() => (copyText = strings.copy), 2000);
  }
</script>

<Card title={strings.help}>
  <Toggle label={strings.askVersion} hint={strings.askVersionWhy} on={news?.on} set={(on) => void settings.set('ask_version', on)} />
  {#if settings.newVersion}
    <div class="new" role="status">{strings.newVersion(settings.newVersion)}<button class="btn" onclick={() => settings.open('release')}>{strings.openRelease}</button></div>
  {:else if news?.on && news.asked}
    <p>{strings.askedOn(new Date(news.asked * 1000).toLocaleDateString('en-GB', { day: 'numeric', month: 'long' }))}</p>
  {/if}
  <div class="actions">
    <button class="btn" onclick={report}><FileText size={16} strokeWidth={1.75} />{strings.report}</button>
    <button class="btn" onclick={() => settings.write('backup', () => ipc.openLogs())}>{strings.logsFolder}</button>
  </div>
</Card>

{#snippet extra()}<button class="btn copy" disabled={!ready} onclick={copy}><span role="status">{copyText}</span></button>{/snippet}
<Dialog {open} wide title={strings.report} cancel={strings.close} {extra} yes={strings.openGithub} onyes={() => settings.open('new_problem')} onclose={() => (open = false)}>
  <p>{strings.reportWhy}</p>
  <textarea readonly aria-label={strings.reportText} value={text}></textarea>
</Dialog>

<style>
  p { font-size: 12px; color: var(--muted); }
  .new { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 4px 0; color: var(--text); }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .copy { min-width: 92px; }
  textarea { width: 100%; height: min(52vh, 420px); padding: 12px; border: 0; border-radius: var(--radius); background: var(--well); color: var(--text); font: 12px/1.5 Consolas, monospace; resize: none; white-space: pre-wrap; user-select: text; }
</style>
