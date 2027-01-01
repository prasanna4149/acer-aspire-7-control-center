<script lang="ts">
  import ConfirmGpuOff from './lib/components/ConfirmGpuOff.svelte';
  import Palette from './lib/components/Palette.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Welcome from './lib/components/Welcome.svelte';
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
  main { overflow: auto; padding: 8px 20px 24px 12px; scrollbar-gutter: stable; }
  .page { display: flex; flex-direction: column; gap: var(--gap); max-width: 1480px; min-height: 100%; margin: 0 auto; animation: enter var(--t-entry) var(--ease); }
  /* One still glow in the colour of the power mode, behind everything. */
  .body::before { content: ''; position: fixed; inset: 0 0 auto var(--sidebar); height: 420px; z-index: -1; background: radial-gradient(ellipse 52% 100% at 50% 0, color-mix(in srgb, var(--accent) var(--glow), transparent), transparent); }
  @keyframes enter { from { opacity: 0.25; transform: translateX(18px); } }
</style>
