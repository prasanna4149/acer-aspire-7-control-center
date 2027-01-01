<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Fan from '@lucide/svelte/icons/fan';
  import Focus from '@lucide/svelte/icons/focus';
  import LaptopIcon from '@lucide/svelte/icons/laptop';
  import Layers from '@lucide/svelte/icons/layers';
  import List from '@lucide/svelte/icons/list';
  import Maximize from '@lucide/svelte/icons/maximize';
  import Minimize from '@lucide/svelte/icons/minimize';
  import Minus from '@lucide/svelte/icons/minus';
  import MouseIcon from '@lucide/svelte/icons/mouse';
  import Plus from '@lucide/svelte/icons/plus';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import Thermometer from '@lucide/svelte/icons/thermometer';
  import { onMount } from 'svelte';
  import { Pose } from '../../lib/art/pose.svelte';
  import Rotor from '../../lib/art/Rotor.svelte';
  import Card from '../../lib/components/Card.svelte';
  import QuickControls from '../../lib/components/QuickControls.svelte';
  import Rows from '../../lib/components/Rows.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { PART_INFO } from '../../lib/components/pages';
  import { gb, gpuRest } from '../../lib/format';
  import type { System } from '../../lib/ipc';
  import { live } from '../../lib/stores/live.svelte';
  import { system as readSystem } from '../../lib/stores/system';
  import { PARTS, view } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';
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
  let system = $state.raw<System | null>(null);

  // Without it the labels and part tables say "No data".
  onMount(() => void readSystem().then((s) => (system = s), () => undefined));

  const now = $derived(live.now);
  const gpu = $derived(now?.gpu?.state === 'awake' ? now.gpu : null);
  const asleep = $derived(gpuRest(now?.gpu));
  const readings = $derived([
    [strings.memoryUsed, now?.memory && `${gb(now.memory.used_mb)} / ${gb(now.memory.total_mb)} GB`],
    [strings.gpuPower, asleep || (gpu && `${gpu.power_w.toFixed(1)} W`)],
    [strings.gpuMemory, asleep || (gpu && `${gb(gpu.memory_used_mb)} / ${gb(gpu.memory_total_mb)} GB`)],
    [strings.batteryPower, now?.battery?.rate_mw != null && `${(now.battery.rate_mw / 1000).toFixed(1)} W`],
  ] as const);

  function escape(e: KeyboardEvent) {
    if (e.key !== 'Escape' || document.querySelector('dialog[open]')) return;
    if (expanded) expanded = false;
    else view.part = null;
  }
</script>

<svelte:window onkeydown={escape} />

<div class={['home', { expanded }]}>
  <section class="stage bench">
    <header>
      {#if view.part}
        <button class="icon-btn" aria-label={strings.backToLaptop} title={strings.backToLaptop} onclick={() => (view.part = null)}><ArrowLeft size={20} strokeWidth={1.75} /></button>
        <h1 class="part">{strings.parts[view.part]}</h1>
      {:else}
        <button class="name" title={strings.titles.system} onclick={() => view.open('system')}><h1>Aspire <span>7</span></h1><em>A715-79G</em><ChevronRight size={15} /></button>
        <div class="segment" role="group" aria-label={strings.laptopView}>
          {#each VIEWS as { id, name, Icon } (id)}
            <button aria-pressed={shown === id} onclick={() => (shown = id)}><Icon size={16} strokeWidth={1.75} />{name}</button>
          {/each}
        </div>
      {/if}
    </header>
    <div class="scene"><LaptopModel {shown} {labels} {pose} {system} /></div>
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
    {#if !expanded}
      {#if view.part}
        <div class="parts">
          {#each parts as { id, colour, Icon } (id)}
            <button style:--part={colour} aria-pressed={view.part === id} onclick={() => view.inspect(id)}><Icon size={19} strokeWidth={1.75} />{strings.parts[id]}</button>
          {/each}
        </div>
      {:else}<ModeDeck />{/if}
    {/if}
  </section>

  {#if !expanded}
    <aside>
      {#if view.part}
        <PartPanel part={view.part} {system} />
      {:else}
        <TempCard />
        <Card title={strings.fans} Icon={Fan}>
          {#snippet aside()}<button class="icon-btn more" aria-label={strings.openPage(strings.titles.cooling)} title={strings.openPage(strings.titles.cooling)} onclick={() => view.open('cooling')}><ArrowUpRight size={17} /></button>{/snippet}
          <div class="fans"><Rotor kind="cpu" fan={now?.fans?.cpu ?? null} /><Rotor kind="gpu" fan={now?.fans?.gpu ?? null} /></div>
        </Card>
        <QuickControls />
        <Card title={strings.readings} Icon={List}><Rows rows={readings} /></Card>
      {/if}
    </aside>
  {/if}
</div>

<style>
  .home { display: grid; grid-template-columns: minmax(0, 1fr) var(--studio); min-height: 0; animation: enter var(--t-entry) var(--ease); }
  .expanded { grid-template-columns: 1fr; }
  .bench { display: grid; grid-template-rows: auto minmax(0, 1fr) auto auto; min-width: 0; }
  .bench::after { content: ''; position: absolute; inset: 6% 0 13%; z-index: -2; background: radial-gradient(ellipse 42% 40% at 49% 45%, color-mix(in srgb, var(--accent) 8%, transparent), transparent); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: clamp(18px, 3.2vh, 40px) var(--indent) 0; }
  header .part { margin-right: auto; }
  .name { gap: 14px; }
  .name :global(svg) { margin-left: -8px; color: var(--muted); }
  .name:hover :global(svg) { color: var(--accent); }
  h1 { font-size: clamp(27px, 2.4vw, 40px); letter-spacing: -0.056em; line-height: 1.1; white-space: nowrap; }
  h1 span { color: var(--accent); }
  em { padding-left: 14px; border-left: 1px solid var(--edge); font: 12px var(--font-mono); letter-spacing: 0.045em; color: var(--muted); }
  .scene { position: relative; min-height: 0; }
  .tools { position: relative; display: flex; align-items: center; justify-content: space-between; padding: 0 var(--indent) clamp(12px, 2.2vh, 24px); }
  .tools span { display: flex; align-items: center; gap: 7px; font-size: 11.5px; color: var(--muted); }
  .bar { position: absolute; left: 50%; translate: -50%; display: flex; align-items: center; gap: 1px; padding: 3px 7px; border-radius: 11px; background: color-mix(in srgb, var(--metal) 62%, transparent); box-shadow: inset 0 1px var(--shine), 0 2px 7px #0001; }
  .bar button { width: 32px; height: 32px; border-radius: 6px; color: var(--sub); }
  .bar button:hover:not(:disabled) { background: var(--raised); color: var(--text); }
  .bar button:disabled { opacity: 0.4; }
  .bar .zoom { width: 48px; font: 11.5px var(--font-mono); }
  .bar .on { color: var(--accent); }
  .bar i { width: 1px; height: 14px; margin: 0 5px; background: var(--edge); }
  .parts { display: grid; grid-template-columns: repeat(6, 1fr); gap: 8px; padding: clamp(14px, 2.2vh, 26px) var(--indent); border-top: 1px solid var(--line); background: var(--side); }
  .parts button { --ink: color-mix(in srgb, var(--part) 84%, var(--text)); flex-direction: column; gap: 7px; min-height: 70px; border-radius: 9px; background: linear-gradient(var(--shine), transparent), var(--metal); box-shadow: inset 0 1px var(--edge), 0 2px 2px var(--shade); color: var(--sub); font-size: 12px; }
  :global(:root[data-theme='light']) .parts button { --ink: color-mix(in srgb, var(--part) 54%, #000); }
  .parts button:hover { color: var(--text); }
  .parts button[aria-pressed='true'] { color: var(--ink); background: color-mix(in srgb, var(--part) 13%, var(--well)); box-shadow: inset 0 0 0 1px var(--ink); }
  aside { --card-pad: clamp(11px, 1.7vh, 21px) clamp(14px, 1.35vw, 23px); --row: clamp(27px, 4vh, 42px); display: flex; flex-direction: column; gap: clamp(9px, 1.4vh, 16px); padding: clamp(9px, 1.08vw, 17px); border-left: 1px solid var(--line); overflow: auto; scrollbar-width: thin; }
  aside > :global(article) { flex-shrink: 0; }
  aside > :global(article:first-child) { flex: 1 0 auto; }
  .more { width: 24px; height: 24px; margin: -2px -4px; }
  .fans { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: clamp(7px, 1.4vh, 19px); }
  @keyframes enter { from { opacity: 0.25; } }
</style>
