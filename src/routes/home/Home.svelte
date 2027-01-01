<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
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
  import Card from '../../lib/components/Card.svelte';
  import QuickControls from '../../lib/components/QuickControls.svelte';
  import Meter from '../../lib/components/Meter.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Stat from '../../lib/components/Stat.svelte';
  import TempCard from '../../lib/components/TempCard.svelte';
  import { PART_INFO } from '../../lib/components/pages';
  import type { System } from '../../lib/ipc';
  import { live } from '../../lib/stores/live.svelte';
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
  let system = $state.raw<System | null>(null);

  // Without it the labels and part tables say "No data".
  onMount(() => void readSystem().then((s) => (system = s), () => undefined));

  const FANS = [['cpu', strings.cpuFan], ['gpu', strings.gpuFan]] as const;
  const fans = $derived(live.now?.fans);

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
        <Segment label={strings.laptopView} options={VIEWS} value={shown} choose={(id) => (shown = id)} />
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
        <Card title={strings.fans}>
          {#snippet aside()}<button class="icon-btn more" aria-label={strings.openPage(strings.titles.cooling)} title={strings.openPage(strings.titles.cooling)} onclick={() => view.open('cooling')}><ArrowUpRight size={18} strokeWidth={1.75} /></button>{/snippet}
          <div class="fans">
            {#each FANS as [id, name] (id)}
              <div><Stat label={name} value={fans?.[id].fan_rpm.toLocaleString('en-US')} unit="rpm" /><Meter value={fans?.[id].duty_pct} tone="var(--{id})" /><em>{fans ? strings.dutyOf(fans[id].duty_pct) : ''}</em></div>
            {/each}
          </div>
        </Card>
        <QuickControls />
      {/if}
    </aside>
  {/if}
</div>

<style>
  .home { display: grid; grid-template: minmax(0, 1fr) auto / minmax(0, 1fr) clamp(300px, 26vw, 400px); gap: var(--gap); min-height: 0; padding: 0 16px 16px 8px; animation: enter var(--t-entry) var(--ease); }
  .expanded { grid-template: minmax(0, 1fr) / 1fr; }
  .bench { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; min-width: 0; border-radius: var(--round); }
  /* Light from behind the laptop, in the colour of the mode. */
  .bench::before { content: ''; position: absolute; inset: 0; z-index: -1; background: radial-gradient(ellipse 46% 44% at 50% 54%, color-mix(in srgb, var(--accent) 15%, transparent), transparent); }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 0 0 12px; }
  header .part { margin-right: auto; }
  header .icon-btn { margin-left: -8px; }
  .name { gap: 12px; white-space: nowrap; }
  .name :global(svg) { margin-left: -4px; color: var(--muted); transition: translate var(--t-fast); }
  .name:hover :global(svg) { translate: 3px; color: var(--text); }
  h1 { line-height: 1.1; }
  h1 span { color: var(--accent); }
  .name em { font: 600 14px/1 var(--font-num); color: var(--muted); }
  .scene { position: relative; min-height: 0; }
  .tools { position: relative; display: flex; align-items: center; justify-content: space-between; height: 40px; padding-left: 12px; }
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
  .parts button { --ink: color-mix(in srgb, var(--part) 84%, var(--text)); position: relative; flex-direction: column; gap: 8px; height: 80px; border-radius: var(--round); background: var(--panel); box-shadow: var(--lift); color: var(--sub); font-size: 13px; }
  :global(:root[data-theme='light']) .parts button { --ink: color-mix(in srgb, var(--part) 54%, #000); }
  .parts button:hover { background: var(--raised); color: var(--text); }
  .parts button[aria-pressed='true'] { color: var(--text); background: color-mix(in srgb, var(--part) 14%, var(--panel)); }
  .parts button[aria-pressed='true'] :global(svg) { color: var(--ink); }
  aside { grid-area: 1 / 2 / 3; display: flex; flex-direction: column; gap: var(--gap); min-height: 0; }
  aside > :global(article:not(:only-child)) { flex: none; }
  .more { width: 32px; height: 32px; margin: -4px -8px -4px 0; }
  .fans { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-top: 12px; }
  .fans div { display: grid; gap: 8px; min-width: 0; }
  .fans em { font-style: normal; font-size: 12px; line-height: 1.2; color: var(--muted); }
  @media (max-width: 1160px) { .tools span { display: none; } }
  @media (max-height: 760px) { .fans em { display: none; } }
  @keyframes enter { from { opacity: 0.25; } }
</style>
