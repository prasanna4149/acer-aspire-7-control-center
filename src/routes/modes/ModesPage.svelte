<script lang="ts">
  import Moon from '@lucide/svelte/icons/moon';
  import Palette from '@lucide/svelte/icons/palette';
  import Waves from '../../lib/art/Waves.svelte';
  import Word from '../../lib/art/Word.svelte';
  import ModeBar from '../../lib/components/ModeBar.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import { MODES } from '../../lib/modes';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { system } from '../../lib/stores/system';
  import { strings } from '../../lib/strings';
  import BoostCard from './BoostCard.svelte';
  import Profiles from './Profiles.svelte';

  const at = $derived(MODES.findIndex((mode) => mode.id === controls.powerMode));
  const mode = $derived(MODES[at]);
</script>

<PageHead title={strings.titles.modes}>
  <div class="screen">
  <button class="btn" title={strings.nightLightWhy} onclick={() => settings.open('night_light')}><Moon size={16} strokeWidth={1.75} />{strings.nightLight}</button>
  <button class="btn" title={strings.colourProfileWhy} onclick={() => settings.open('display')}><Palette size={16} strokeWidth={1.75} />{strings.colourProfile}</button>
  {#await system() then { display }}
    {#if display}
      {const hz = $derived(live.now?.refresh_hz ?? display.refresh_hz)}
      <div class="rate">{strings.refreshRate}<Segment label={strings.refreshRate} options={display.rates.map((rate) => ({ id: rate, name: strings.hz(rate) }))} value={hz} choose={(rate) => controls.setRefreshRate(rate)} /></div>
    {/if}
  {:catch}<p>{strings.systemFailed}</p>{/await}
  </div>
</PageHead>
<section>
  <div class="waves"><Waves bend={Math.max(at, 0)} /></div>
  {#if mode}<h2 class="sr">{mode.name}</h2><div class="word"><Word text={mode.name} /></div>{/if}
  <p role="status">{mode?.text ?? strings.modeUnknown}</p>
  <span>{strings.cycleModes} <kbd>Fn</kbd> + <kbd>3</kbd></span>
</section>
<ModeBar facts />
<Notice />
<BoostCard />
<Profiles />

<style>
  .screen { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .rate { margin-left: 12px; display: flex; align-items: center; gap: 12px; font-size: 13px; color: var(--sub); }
  section { position: relative; isolation: isolate; flex: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 12px; height: clamp(190px, 31vh, 340px); margin: -12px 0 -4px; container-type: inline-size; }
  .waves { position: absolute; inset: 0 -20px; z-index: -1; color: var(--accent); opacity: 0.42; mask: linear-gradient(90deg, #0000, #000 18% 82%, #0000); }
  .word { --tallest: clamp(96px, 19vh, 210px); width: 100%; }
  p { padding: 8px 48px; font-size: 16px; color: var(--text); text-align: center; background: radial-gradient(closest-side, color-mix(in srgb, var(--bg) 88%, transparent), color-mix(in srgb, var(--bg) 70%, transparent) 60%, transparent); }
  span { position: absolute; right: 0; top: 4px; font-size: 12px; color: var(--muted); }
</style>
