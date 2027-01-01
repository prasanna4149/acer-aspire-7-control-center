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
      case 'profile':
        return { Icon: Bookmark, title: strings.profile, line: popup.name };
      case 'failed':
        return { Icon: TriangleAlert, title: strings.writeFailed, line: popup.text, colour: 'var(--crit)' };
    }
  });
</script>

{#if shown}
  <main role="status">
    <span style:color={shown.colour}><shown.Icon size={26} strokeWidth={1.7} /></span>
    <div><b>{shown.title}</b><small>{shown.line}</small></div>
  </main>
{/if}

<style>
  main { display: flex; align-items: center; gap: 14px; height: 100%; padding: 0 20px; background: var(--panel); }
  span { color: var(--accent); }
  div { display: flex; flex-direction: column; min-width: 0; }
  b { font: 700 15px var(--font-title); }
  small { font-size: 12.5px; color: var(--sub); overflow: hidden; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; }
</style>
