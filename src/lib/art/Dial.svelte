<script lang="ts">
  import { strings } from '../strings';
  /** 55 ticks over 252 degrees, lit up to the temperature. */
  let { kind, temp, note, rest = null }: { kind: 'cpu' | 'gpu'; temp: number | null; note: string; rest?: string | null } = $props();
  const TICKS = 55;
  const angles = Array.from({ length: TICKS }, (_, i) => -126 + (i * 252) / (TICKS - 1));
  const lit = $derived(rest || temp === null ? 0 : Math.round((TICKS * Math.min(100, temp)) / 100));
</script>

<div class={['dial', kind]}>
  <div class="face">
    <svg viewBox="-60 -60 120 101" aria-hidden="true">
      {#each angles as angle, i (angle)}<path class={{ lit: i < lit }} transform="rotate({angle})" d="M0 -56v8" />{/each}
    </svg>
    <span>{strings.parts[kind]}</span>
    {#if rest}<strong class="word">{rest}</strong>
    {:else if temp === null}<strong class="word">{strings.noData}</strong>
    {:else}<strong>{temp}<em>°</em></strong>{/if}
  </div>
  <small>{note}</small>
</div>

<style>
  .dial { display: flex; flex-direction: column; align-items: center; gap: 4px; min-width: 0; }
  .cpu { --tone: var(--cpu); }
  .gpu { --tone: var(--gpu); }
  .face { position: relative; width: min(100%, clamp(112px, 17vh, 156px)); }
  svg { display: block; width: 100%; }
  path { stroke: var(--rail); stroke-width: 2.6; transition: stroke var(--t-fast); }
  .lit { stroke: var(--tone); }
  span, strong { position: absolute; left: 0; width: 100%; text-align: center; }
  span { top: 24%; font-size: 12px; font-weight: 700; color: var(--sub); }
  strong { top: 42%; font: 600 44px/1 var(--font-num); font-variant-numeric: tabular-nums; }
  .word { top: 50%; font-size: 20px; color: var(--muted); }
  em { position: absolute; font-style: normal; font-size: 0.7em; color: var(--muted); }
  small { min-height: 18px; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
  @media (max-height: 760px) { strong { font-size: 36px; } .word { font-size: 16px; } }
</style>
