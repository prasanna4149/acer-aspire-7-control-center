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
  import { FOLLOWING, MOVING, beat, preview } from '../../lib/effects';
  import type { ColourName, Effect, Zones } from '../../lib/ipc';
  import { PRESETS, light, toHex } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';

  const pose = new Pose([0.05, 0.86]);
  const shape = { kind: 'keyboard', spread: 0, ...COLD } as const;
  const one = $derived(light.now.one_zone === true);
  const names = $derived(([...Object.keys(PRESETS), 'custom'] as ColourName[]).filter((name) => !(one && name === 'tricolour')));
  const LEVELS = [0, 1, 2, 3, 4].map((id) => ({ id, name: id ? String(id) : strings.off }));
  const SLEEP = [0, 30, 60, 300, 900].map((id) => ({ id, name: strings.sleepName(id) }));
  const RAINBOW = 'linear-gradient(100deg, #ff3d59, #ffb241, #48e08a, #4785ff, #a64aff)';

  const paint = (name: ColourName) => {
    if (name === 'custom') return RAINBOW;
    const [a, b, c] = PRESETS[name];
    return a === b ? `linear-gradient(100deg, color-mix(in srgb, ${a} 78%, #000), ${a} 60%, color-mix(in srgb, ${a} 80%, #fff))` : `linear-gradient(100deg, ${a} 30%, ${b} 34% 64%, ${c} 68%)`;
  };

  // Nothing is marked until one is chosen: the laptop does not report it.
  type Choice = Effect | 'still' | 'breathe';
  const chosen: Choice | null = $derived(light.now.effect ?? (light.now.breathing ? 'breathe' : light.now.breathing === false || light.now.colour ? 'still' : null));
  const moving: Choice[] = $derived(['still', ...(live.now?.capabilities?.breathing ? (['breathe'] as const) : []), ...MOVING.filter((effect) => !(one && effect === 'wave'))]);
  const kinds: [string, Choice[]][] = $derived([[strings.effectKinds.moving, moving], [strings.effectKinds.following, FOLLOWING]]);
  const about = (choice: Choice) => (choice === 'still' ? strings.still : choice === 'breathe' ? strings.breathe : strings.effects[choice]);
  const pick = (choice: Choice) => (choice === 'breathe' ? light.setBreathing(true) : choice === 'still' ? light.setEffect(null) : light.setEffect(choice));
  const rests = $derived(light.now.effect && !['random', 'temperature', 'battery', 'mode'].includes(light.now.effect));

  // The page is lit by the keyboard, and moves with it. The model is heavy to draw, so its colours change less often.
  let seconds = $state(0);
  let shown = $state.raw<Zones | null>(null);
  $effect(() => {
    const { effect, breathing } = light.now;
    shown = effect && preview(effect, 0);
    seconds = 0;
    if (!breathing && !(effect && MOVING.includes(effect))) return;
    let time = 0;
    let drawn = 0;
    return idleSteps((ms) => {
      time += ms / 1000;
      if (effect !== 'random' && effect !== 'spectrum' && effect !== 'wave') seconds = time;
      else if (time - drawn >= 0.3) {
        drawn = time;
        shown = preview(effect, time);
      }
    });
  });
  const look = $derived(shown ? { ...light.look, zones: shown.map(toHex) as [string, string, string] } : light.look);
  const shine = $derived(look.brightness * (light.now.breathing ? 0.65 + 0.35 * Math.cos(seconds / 0.9) : light.now.effect === 'heartbeat' ? beat(seconds) : 1));

  let name = $state('');
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const mine = $derived(light.now.colour === 'custom' ? light.now.own.find((one) => same(one.zones, light.now.zones)) : undefined);
  const tint = (zones: Zones) => { const [a, b, c] = zones.map(toHex); return `linear-gradient(100deg, ${a} 30%, ${b} 34% 64%, ${c} 68%)`; };
  async function save() {
    await light.saveOwn(name);
    if (light.now.own.some((one) => one.name === name.trim())) name = '';
  }
</script>

<PageHead title={strings.titles.lighting} state={light.summary}>
  <fieldset disabled={live.watchOnly}><div class="level">{strings.brightness}<Segment label={strings.brightness} options={LEVELS} value={light.now.brightness} choose={(level) => light.setBrightness(level)} /></div></fieldset>
</PageHead>
<div class="stage desk" title={strings.lightUnknown}>
  <div class="shine" style:opacity={shine} style:background="radial-gradient(ellipse 34% 62% at 24% 52%, {look.zones[0]}a0, transparent), radial-gradient(ellipse 34% 62% at 50% 56%, {look.zones[1]}a0, transparent), radial-gradient(ellipse 34% 62% at 76% 52%, {look.zones[2]}a0, transparent)"></div>
  <Turntable label={strings.keyboardModel} {pose}
    draw={(ctx) => drawScene(ctx, camera(pose.shot, shape), { ...shape, look, lightTheme: theme.shown === 'light' })} />
</div>
<Notice />
<Card title={strings.colour} aside={one ? strings.oneZone : strings.threeZones}>
  <fieldset disabled={live.watchOnly}>
  <div class="colours" role="group" aria-label={strings.colour} style:grid-template-columns="repeat({names.length}, minmax(0, 1fr))">
    {#each names as name (name)}
      <button aria-pressed={light.now.colour === name && !(name === 'custom' && mine)} onclick={() => light.setColour(name)}><i style:background={paint(name)}></i>{strings.colourNames[name]}</button>
    {/each}
  </div>
  {#if light.now.own.length}
    <h3>{strings.ownColours}</h3>
    <div class="colours own" role="group" aria-label={strings.ownColours}>
      {#each light.now.own as one (one.name)}
        <button aria-pressed={one === mine} onclick={() => light.setColour('custom', one.zones.map(toHex) as [string, string, string])}><i style:background={tint(one.zones)}></i><span>{one.name}</span></button>
      {/each}
    </div>
  {/if}
  {#if light.now.colour === 'custom'}
    <div class="zones">
      {#if one}
        <label>{strings.oneColour}<input type="color" aria-label={strings.oneColour} value={light.custom[0]} onchange={(e) => light.setColour('custom', [e.currentTarget.value, e.currentTarget.value, e.currentTarget.value])} /></label>
      {:else}
        {#each strings.zoneNames as zone, i (zone)}
          <label>{zone}<input type="color" aria-label={strings.zoneColour(zone)} value={light.custom[i]} onchange={(e) => light.setZone(i, e.currentTarget.value)} /></label>
        {/each}
      {/if}
      {#if mine}
        <button class="text" onclick={() => light.deleteOwn(mine.name)}>{strings.deleteColour(mine.name)}</button>
      {:else}
        <form onsubmit={(e) => { e.preventDefault(); void save(); }}><input type="text" maxlength="24" aria-label={strings.colourName} placeholder={strings.colourName} bind:value={name} /><button class="text" disabled={!name.trim()}>{strings.saveColour}</button></form>
      {/if}
    </div>
  {/if}
  <div class="check">
    {#if light.checking}
      <span role="status">{strings.zoneQuestion}</span>
      <button class="text" onclick={() => light.answerZones(false)}>{strings.zoneThree}</button>
      <button class="text" onclick={() => light.answerZones(true)}>{strings.zoneOne}</button>
    {:else}
      <span>{strings.zoneCheckWhy}</span>
      <button class="text" disabled={light.now.brightness === 0} onclick={() => light.startZoneCheck()}>{strings.zoneCheck}</button>
    {/if}
  </div>
  </fieldset>
</Card>
<Card title={strings.effect} aside={chosen ? about(chosen).text : ''}>
  <fieldset disabled={live.watchOnly}>
  <div class="effects">
    {#each kinds as [kind, choices] (kind)}
      <div role="group" aria-label={kind}><span>{kind}</span>{#each choices as choice (choice)}<button aria-pressed={chosen === choice} title={about(choice).text} onclick={() => pick(choice)}>{about(choice).name}</button>{/each}</div>
    {/each}
  </div>
  {#if rests}<small>{strings.effectRests}</small>{/if}
  </fieldset>
</Card>
<fieldset disabled={live.watchOnly}><div class="more">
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
  h3 { margin: 14px 0 -6px; font-size: 12px; font-weight: 500; color: var(--sub); }
  .own span { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  form { display: contents; }
  .zones { grid-template-columns: repeat(3, 1fr) minmax(150px, 1.2fr) auto; align-items: end; }
  .check { display: flex; align-items: center; gap: 8px; margin-top: 12px; font-size: 12px; color: var(--muted); }
  .check span { margin-right: auto; }
  input[type='text'] { padding: 0 12px; border-radius: 10px; background: var(--well); color: var(--text); font-size: 13px; cursor: text; }
  .text { height: 34px; padding: 0 14px; border-radius: 10px; background: var(--well); color: var(--sub); font-size: 13px; }
  .text:hover:not(:disabled) { color: var(--text); }
  .text:disabled { opacity: 0.45; }
  .effects { display: grid; gap: 8px; margin-top: 12px; }
  .effects div { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .effects span { width: 64px; font-size: 12px; color: var(--muted); }
  .effects button { height: 34px; padding: 0 14px; border-radius: 10px; background: var(--well); color: var(--sub); font-size: 13px; }
  .effects button:hover { color: var(--text); }
  .effects button[aria-pressed='true'] { color: var(--text); font-weight: 700; box-shadow: inset 0 0 0 2px var(--accent); }
  fieldset > small { display: block; margin-top: 8px; font-size: 12px; color: var(--muted); }
  .more { display: grid; grid-template-columns: 1fr 1.5fr; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  .more > div { padding: 8px var(--pad); min-width: 0; }
  .more > div + div { border-left: 1px solid var(--line); }
  .pick { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .pick small { display: block; font-size: 12px; line-height: 1.4; color: var(--muted); }
  p { font-size: 12px; color: var(--muted); }
  @media (max-width: 1160px) { .more { grid-template-columns: 1fr 1.8fr; } .colours button { padding: 4px 2px 8px; } }
</style>
