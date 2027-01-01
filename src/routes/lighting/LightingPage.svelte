<script lang="ts">
  import { COLD, camera, drawScene } from '../../lib/art/models/scene';
  import { Pose } from '../../lib/art/pose.svelte';
  import { idleSteps } from '../../lib/art/spin.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import type { ColourName } from '../../lib/ipc';
  import { PRESETS, light } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';

  const pose = new Pose([0.05, 0.86]);
  const shape = { kind: 'keyboard', spread: 0, ...COLD } as const;
  const names = [...Object.keys(PRESETS), 'custom'] as ColourName[];
  const LEVELS = [0, 1, 2, 3, 4].map((id) => ({ id, name: id ? String(id) : strings.off }));
  // Neither is marked until one is chosen: the laptop does not report it.
  const BREATHING = [{ id: false, name: strings.off }, { id: true, name: strings.on }];
  const SLEEP = [0, 30, 60, 300, 900].map((id) => ({ id, name: strings.sleepName(id) }));
  const RAINBOW = 'linear-gradient(100deg, #ff3d59, #ffb241, #48e08a, #4785ff, #a64aff)';

  const paint = (name: ColourName) => {
    if (name === 'custom') return RAINBOW;
    const [a, b, c] = PRESETS[name];
    return a === b ? `linear-gradient(100deg, color-mix(in srgb, ${a} 78%, #000), ${a} 60%, color-mix(in srgb, ${a} 80%, #fff))` : `linear-gradient(100deg, ${a} 30%, ${b} 34% 64%, ${c} 68%)`;
  };

  // The page is lit by the keyboard. With the breathing effect on, that light breathes too.
  let breath = $state(0);
  $effect(() => {
    if (light.now.breathing) return idleSteps((ms) => (breath += ms / 900));
    breath = 0;
  });
  const shine = $derived(light.look.brightness * (0.65 + 0.35 * Math.cos(breath)));
</script>

<PageHead title={strings.titles.lighting} state={light.summary}>
  <fieldset disabled={live.watchOnly}><div class="level">{strings.brightness}<Segment label={strings.brightness} options={LEVELS} value={light.now.brightness} choose={(level) => light.setBrightness(level)} /></div></fieldset>
</PageHead>
<div class="stage desk" title={strings.lightUnknown}>
  <div class="shine" style:opacity={shine} style:background="radial-gradient(ellipse 34% 62% at 24% 52%, {light.look.zones[0]}a0, transparent), radial-gradient(ellipse 34% 62% at 50% 56%, {light.look.zones[1]}a0, transparent), radial-gradient(ellipse 34% 62% at 76% 52%, {light.look.zones[2]}a0, transparent)"></div>
  <Turntable label={strings.keyboardModel} {pose}
    draw={(ctx) => drawScene(ctx, camera(pose.shot, shape), { ...shape, look: light.look, lightTheme: theme.shown === 'light' })} />
</div>
<Notice />
<Card title={strings.colour} aside={strings.threeZones}>
  <fieldset disabled={live.watchOnly}>
  <div class="colours" role="group" aria-label={strings.colour}>
    {#each names as name (name)}
      <button aria-pressed={light.now.colour === name} onclick={() => light.setColour(name)}><i style:background={paint(name)}></i>{strings.colourNames[name]}</button>
    {/each}
  </div>
  {#if light.now.colour === 'custom'}
    <div class="zones">
      {#each strings.zoneNames as zone, i (zone)}
        <label>{zone}<input type="color" aria-label={strings.zoneColour(zone)} value={light.custom[i]} onchange={(e) => light.setZone(i, e.currentTarget.value)} /></label>
      {/each}
    </div>
  {/if}
  </fieldset>
</Card>
<fieldset disabled={live.watchOnly}><div class="more">
  {#if live.now?.capabilities?.breathing}<div class="pick"><span>{strings.breathing}<small>{strings.breathingWhy}</small></span><Segment label={strings.breathing} options={BREATHING} value={light.now.breathing} choose={(on) => light.setBreathing(on)} /></div>{/if}
  <div><Toggle label={strings.restoreLight} hint={strings.restoreLightWhy} on={light.now.restore} set={(on) => light.setRestore(on)} /></div>
  <div class="pick sleep"><span>{strings.sleepTimer}<small>{strings.sleepTimerWhy}</small></span><Segment label={strings.sleepTimer} options={SLEEP} value={light.now.sleep_s} choose={(seconds) => light.setSleep(seconds)} /></div>
</div></fieldset>
<p>{strings.lightUnknown}</p>

<style>
  .level { display: flex; align-items: center; gap: 12px; font-size: 13px; color: var(--sub); }
  .desk { flex: 1 0 auto; height: clamp(230px, 41vh, 560px); margin: -10px 0; overflow: visible; }
  .shine { position: absolute; inset: -60px 0 0; z-index: -1; mask: radial-gradient(closest-side, #000 20%, #0000); }
  .colours { display: grid; grid-template-columns: repeat(9, minmax(0, 1fr)); gap: 4px; margin-top: 14px; }
  .colours button { flex-direction: column; gap: 10px; padding: 4px 10px 8px; border-radius: 12px; color: var(--muted); font-size: 12px; }
  .colours button:hover { color: var(--text); background: color-mix(in srgb, var(--text) 4%, transparent); }
  .colours i { position: relative; width: calc(100% - 14px); height: clamp(36px, 6vh, 56px); transform: skewX(-18deg); border-radius: 4px; opacity: 0.82; transition: opacity var(--t-fast), box-shadow var(--t-fast); }
  .colours button:hover i, .colours button[aria-pressed='true'] i { opacity: 1; }
  .colours button[aria-pressed='true'] { color: var(--text); font-weight: 700; }
  .colours button[aria-pressed='true'] i { box-shadow: 0 0 0 3px var(--panel), 0 0 0 5px var(--text); }
  .zones { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; margin-top: 12px; padding-top: 12px; border-top: 1px solid var(--line); }
  label { font-size: 12px; color: var(--sub); cursor: pointer; }
  input { display: block; width: 100%; height: 34px; margin-top: 4px; padding: 0; border: 0; background: transparent; cursor: pointer; }
  .more { display: grid; grid-template-columns: 1fr 1fr 1.5fr; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  .more > div { padding: 8px var(--pad); min-width: 0; }
  .more > div + div { border-left: 1px solid var(--line); }
  .more:not(:has(> :nth-child(3))) { grid-template-columns: 1fr 1.5fr; }
  .pick { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .pick small { display: block; font-size: 12px; line-height: 1.4; color: var(--muted); }
  p { font-size: 12px; color: var(--muted); }
  @media (max-width: 1160px) { .more, .more:not(:has(> :nth-child(3))) { grid-template-columns: 1fr 1fr; } .more .sleep { grid-column: 1 / -1; border: 0; border-top: 1px solid var(--line); } .colours button { padding: 4px 2px 8px; } }
</style>
