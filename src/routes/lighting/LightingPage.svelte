<script lang="ts">
  import Palette from '@lucide/svelte/icons/palette';
  import Sun from '@lucide/svelte/icons/sun';
  import { camera, drawScene } from '../../lib/art/models/scene';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Card from '../../lib/components/Card.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import type { ColourName } from '../../lib/ipc';
  import { PRESETS, light } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';

  const pose = new Pose([0.035, 1.11]);
  const shape = { kind: 'keyboard', spread: 0, heat: null } as const;
  const names = [...Object.keys(PRESETS), 'custom'] as ColourName[];
  const SLEEP = [0, 30, 60, 300, 900];
  const RAINBOW = 'conic-gradient(#ff3d59, #ffb241, #75ffac, #4785ff, #a64aff, #ff3d59)';

  const paint = (name: ColourName) => {
    if (name === 'custom') return RAINBOW;
    const [a, b, c] = PRESETS[name];
    return a === b ? a : `linear-gradient(120deg, ${a} 10%, ${b} 50%, ${c} 92%)`;
  };
</script>

<PageHead title={strings.titles.lighting} />
<div class="top"><h2>{strings.keyboardBacklight}</h2><span>{light.summary}</span></div>
<div class="stage desk">
  <Turntable label={strings.keyboardModel} {pose}
    draw={(ctx) => drawScene(ctx, camera(pose.shot, shape), { ...shape, look: light.look, spin: { cpu: 0, gpu: 0 }, time: 0, lightTheme: theme.shown === 'light' })} />
</div>
<p>{strings.lightUnknown}</p>
<Notice />
<div class="grid">
  <Card title={strings.colour} Icon={Palette} aside={strings.threeZones}>
    <div class="colours" role="group" aria-label={strings.colour}>
      {#each names as name (name)}
        <button class="btn" aria-pressed={light.now.colour === name} onclick={() => light.setColour(name)}>
          <i style:background={paint(name)}></i>{strings.colourNames[name]}
        </button>
      {/each}
    </div>
    {#if light.now.colour === 'custom'}
      <div class="zones">
        {#each strings.zoneNames as zone, i (zone)}
          <label>{zone}<input type="color" aria-label={strings.zoneColour(zone)} value={light.custom[i]} onchange={(e) => light.setZone(i, e.currentTarget.value)} /></label>
        {/each}
      </div>
    {/if}
  </Card>
  <Card title={strings.brightness} Icon={Sun}>
    <div class="options">
      <div class="segment" role="group" aria-label={strings.brightness}>
        {#each [0, 1, 2, 3, 4] as level (level)}
          <button aria-pressed={light.now.brightness === level} onclick={() => light.setBrightness(level)}>{level || strings.off}</button>
        {/each}
      </div>
      {#if live.now?.capabilities?.breathing}
        <span>{strings.breathing}</span>
        <div class="segment" role="group" aria-label={strings.breathing}>
          {#each [false, true] as on (on)}
            <button aria-pressed={light.now.breathing === on} onclick={() => light.setBreathing(on)}>{on ? strings.on : strings.off}</button>
          {/each}
        </div>
      {/if}
      <span>{strings.sleepTimer}</span>
      <div class="segment" role="group" aria-label={strings.sleepTimer}>
        {#each SLEEP as seconds (seconds)}
          <button aria-pressed={light.now.sleep_s === seconds} onclick={() => light.setSleep(seconds)}>{strings.sleepName(seconds)}</button>
        {/each}
      </div>
      <button class="switch" role="switch" aria-checked={light.now.restore} onclick={() => light.setRestore(!light.now.restore)}>{strings.restoreLight}<i></i></button>
    </div>
  </Card>
</div>

<style>
  .top { display: flex; align-items: center; justify-content: space-between; color: var(--muted); }
  h2 { font-size: 20px; color: var(--text); }
  .desk { flex: none; height: clamp(240px, 42vh, 520px); border: 1px solid var(--line); border-radius: var(--round); }
  p { font-size: 12.5px; color: var(--muted); }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: var(--gap); }
  .colours { display: grid; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 8px; margin-top: 14px; }
  .colours button { justify-content: flex-start; padding: 0 11px; }
  .colours button[aria-pressed='true'] { border-color: var(--accent); }
  .colours i { width: 15px; height: 15px; border-radius: 50%; box-shadow: inset 0 0 0 1px var(--edge); }
  .zones { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; margin-top: 18px; padding-top: 14px; border-top: 1px solid var(--line); }
  label { font-size: 12px; color: var(--sub); cursor: pointer; }
  input { display: block; width: 100%; height: 33px; margin-top: 6px; padding: 0; border: 0; background: transparent; cursor: pointer; }
  .options { display: flex; flex-direction: column; align-items: flex-start; gap: 10px; margin-top: 14px; }
  .options span { font-size: 12px; color: var(--sub); }
  .switch { align-self: stretch; min-height: 38px; }
</style>
