<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Focus from '@lucide/svelte/icons/focus';
  import LaptopIcon from '@lucide/svelte/icons/laptop';
  import Layers from '@lucide/svelte/icons/layers';
  import Maximize from '@lucide/svelte/icons/maximize';
  import Minimize from '@lucide/svelte/icons/minimize';
  import Minus from '@lucide/svelte/icons/minus';
  import MouseIcon from '@lucide/svelte/icons/mouse';
  import Plus from '@lucide/svelte/icons/plus';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import Thermometer from '@lucide/svelte/icons/thermometer';
  import { onMount } from 'svelte';
  import { Pose } from '../../lib/art/pose.svelte';
  import QuickControls from '../../lib/components/QuickControls.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { PART_INFO } from '../../lib/components/pages';
  import type { System } from '../../lib/ipc';
  import { MODES } from '../../lib/modes';
  import { controls } from '../../lib/stores/controls.svelte';
  import { system as readSystem } from '../../lib/stores/system';
  import { PARTS, view } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';
  import Glance from './Glance.svelte';
  import LaptopModel, { type LaptopView } from './LaptopModel.svelte';
  import ModeDeck from './ModeDeck.svelte';
  import PartPanel from './PartPanel.svelte';

  const VIEWS = [
    { id: 'laptop', name: strings.laptop, Icon: LaptopIcon },
    { id: 'exploded', name: strings.exploded, Icon: Layers },
    { id: 'thermal', name: strings.thermal, Icon: Thermometer },
  ] as const satisfies readonly { id: LaptopView; name: string; Icon: unknown }[];

  const parts = PARTS.map((id) => ({ id, ...PART_INFO[id] }));
  const pose = new Pose([0.49, 0.55], 1.27);
  let shown = $state<LaptopView>('exploded');
  let labels = $state(true);
  let expanded = $state(false);
  /** The power mode, written large behind the laptop. */
  const word = $derived(MODES.find((mode) => mode.id === controls.powerMode)?.name);
  let system = $state.raw<System | null>(null);

  // Without it the labels and part tables say "No data".
  onMount(() => void readSystem().then((s) => (system = s), () => undefined));


  function escape(e: KeyboardEvent) {
    if (e.key !== 'Escape' || document.querySelector('dialog[open]')) return;
    if (expanded) expanded = false;
    else view.part = null;
  }
</script>

<svelte:window onkeydown={escape} />

<div class={['home', { expanded }]}>
  <section class="stage bench">
    <i class="platform" aria-hidden="true"></i>
    {#if word && !view.part}{#key word}<b class="word" aria-hidden="true" style:--length={word.length}>{word}</b>{/key}{/if}
    <header>
      {#if view.part}
        <button class="icon-btn" aria-label={strings.backToLaptop} title={strings.backToLaptop} onclick={() => (view.part = null)}><ArrowLeft size={20} strokeWidth={1.75} /></button>
        <h1 class="part">{strings.parts[view.part]}</h1>
      {:else}
        <button class="name" title={strings.titles.system} onclick={() => view.open('system')}><h1>Aspire <span>7</span></h1><em>A715-79G</em><ChevronRight size={15} /></button>
        <Segment label={strings.laptopView} options={VIEWS} value={shown} choose={(id) => (shown = id)} />
      {/if}
    </header>
    <div class={['scene', { low: !view.part }]}><LaptopModel {shown} {labels} {pose} {system} /></div>
    <div class="tools">
      <span><MouseIcon size={16} strokeWidth={1.75} />{strings.dragToTurn}</span>
      <div class="bar">
        {#if !view.part}<button class={{ on: labels }} aria-label={strings.labels} title={strings.labels} aria-pressed={labels} onclick={() => (labels = !labels)}><Focus size={16} /></button><i></i>{/if}
        <button aria-label={strings.zoomOut} title={strings.zoomOut} disabled={pose.zoom <= 0.6} onclick={() => pose.zoomTo(pose.zoom - 0.1)}><Minus size={16} /></button>
        <button class="zoom" title={strings.zoomReset} onclick={() => pose.zoomTo(1)}>{Math.round(pose.zoom * 100)}%</button>
        <button aria-label={strings.zoomIn} title={strings.zoomIn} disabled={pose.zoom >= 2} onclick={() => pose.zoomTo(pose.zoom + 0.1)}><Plus size={16} /></button><i></i>
        <button aria-label={strings.resetView} title={strings.resetView} onclick={() => pose.reset()}><RotateCcw size={16} /></button>
      </div>
      <button class="icon-btn" aria-label={expanded ? strings.shrink : strings.expand} title={expanded ? strings.shrink : strings.expand} onclick={() => (expanded = !expanded)}>
        {#if expanded}<Minimize size={19} strokeWidth={1.75} />{:else}<Maximize size={19} strokeWidth={1.75} />{/if}
      </button>
    </div>
  </section>

  {#if !expanded}
    <div class="under">
      {#if view.part}
        <div class="parts" role="group" aria-label={strings.laptopParts}>
          {#each parts as { id, colour, Icon } (id)}
            <button style:--part={colour} aria-pressed={view.part === id} onclick={() => view.inspect(id)}><Icon size={20} strokeWidth={1.75} />{strings.parts[id]}</button>
          {/each}
        </div>
      {:else}<ModeDeck /><Glance />{/if}
    </div>
    <aside>
      {#if view.part}
        <PartPanel part={view.part} {system} />
      {:else}
        <TempCard />
        <QuickControls />
      {/if}
    </aside>
  {/if}
</div>

<style>
  .home { display: grid; grid-template: minmax(0, 1fr) auto / minmax(0, 1fr) clamp(308px, 27vw, 420px); gap: var(--gap); min-height: 0; padding: 0 16px 16px 8px; animation: enter var(--t-entry) var(--ease); }
  .expanded { grid-template: minmax(0, 1fr) / 1fr; }
  /* The picture fills the whole stage; the controls lie on top of it. */
  .bench { display: flex; flex-direction: column; justify-content: space-between; min-width: 0; container-type: inline-size; }
  /* A soft light from above and a round platform, in the colour of the mode. */
  .bench::before { content: ''; position: absolute; inset: 0; z-index: -1; background: radial-gradient(ellipse 44% 52% at 50% 42%, color-mix(in srgb, var(--accent) 17%, transparent), transparent); }
  .platform { position: absolute; left: 50%; bottom: 7%; z-index: -1; width: min(92cqw, 940px); aspect-ratio: 2.7; translate: -50%; border-radius: 50%; background: radial-gradient(closest-side, color-mix(in srgb, var(--accent) 36%, transparent), color-mix(in srgb, var(--accent) 9%, transparent) 70%, transparent 99%); mask: linear-gradient(#0006, #000 70%); }
  .platform::before, .platform::after { content: ''; position: absolute; inset: 0; border: 1px solid color-mix(in srgb, var(--accent) 30%, transparent); border-radius: 50%; }
  .platform::after { inset: 12%; border-color: color-mix(in srgb, var(--accent) 55%, transparent); }
  header { position: relative; z-index: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 0 0 12px; pointer-events: none; }
  header > :global(*), .tools > * { pointer-events: auto; }
  header .part { margin-right: auto; }
  header .icon-btn { margin-left: -8px; }
  .name { gap: 12px; white-space: nowrap; }
  .name :global(svg) { margin-left: -4px; color: var(--muted); transition: translate var(--t-fast); }
  .name:hover :global(svg) { translate: 3px; color: var(--text); }
  h1 { line-height: 1.1; }
  .name h1 { font-size: 20px; }
  h1 span { color: var(--accent); }
  .name em { font: 600 14px/1 var(--font-num); color: var(--muted); }
  .scene { position: absolute; inset: 0; }
  /* The laptop stands in front of the lower edge of the word. */
  .scene.low { top: clamp(64px, 11.5cqw, 124px); }
  /* As wide as the stage for every mode: short names get more air. It leans like the logo and ends as an outline. */
  .word { --air: max(0em, calc(6.1em / var(--length) - 0.51em)); position: absolute; top: 52px; left: 0; z-index: -1; width: 100%; font: 600 min(14.6cqw, calc(172cqw / var(--length)), 190px)/0.86 var(--font-num); letter-spacing: var(--air); text-indent: var(--air); text-align: center; text-transform: uppercase; white-space: nowrap; color: transparent; background: linear-gradient(180deg, color-mix(in srgb, var(--accent) 30%, var(--text)) 10%, var(--accent) 42%, transparent 88%); background-clip: text; -webkit-text-stroke: 1px color-mix(in srgb, var(--accent) 50%, transparent); transform: skewX(-8deg); animation: rise 420ms var(--ease); }
  .tools { position: relative; z-index: 1; pointer-events: none; display: flex; align-items: center; justify-content: space-between; height: 40px; padding-left: 12px; }
  .tools span { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--muted); }
  .bar { position: absolute; left: 50%; translate: -50%; display: flex; align-items: center; padding: 4px; border-radius: 12px; background: var(--panel); box-shadow: var(--lift); }
  .bar button { width: 32px; height: 32px; border-radius: 8px; color: var(--sub); }
  .bar button:hover:not(:disabled) { background: var(--raised); color: var(--text); }
  .bar button:disabled { opacity: 0.35; }
  .bar .zoom { width: 52px; font: 600 14px/1 var(--font-num); }
  .bar .on { color: var(--accent); }
  .bar i { width: 1px; height: 16px; margin: 0 4px; background: var(--edge); }
  .under { grid-row: 2; display: grid; gap: var(--gap); min-width: 0; }
  .parts { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 8px; }
  .parts button { --ink: color-mix(in srgb, var(--part) 84%, var(--text)); position: relative; flex-direction: column; gap: 8px; height: 80px; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); color: var(--sub); font-size: 13px; }
  :global(:root[data-theme='light']) .parts button { --ink: color-mix(in srgb, var(--part) 54%, #000); }
  .parts button:hover { background: var(--raised); color: var(--text); }
  .parts button[aria-pressed='true'] { color: var(--text); background: color-mix(in srgb, var(--part) 14%, var(--panel)); }
  .parts button[aria-pressed='true'] :global(svg) { color: var(--ink); }
  aside { grid-area: 1 / 2 / 3; display: flex; flex-direction: column; gap: var(--gap); min-height: 0; }
  aside > :global(article:not(:only-child)) { flex: none; }
  @media (max-width: 1160px) { .tools span { display: none; } }
  @keyframes rise { from { opacity: 0; transform: translateY(28px) skewX(-8deg); } }
  @keyframes enter { from { opacity: 0.25; } }
</style>
