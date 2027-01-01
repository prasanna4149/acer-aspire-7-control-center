<script lang="ts">
  import { onMount } from 'svelte';
  import { strings } from '../strings';
  import Glide from './Glide.svelte';
  import { opening } from './opening';
  /** A thick arc over 250 degrees, filled up to the temperature. */
  let { kind, temp, note, rest = null }: { kind: 'cpu' | 'gpu'; temp: number | null; note: string; rest?: string | null } = $props();
  const TICKS = 41;
  const angles = Array.from({ length: TICKS }, (_, i) => -125 + (i * 250) / (TICKS - 1));
  // Fills from empty when the app starts.
  const first = !opening.done;
  let filled = $state(!first);
  onMount(() => void requestAnimationFrame(() => (filled = true)));
  const share = $derived(!filled || rest || temp === null ? 0 : Math.max(0, Math.min(100, temp)));
  // From lower left over the top to lower right, radius 45.
  const ARC = 'M-36.86 25.81A45 45 0 1 1 36.86 25.81';
</script>

<div class={['dial', kind, { first }]}>
  <div class="face">
    <svg viewBox="-60 -60 120 98" aria-hidden="true">
      <defs><linearGradient id="dial-{kind}" gradientUnits="userSpaceOnUse" x1="-45" y1="30" x2="45" y2="-20"><stop class="from" /><stop class="to" offset="1" /></linearGradient></defs>
      {#each angles as angle (angle)}<path class={['tick', { lit: share && (angle + 125) / 2.5 <= share }]} transform="rotate({angle})" d="M0 -58v3.5" />{/each}
      <path class="track" d={ARC} />
      {#if temp !== null && !rest}
        <path class="halo" d={ARC} pathLength="100" stroke-dasharray="{share} 200" />
        <path class="fill" d={ARC} pathLength="100" stroke-dasharray="{share} 200" stroke="url(#dial-{kind})" />
        <path class="tip" style:transform="rotate({share * 2.5 - 125}deg)" d="M0 -50.5v11" />
      {/if}
    </svg>
    <span>{strings.parts[kind]}</span>
    {#if rest}<strong class="word">{rest}</strong>
    {:else if temp === null}<strong class="word">{strings.noData}</strong>
    {:else}<strong><Glide value={temp} /><em>°</em></strong>{/if}
  </div>
  <small>{note}</small>
</div>

<style>
  .dial { display: flex; flex-direction: column; align-items: center; gap: 2px; min-width: 0; }
  .cpu { --tone: var(--cpu); }
  .gpu { --tone: var(--gpu); }
  .face { position: relative; width: min(100%, var(--dial, clamp(128px, 19vh, 172px))); }
  svg { display: block; width: 100%; }
  path { fill: none; }
  .tick { stroke: var(--rail); stroke-width: 1.2; }
  .lit { stroke: var(--tone); }
  .track { stroke: var(--rail); stroke-width: 9; opacity: 0.55; }
  /* Looks like light, without the cost of a blur. */
  .halo { stroke: var(--tone); stroke-width: 17; opacity: 0.13; }
  .fill { stroke-width: 9; }
  .tip { stroke: var(--text); stroke-width: 2; }
  .halo, .fill { transition: stroke-dasharray var(--t-entry) var(--ease); }
  .tip { transition: transform var(--t-entry) var(--ease); }
  .first :is(.halo, .fill, .tip) { transition-duration: 900ms; }
  .from { stop-color: color-mix(in srgb, var(--tone) 45%, var(--panel)); }
  .to { stop-color: var(--tone); }
  span, strong { position: absolute; left: 0; width: 100%; text-align: center; }
  span { top: 27%; font-size: 12px; font-weight: 700; color: var(--sub); }
  strong { top: 43%; font: 600 44px/1 var(--font-num); font-variant-numeric: tabular-nums; }
  .word { top: 50%; font-size: 20px; color: var(--muted); }
  em { position: absolute; font-style: normal; font-size: 0.6em; color: var(--muted); }
  small { min-height: 18px; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
