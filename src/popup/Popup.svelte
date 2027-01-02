<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import BatteryMedium from '@lucide/svelte/icons/battery-medium';
  import Camera from '@lucide/svelte/icons/camera';
  import Fan from '@lucide/svelte/icons/fan';
  import Keyboard from '@lucide/svelte/icons/keyboard';
  import Plane from '@lucide/svelte/icons/plane';
  import KeyRound from '@lucide/svelte/icons/lock-keyhole';
  import Sun from '@lucide/svelte/icons/sun';
  import Thermometer from '@lucide/svelte/icons/thermometer';
  import Touchpad from '@lucide/svelte/icons/touchpad';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import * as ipc from '../lib/ipc';
  import type { Popup } from '../lib/ipc';
  import { MODES } from '../lib/modes';
  import { theme } from '../lib/stores/theme.svelte';
  import { strings } from '../lib/strings';

  let popup = $state.raw<Popup | null>(null);
  theme.start();
  void listen<Popup>('popup:show', ({ payload }) => (popup = payload));
  ipc.getPopup().then(
    (first) => (popup ??= first),
    () => undefined,
  );

  // The accent of the mode shown, which the theme has for dark and light.
  $effect(() => {
    if (popup?.kind === 'mode') document.documentElement.dataset.mode = popup.mode;
    else delete document.documentElement.dataset.mode;
  });

  const onOff = (on: boolean) => (on ? strings.on : strings.off);
  const shown = $derived.by(() => {
    if (!popup) return null;
    switch (popup.kind) {
      case 'mode': {
        const mode = MODES.find((m) => m.id === (popup as { mode: string }).mode)!;
        return { Icon: mode.Icon, title: strings.powerMode, line: mode.name };
      }
      case 'open_app':
        return { Icon: TriangleAlert, title: strings.powerMode, line: strings.openToChange };
      case 'back':
        return { Icon: Bookmark, title: strings.profile, line: strings.settingsBack };
      case 'light':
        return { Icon: Sun, title: strings.keyboardLight, line: popup.level ? strings.levelOf(popup.level) : strings.off };
      case 'caps':
        return { Icon: Keyboard, title: strings.capsLock, line: onOff(popup.on) };
      case 'num':
        return { Icon: Keyboard, title: strings.numLock, line: onOff(popup.on) };
      case 'scroll':
        return { Icon: Keyboard, title: strings.scrollLock, line: onOff(popup.on) };
      case 'fan':
        return { Icon: Fan, title: strings.fanMode, line: strings.fanModes[popup.mode] };
      case 'full_speed':
        return { Icon: Fan, title: strings.fullSpeed, line: popup.on ? strings.fullStartShort : strings.off };
      case 'charging':
        return { Icon: BatteryMedium, title: strings.titles.battery, line: popup.on ? strings.charging : strings.notCharging };
      case 'fn_lock':
        return { Icon: KeyRound, title: strings.fnLock, line: onOff(popup.on) };
      case 'airplane':
        return { Icon: Plane, title: strings.airplane, line: onOff(popup.on) };
      case 'touchpad':
        return { Icon: Touchpad, title: strings.touchpad, line: onOff(popup.on) };
      case 'camera':
        return { Icon: Camera, title: strings.camera, line: onOff(popup.on) };
      case 'hot':
        return { Icon: Thermometer, title: strings.hotTitle, line: `${popup.temp_c} °C`, colour: 'var(--crit)' };
      case 'fans_full':
        return { Icon: Fan, title: strings.fansFullTitle, line: `${popup.temp_c} °C`, colour: 'var(--crit)' };
      case 'no_temps':
        return { Icon: Thermometer, title: strings.noTempsTitle, line: popup.automatic ? strings.noTempsAutomatic : strings.noTempsLine, colour: 'var(--crit)' };
      case 'settings':
        return { Icon: TriangleAlert, title: strings.settingsBroken, line: popup.restored ? strings.settingsRestored : strings.settingsNew, colour: 'var(--crit)' };
      case 'restarted':
        return { Icon: TriangleAlert, title: strings.appName, line: strings.restarted };
      case 'gpu_on':
        return { Icon: TriangleAlert, title: strings.gpuOnTitle, line: strings.gpuOnLine };
      case 'profile':
        return { Icon: Bookmark, title: strings.profile, line: popup.name };
      case 'failed':
        return { Icon: TriangleAlert, title: strings.writeFailed, line: popup.text, colour: 'var(--crit)' };
    }
  });
</script>

{#if shown}
  <main role="status" style:--tone={shown.colour ?? 'var(--accent)'}>
    <i><shown.Icon size={24} strokeWidth={1.75} /></i>
    <div>
      <small>{shown.title}</small>
      <b class={{ long: shown.line.length > 18 }}>{shown.line}</b>
      {#if popup?.kind === 'light'}<span aria-hidden="true">{#each [1, 2, 3, 4] as n (n)}<em class={{ on: n <= popup.level }}></em>{/each}</span>{/if}
    </div>
  </main>
{/if}

<style>
  main { display: flex; align-items: center; gap: 16px; height: 100%; padding: 0 18px; background: linear-gradient(100deg, color-mix(in srgb, var(--tone) 20%, transparent), transparent 62%), var(--panel); }
  i { position: relative; display: grid; place-items: center; flex: none; width: 46px; height: 46px; color: color-mix(in srgb, var(--tone) 80%, var(--text)); }
  i::before { content: ''; position: absolute; inset: 0 3px; border-radius: 6px; background: color-mix(in srgb, var(--tone) 24%, transparent); transform: skewX(-12deg); }
  i :global(svg) { position: relative; }
  div { flex: 1; display: grid; gap: 1px; min-width: 0; }
  small { font-size: 12px; line-height: 1.3; color: var(--sub); }
  b { font: 600 22px/1.1 var(--font-num); overflow: hidden; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; }
  .long { font: 400 13px/1.35 var(--font-body); }
  span { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; height: 6px; margin-top: 5px; }
  em { background: var(--rail); transform: skewX(-18deg); }
  .on { background: var(--tone); }
</style>
