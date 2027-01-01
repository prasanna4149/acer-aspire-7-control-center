<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import Bell from '@lucide/svelte/icons/bell';
  import Download from '@lucide/svelte/icons/download';
  import KeyboardIcon from '@lucide/svelte/icons/keyboard';
  import Palette from '@lucide/svelte/icons/palette';
  import Power from '@lucide/svelte/icons/power';
  import Upload from '@lucide/svelte/icons/upload';
  import Card from '../../lib/components/Card.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import { MODES } from '../../lib/modes';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';

  const follows = $derived(theme.choice === 'windows');
  const config = $derived(settings.config);
  const now = $derived(live.now);
  const keys = $derived(now?.key_locks);
  let picker = $state<HTMLInputElement>();
  let message = $state('');

  const write = (action: () => Promise<unknown>) => void settings.write(action);

  function exported() {
    message = '';
    write(async () => (message = strings.exported(await ipc.exportSettings())));
  }

  async function imported() {
    const file = picker?.files?.[0];
    if (!file) return;
    message = '';
    // The backend refuses big files too; this avoids reading one. An empty text is refused without a question.
    const text = file.size > 100_000 ? '' : await file.text();
    picker!.value = '';
    if (text && !confirm(strings.importConfirm)) return;
    write(async () => {
      await ipc.importSettings(text);
      message = strings.importedDone;
      theme.load();
    });
  }
</script>

<PageHead title={strings.titles.settings} />
<Notice />
<div class="grid">
  <Card title={strings.startup} Icon={Power}>
    <Toggle label={strings.startWithWindows} on={now?.autostart} set={(on) => write(() => ipc.setAutostart(on))} />
    <Toggle label={strings.keepInTray} on={config?.keep_in_tray} set={(on) => write(() => ipc.setOption('keep_in_tray', on))} />
    <Toggle label={strings.restoreAfterSleep} on={config?.restore_after_sleep} set={(on) => write(() => ipc.setOption('restore_after_sleep', on))} />
    <Toggle label={strings.oldAppOff} on={now?.old_app_blocked} set={(off) => write(() => ipc.setOldApp(off))} />
    <p>{strings.oldAppOffWhy}</p>
  </Card>
  <Card title={strings.keys} Icon={KeyboardIcon}>
    <Toggle label={strings.fnLock} on={keys?.fn_lock} set={(on) => write(() => ipc.setKeyLock('fn_lock', on))} />
    <Toggle label={strings.winLock} on={keys?.win_lock} set={(on) => write(() => ipc.setKeyLock('win_lock', on))} />
    <Toggle label={strings.swapKeys} on={keys?.swap} set={(on) => write(() => ipc.setKeyLock('swap', on))} />
    {#if now && !now.keys_ok}<p class="warn">{strings.keysNotWorking}</p>{/if}
  </Card>
  <Card title={strings.notifications} Icon={Bell}>
    <Toggle label={strings.notifyMode} on={config?.notify_mode} set={(on) => write(() => ipc.setOption('notify_mode', on))} />
    <Toggle label={strings.notifyLocks} on={config?.notify_locks} set={(on) => write(() => ipc.setOption('notify_locks', on))} />
    <Toggle label={strings.warnHeat} on={config?.warn_heat} set={(on) => write(() => ipc.setOption('warn_heat', on))} />
  </Card>
  <Card title={strings.backup} Icon={Download}>
    <p>{strings.backupWhy}</p>
    <div class="actions">
      <input bind:this={picker} type="file" accept=".json,application/json" hidden onchange={imported} />
      <button class="btn" onclick={() => picker?.click()}><Upload size={16} />{strings.importButton}</button>
      <button class="btn primary" onclick={exported}><Download size={16} />{strings.exportButton}</button>
      <button class="btn" onclick={() => write(() => ipc.openLogs())}>{strings.logsFolder}</button>
    </div>
    <p role="status">{message}</p>
    {#await getVersion() then version}<p>{strings.version(version)}</p>{/await}
  </Card>
</div>
<Card title={strings.appearance} Icon={Palette}>
  <div class="themes">
    {#each ['dark', 'light'] as const as id (id)}
      <button aria-pressed={theme.shown === id} onclick={() => theme.set(id)}><span class={['swatch', id]}><i></i><i></i><i></i><i></i></span>{strings[id]}</button>
    {/each}
  </div>
  <button class="switch" role="switch" aria-checked={follows} onclick={() => theme.set(follows ? theme.shown : 'windows')}>{strings.followWindows}<i></i></button>
  <div class="modes">
    <h3>{strings.modeColours}</h3>
    <p>{strings.modeColoursWhy}</p>
    <ul>{#each MODES as mode (mode.id)}<li><i style:background={mode.colour}></i>{mode.name}</li>{/each}</ul>
  </div>
</Card>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: var(--gap); }
  .grid p { margin-top: 8px; font-size: 12px; color: var(--muted); }
  .grid p:empty { display: none; }
  .grid .warn { color: var(--warn); }
  .actions { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 12px; }
  .themes { display: grid; grid-template-columns: 1fr 1fr; gap: 15px; max-width: 760px; margin: 22px 0 14px; }
  .themes button { flex-direction: column; padding: 7px 7px 11px; border: 1px solid var(--line); border-radius: 10px; color: var(--sub); font-size: 12px; }
  .themes button[aria-pressed='true'] { border-color: var(--accent); color: var(--accent); }
  .swatch { --fill: #24262d; width: 100%; height: clamp(110px, 20vh, 220px); display: grid; grid-template: 1fr 1fr / 0.6fr 1.25fr 0.8fr; gap: 6px; padding: 9px; border-radius: 7px; background: #0c0d10; }
  .swatch.light { --fill: #fff; background: #e9eaec; }
  .swatch i { border-radius: 4px; background: var(--fill); }
  .swatch i:first-child { grid-row: span 2; }
  .swatch i:nth-child(2) { grid-column: span 2; background: linear-gradient(135deg, #1c1c20 25%, var(--accent) 170%); }
  .modes { padding-top: 18px; border-top: 1px solid var(--line); }
  h3 { font-size: 15px; }
  .modes p { margin: 4px 0 16px; color: var(--muted); }
  ul { display: flex; flex-wrap: wrap; gap: 12px 32px; list-style: none; color: var(--sub); }
  li { display: flex; align-items: center; gap: 9px; }
  li i { width: 18px; height: 18px; border-radius: 50%; }
</style>
