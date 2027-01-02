<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import Minus from '@lucide/svelte/icons/minus';
  import Moon from '@lucide/svelte/icons/moon';
  import Search from '@lucide/svelte/icons/search';
  import Square from '@lucide/svelte/icons/square';
  import Sun from '@lucide/svelte/icons/sun';
  import X from '@lucide/svelte/icons/x';
  import Logo from '../art/Logo.svelte';
  import { batteryState } from '../format';
  import { live } from '../stores/live.svelte';
  import { settings } from '../stores/settings.svelte';
  import { theme } from '../stores/theme.svelte';
  import { view } from '../stores/view.svelte';
  import { strings } from '../strings';

  let { onfind }: { onfind: () => void } = $props();
  const battery = $derived(live.now?.battery ?? null);
</script>

<header data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region><Logo />{strings.appName}</div>
  <button class="find" onclick={onfind}><Search size={15} strokeWidth={1.75} />{strings.find}<kbd>Ctrl K</kbd></button>
  <div class="right" data-tauri-drag-region>
    {#if settings.newVersion}<button class="tag new" title={strings.openRelease} onclick={() => settings.open('release')}><i></i>{strings.newVersionShort(settings.newVersion)}</button>{/if}
    {#if live.now?.old_app_running}<span class="tag" role="status" title={strings.oldAppWhy}><i></i>{strings.oldApp}</span>{/if}
    {#if live.now?.sample}<span class="tag" title={strings.sampleWhy}><i></i>{strings.sample}</span>{/if}
    {#if battery && view.page !== 'home'}
      <button class="battery" onclick={() => view.open('battery')}>
        <BatteryMedium size={20} strokeWidth={1.75} /><b>{battery.level_pct}%</b><span>{batteryState(battery)}</span>
      </button>
    {/if}
    <button class="icon-btn" aria-label={theme.shown === 'dark' ? strings.toLight : strings.toDark} title={theme.shown === 'dark' ? strings.toLight : strings.toDark}
      onclick={() => theme.set(theme.shown === 'dark' ? 'light' : 'dark')}>
      {#if theme.shown === 'dark'}<Sun size={17} strokeWidth={1.75} />{:else}<Moon size={17} strokeWidth={1.75} />{/if}
    </button>
    <div class="window">
      <button aria-label={strings.minimize} onclick={() => getCurrentWindow().minimize()}><Minus size={16} strokeWidth={1.4} /></button>
      <button aria-label={strings.maximize} onclick={() => getCurrentWindow().toggleMaximize()}><Square size={13} strokeWidth={1.4} /></button>
      <button class="close" aria-label={strings.close} onclick={() => getCurrentWindow().close()}><X size={17} strokeWidth={1.4} /></button>
    </div>
  </div>
</header>

<style>
  header { height: var(--cap); display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; }
  .brand { display: flex; align-items: center; gap: 10px; padding-left: 24px; font: 700 14px var(--font-title); white-space: nowrap; }
  .brand :global(svg) { pointer-events: none; }
  .find { width: clamp(200px, 22vw, 340px); height: 32px; padding: 0 8px 0 12px; justify-content: flex-start; border-radius: var(--radius); background: var(--panel); color: var(--muted); font-size: 13px; }
  .find:hover { color: var(--text); background: var(--raised); }
  .find kbd { margin-left: auto; background: none; box-shadow: none; color: inherit; }
  .right { display: flex; align-items: center; justify-content: flex-end; gap: 12px; height: 100%; font-size: 13px; white-space: nowrap; }
  .tag { display: flex; align-items: center; gap: 6px; font-size: 12px; color: var(--sub); }
  .tag i { width: 6px; height: 6px; border-radius: 50%; background: var(--warn); }
  .new { min-height: 32px; padding: 0 8px; border-radius: var(--small); }
  .new:hover { background: var(--panel); color: var(--text); }
  .new i { background: var(--accent); }
  .battery { padding: 4px 8px; border-radius: var(--small); }
  .battery :global(svg) { color: var(--sub); }
  .battery b { font: 600 16px/1 var(--font-num); }
  .battery span { color: var(--muted); }
  .battery:hover { background: var(--panel); }
  .window { display: flex; height: 100%; }
  .window button { width: 46px; height: 100%; color: var(--sub); }
  .window button:hover { background: var(--raised); color: var(--text); }
  .window .close:hover { background: #c42b1c; color: #fff; }
  @media (max-width: 1160px) { .find { width: 180px; } .battery span { display: none; } }
</style>
