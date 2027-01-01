<script lang="ts">
  import Card from '../../lib/components/Card.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Slider from '../../lib/components/Slider.svelte';
  import type { MouseSettings } from '../../lib/ipc';
  import { toHex, toRgb } from '../../lib/stores/light.svelte';
  import { DPI, mouse } from '../../lib/stores/mouse.svelte';
  import { strings } from '../../lib/strings';

  let { draft }: { draft: MouseSettings } = $props();
  const RATES = [125, 250, 500, 1000].map((id) => ({ id, name: strings.hz(id) }));
</script>

<Card title={strings.dpi} aside={strings.dpiWhy}>
  <ul>
    {#each draft.stages as stage, i (i)}
      {const used = $derived(draft.stage === i)}
      <li class={{ used, off: !stage.on }}>
        {#if used}<i class="cut"></i>{/if}
        <input type="color" aria-label={strings.stageColour(i + 1)} title={strings.stageColour(i + 1)} value={toHex(stage.colour)} oninput={(e) => mouse.changeStage(i, { colour: toRgb(e.currentTarget.value) })} />
        <button class="use" aria-pressed={used} disabled={!stage.on} aria-label={strings.stageUse(i + 1)} onclick={() => mouse.change({ stage: i })}>{strings.stageOf(i + 1)}<small>{used ? strings.stageInUse : ''}</small></button>
        <Slider bare label={strings.stageDpi(i + 1)} min={0} max={DPI.length - 1} value={DPI.indexOf(stage.dpi)} text={strings.dpiOf(stage.dpi)} disabled={!stage.on} set={(at) => mouse.changeStage(i, { dpi: DPI[at]! })} />
        <b class="num">{strings.dpiOf(stage.dpi)}</b>
        <button class="switch" role="switch" aria-checked={stage.on} aria-label={strings.stageOn(i + 1)} disabled={used} title={used ? strings.stageInUse : undefined} onclick={() => mouse.changeStage(i, { on: !stage.on })}><i></i></button>
      </li>
    {/each}
  </ul>
</Card>
<Card title={strings.pollingRate} quiet>
  <div class="row"><span>{strings.pollingRate}<small>{strings.pollingWhy}</small></span><Segment label={strings.pollingRate} options={RATES} value={draft.polling_hz} choose={(polling_hz) => mouse.change({ polling_hz })} /></div>
  <Slider label={strings.fireTime} hint={strings.fireWhy} min={10} max={300} value={draft.fire_ms} text={strings.ms(draft.fire_ms)} set={(fire_ms) => mouse.change({ fire_ms })} />
</Card>

<style>
  ul { margin: 8px -12px -8px; list-style: none; }
  li { position: relative; display: grid; grid-template-columns: 26px 72px minmax(0, 1fr) 58px 38px; align-items: center; gap: 14px; height: 48px; padding: 0 12px 0 24px; border-radius: 12px; }
  li.used { background: color-mix(in srgb, var(--accent) 11%, transparent); }
  li.off :is(.num, .use) { color: var(--muted); }
  .cut { position: absolute; left: 9px; }
  .use { flex-direction: column; align-items: flex-start; gap: 0; height: 100%; font-weight: 700; }
  .use small { font-size: 12px; line-height: 1.2; font-weight: 400; color: color-mix(in srgb, var(--accent) 78%, var(--text)); }
  .use small:empty { display: none; }
  .num { font-size: 20px; text-align: right; }
  .switch:disabled { opacity: 0.4; }
  input[type='color'] { width: 26px; height: 26px; padding: 0; border: 0; border-radius: 4px; background: none; cursor: pointer; transform: skewX(-18deg); overflow: hidden; }
  input::-webkit-color-swatch-wrapper { padding: 0; }
  input::-webkit-color-swatch { border: 0; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 52px; border-bottom: 1px solid var(--line); padding-bottom: 8px; }
  small { display: block; font-size: 12px; line-height: 1.4; color: var(--muted); }
</style>
