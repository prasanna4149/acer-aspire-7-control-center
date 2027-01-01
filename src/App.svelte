<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import ConfirmGpuOff from './lib/components/ConfirmGpuOff.svelte';
  import Palette from './lib/components/Palette.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Welcome from './lib/components/Welcome.svelte';
  import { controls } from './lib/stores/controls.svelte';
  import { light } from './lib/stores/light.svelte';
  import { live } from './lib/stores/live.svelte';
  import { settings } from './lib/stores/settings.svelte';
  import { theme } from './lib/stores/theme.svelte';
  import { view } from './lib/stores/view.svelte';
  import { strings } from './lib/strings';
  import BatteryPage from './routes/battery/BatteryPage.svelte';
  import CoolingPage from './routes/cooling/CoolingPage.svelte';
  import DevicesPage from './routes/devices/DevicesPage.svelte';
  import Home from './routes/home/Home.svelte';
  import LightingPage from './routes/lighting/LightingPage.svelte';
  import ModesPage from './routes/modes/ModesPage.svelte';
  import SettingsPage from './routes/settings/SettingsPage.svelte';
  import SystemPage from './routes/system/SystemPage.svelte';

  const screens = {
    modes: ModesPage,
    cooling: CoolingPage,
    lighting: LightingPage,
    battery: BatteryPage,
    devices: DevicesPage,
    system: SystemPage,
    settings: SettingsPage,
  };
  const Screen = $derived(view.page === 'home' ? null : screens[view.page]);
  let palette = $state<Palette>();

  theme.start();
  live.start();
  controls.start();
  light.start();
  settings.start();
  view.focused = document.hasFocus();
  $effect(() => {
    document.documentElement.toggleAttribute('data-idle', !view.focused);
  });
</script>

<svelte:window onfocus={() => (view.focused = true)} onblur={() => (view.focused = false)} />

<TitleBar onfind={() => palette?.open()} />
<div class="body">
  <Sidebar />
  {#if !Screen}
    <Home />
  {:else}
    {#key view.page}
      <main>
        <div class="page">
          <header>
            <button class="icon-btn" aria-label={strings.back} title={strings.back} onclick={() => view.open('home')}><ArrowLeft size={20} strokeWidth={1.75} /></button>
            <h1>{strings.titles[view.page]}</h1>
          </header>
          <Screen />
        </div>
      </main>
    {/key}
  {/if}
</div>
<Palette bind:this={palette} />
<ConfirmGpuOff />
<Welcome />

<style>
  .body { display: grid; grid-template-columns: auto minmax(0, 1fr); height: calc(100% - var(--cap)); }
  main { overflow: auto; padding: 0 var(--inset) 28px; }
  .page { display: flex; flex-direction: column; gap: var(--gap); max-width: 1510px; min-height: 100%; margin: 0 auto; animation: enter var(--t-entry) var(--ease); }
  header { display: flex; align-items: center; gap: 12px; padding-top: clamp(16px, 2.8vh, 28px); }
  header button { margin-left: -6px; }
  @keyframes enter { from { opacity: 0.25; transform: translateY(5px); } }
</style>
