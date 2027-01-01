<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import Card from '../../lib/components/Card.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Slider from '../../lib/components/Slider.svelte';
  import type { MouseLight, MouseSettings } from '../../lib/ipc';
  import { LIGHT_OFF, MOVING, ONE_COLOUR } from '../../lib/mouse-light';
  import { toHex, toRgb } from '../../lib/stores/light.svelte';
  import { mouse } from '../../lib/stores/mouse.svelte';
  import { strings } from '../../lib/strings';

  let { draft }: { draft: MouseSettings } = $props();
  const light = $derived(draft.light);
  const DIRECTIONS = strings.directions.map((name, id) => ({ id, name }));
  const one = $derived(ONE_COLOUR.includes(light.mode));
  const set = (part: Partial<MouseLight>) => mouse.change({ light: { ...light, ...part } });
  const setColour = (index: number, part: Partial<MouseLight['colours'][number]>) => set({ colours: light.colours.map((c, i) => (i === index ? { ...c, ...part } : c)) });
</script>

<Card title={strings.lightMode}>
  <div class="modes" role="group" aria-label={strings.lightMode}>
    {#each strings.mouseModes as name, mode (mode)}<button aria-pressed={light.mode === mode} onclick={() => set({ mode, speed: light.mode === LIGHT_OFF ? 3 : light.speed })}>{name}</button>{/each}
  </div>
  <p>{strings.lightPreview}</p>
</Card>
{#if light.mode !== LIGHT_OFF}
  <Card title={strings.lightSpeed} quiet>
    <Slider label={strings.brightness} min={0} max={7} value={light.brightness} text="{light.brightness + 1} / 8" set={(brightness) => set({ brightness })} />
    <Slider label={strings.lightSpeed} min={0} max={5} value={light.speed} text="{light.speed + 1} / 6" set={(speed) => set({ speed })} />
    {#if MOVING.includes(light.mode)}<div class="row">{strings.direction}<Segment label={strings.direction} options={DIRECTIONS} value={light.direction} choose={(direction) => set({ direction })} /></div>{/if}
  </Card>
  <Card title={strings.lightColours}>
    {#if one}
      <div class="colours">
        <label><input type="color" aria-label={strings.stageColour(draft.stage + 1)} value={toHex(draft.stages[draft.stage]!.colour)} oninput={(e) => mouse.changeStage(draft.stage, { colour: toRgb(e.currentTarget.value) })} /></label>
        <p>{strings.stageColour(draft.stage + 1)}</p>
      </div>
    {:else}
      <div class="colours">
        {#each light.colours as colour, i (i)}
          <div class={{ off: !colour.on }}>
            <input type="color" aria-label={strings.lightColour(i + 1)} value={toHex(colour.rgb)} oninput={(e) => setColour(i, { rgb: toRgb(e.currentTarget.value) })} />
            <button role="checkbox" aria-checked={colour.on} aria-label={strings.useColour(i + 1)} disabled={colour.on && light.colours.filter((c) => c.on).length === 1} onclick={() => setColour(i, { on: !colour.on })}>{#if colour.on}<Check size={14} strokeWidth={2.4} />{/if}</button>
          </div>
        {/each}
      </div>
    {/if}
  </Card>
{/if}

<style>
  .modes { display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 8px; margin-top: 12px; }
  .modes button { height: 40px; border-radius: var(--radius); background: var(--raised); color: var(--sub); font-size: 13px; }
  .modes button:hover { background: var(--elevated); color: var(--text); }
  .modes button[aria-pressed='true'] { background: var(--accent); color: var(--on); font-weight: 700; }
  p { margin-top: 12px; font-size: 12px; color: var(--muted); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 52px; }
  .colours { display: flex; flex-wrap: wrap; align-items: center; gap: 16px; margin-top: 12px; padding: 0 8px; }
  .colours p { margin: 0 0 0 4px; }
  .colours > div { display: grid; justify-items: center; gap: 8px; }
  input { width: 44px; height: 40px; padding: 0; border: 0; border-radius: 4px; background: none; cursor: pointer; transform: skewX(-18deg); overflow: hidden; }
  input::-webkit-color-swatch-wrapper { padding: 0; }
  input::-webkit-color-swatch { border: 0; }
  .off input { opacity: 0.25; }
  .colours button { width: 32px; height: 32px; border-radius: var(--small); background: var(--raised); }
</style>
