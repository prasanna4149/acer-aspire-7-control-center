<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import Download from '@lucide/svelte/icons/download';
  import Upload from '@lucide/svelte/icons/upload';
  import Card from '../../lib/components/Card.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import OverlayCard from './OverlayCard.svelte';
  import * as ipc from '../../lib/ipc';
  import { MODES } from '../../lib/modes';
  import { BACKUP, type Group } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';
  import Shortcuts from './Shortcuts.svelte';
  import HelpCard from './HelpCard.svelte';

  const THEMES = (['dark', 'light', 'windows'] as const).map((id) => ({ id, name: strings.themes[id] }));
  const config = $derived(settings.config);
  const now = $derived(live.now);
  const keys = $derived(now?.key_locks);
  let picker = $state<HTMLInputElement>();
  let message = $state('');
  /** A chosen settings file, until replacing is confirmed. */
  let file = $state<string | null>(null);

  const write = (groups: Group | Group[], action: () => Promise<unknown>) => void settings.write(groups, action);

  function exported() {
    message = '';
    write('backup', async () => (message = strings.exported(await ipc.exportSettings())));
  }

  async function picked() {
    const chosen = picker?.files?.[0];
    if (!chosen) return;
    message = '';
    // The backend refuses big files too; this avoids reading one. An empty text is refused without a question.
    const text = chosen.size > 1_000_000 ? '' : await chosen.text();
    picker!.value = '';
    if (text) file = text;
    else load('');
  }

  function load(text: string) {
    file = null;
    write(BACKUP, async () => {
      await ipc.importSettings(text);
      message = strings.importedDone;
      theme.load();
    });
  }
</script>

<PageHead title={strings.titles.settings} />
<Notice />
<Card title={strings.appearance}>
  <div class="looks">
  <div class="row">{strings.theme}<Segment label={strings.theme} options={THEMES} value={theme.choice} choose={(id) => theme.set(id)} /></div>
  <div class="row"><span>{strings.modeColours}<small>{strings.modeColoursWhy}</small></span>
    <ul>{#each MODES as mode (mode.id)}<li title={mode.name} style:background={mode.colour}><span class="sr">{mode.name}</span></li>{/each}</ul></div>
  </div>
</Card>
<div class="columns">
  <div>
    <Card title={strings.startup}>
      <Toggle label={strings.startWithWindows} on={now?.autostart} set={(on) => write('autostart', () => ipc.setAutostart(on))} />
      <Toggle label={strings.keepInTray} hint={strings.keepInTrayWhy} on={config?.keep_in_tray} set={(on) => void settings.set('keep_in_tray', on)} />
      <Toggle label={strings.trayTemp} hint={strings.trayTempWhy} on={config?.tray_temp} set={(on) => void settings.set('tray_temp', on)} />
      <Toggle label={strings.restoreAfterSleep} hint={strings.restoreAfterSleepWhy} on={config?.restore_after_sleep} set={(on) => void settings.set('restore_after_sleep', on)} />
      <Toggle label={strings.oldAppOff} hint={strings.oldAppOffWhy} on={live.watchOnly && !now?.old_app_blocked ? null : now?.old_app_blocked} set={(off) => write('old-app', () => ipc.setOldApp(off))} />
    </Card>
    <Card title={strings.backup}>
      <p>{strings.backupWhy}</p>
      <div class="actions">
        <input bind:this={picker} type="file" accept=".json,application/json" hidden onchange={picked} />
        <button class="btn" onclick={exported}><Download size={16} />{strings.exportButton}</button>
        <button class="btn" onclick={() => picker?.click()}><Upload size={16} />{strings.importButton}</button>
      </div>
      <p role="status">{message}</p>
    </Card>
    <HelpCard />
  </div>
  <div>
    <Card title={strings.keys}>
      <Toggle label={strings.fnLock} on={keys?.fn_lock} set={(on) => write('keys', () => ipc.setKeyLock('fn_lock', on))} />
      <Toggle label={strings.winLock} on={keys?.win_lock} set={(on) => write('keys', () => ipc.setKeyLock('win_lock', on))} />
      <Toggle label={strings.swapKeys} on={keys?.swap} set={(on) => write('keys', () => ipc.setKeyLock('swap', on))} />
      {#if now && !now.keys_ok}<p class="warn">{strings.keysNotWorking}</p>{/if}
    </Card>
    <Card title={strings.notifications}>
      <Toggle label={strings.notifyMode} on={config?.notify_mode} set={(on) => void settings.set('notify_mode', on)} />
      <Toggle label={strings.notifyLocks} on={config?.notify_locks} set={(on) => void settings.set('notify_locks', on)} />
      <Toggle label={strings.warnHeat} on={config?.warn_heat} set={(on) => void settings.set('warn_heat', on)} />
      <Toggle label={strings.fullWhenHot} hint={strings.fullWhenHotWhy} on={live.watchOnly ? null : config?.full_when_hot} set={(on) => void settings.set('full_when_hot', on)} />
    </Card>
  </div>
</div>
<OverlayCard />
<Shortcuts />
{#await getVersion() then version}<p class="version">{strings.version(version)}</p>{/await}
<Dialog open={file !== null} title={strings.importTitle} yes={strings.importButton} onyes={() => load(file ?? '')} onclose={() => (file = null)}><p>{strings.importConfirm}</p></Dialog>

<style>
  .columns { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gap); align-items: start; }
  .columns > div { display: grid; gap: var(--gap); min-width: 0; }
  .columns :global(header) { margin-bottom: 4px; }
  .columns :global(button.switch + button.switch) { border-top: 1px solid var(--line); }
  p { margin-top: 8px; font-size: 12px; color: var(--muted); }
  p:empty { display: none; }
  .warn { color: var(--warn); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 56px; }
  .looks { display: grid; grid-template-columns: 1fr 1fr; gap: calc(var(--gap) + 2 * var(--pad)); }
  .row small { display: block; font-size: 12px; line-height: 1.4; color: var(--muted); }
  ul { display: flex; gap: 6px; list-style: none; }
  li { width: 26px; height: 20px; border-radius: 2px; transform: skewX(-18deg); }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .version { margin-top: auto; }
</style>
