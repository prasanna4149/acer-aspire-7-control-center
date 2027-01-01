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
    {#if live.now?.old_app_running}<span class="tag" role="status" title={strings.oldAppWhy}><i></i>{strings.oldApp}</span>{/if}
    {#if live.now?.sample}<span class="tag" title={strings.sampleWhy}><i></i>{strings.sample}</span>{/if}
    {#if battery}
      <button class="battery" onclick={() => view.open('battery')}>
        <BatteryMedium size={20} strokeWidth={1.75} /><b>{battery.level_pct}%</b><span>{batteryState(battery)}</span>
      </button>
    {/if}
    <hr />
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
  header { height: var(--cap); display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; background: var(--side); border-bottom: 1px solid var(--line); }
  .brand { display: flex; align-items: center; gap: 10px; padding-left: 23px; font: 700 14px var(--font-title); letter-spacing: -0.02em; white-space: nowrap; }
  .brand :global(svg) { pointer-events: none; }
  .find { width: clamp(186px, 20vw, 340px); height: 29px; padding: 0 8px 0 11px; justify-content: flex-start; border-radius: 7px; background: var(--bg); box-shadow: inset 0 0 0 1px var(--line), 0 1px var(--shine); color: var(--muted); font-size: 12px; }
  .find:hover { color: var(--text); box-shadow: inset 0 0 0 1px var(--edge); }
  .find kbd { margin-left: auto; padding: 1px 5px; font-size: 10px; background: none; color: inherit; }
  .right { display: flex; align-items: center; justify-content: flex-end; gap: 10px; height: 100%; font-size: 12px; white-space: nowrap; }
  .tag { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--sub); }
  .tag i { width: 6px; height: 6px; border-radius: 50%; background: var(--warn); }
  .battery { padding: 4px 6px; border-radius: 6px; }
  .battery :global(svg) { color: var(--ok); }
  .battery b { font-weight: 400; }
  .battery span { color: var(--muted); }
  .battery:hover span { color: var(--text); }
  hr { width: 1px; height: 16px; border: 0; background: var(--edge); }
  .window { display: flex; height: 100%; }
  .window button { width: 46px; height: 100%; color: var(--sub); }
  .window button:hover { background: var(--raised); color: var(--text); }
  .window .close:hover { background: #c42b1c; color: #fff; }
  @media (max-width: 1160px) { .battery span { display: none; } }
</style>
