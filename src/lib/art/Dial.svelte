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
      <path class="ring" d="M-34 26A43 43 0 1 1 34 26" />
    </svg>
    <span>{strings.parts[kind]}</span>
    {#if rest}<strong class="word">{rest}</strong>
    {:else if temp === null}<strong class="word">{strings.noData}</strong>
    {:else}<strong>{temp}<em>°</em></strong>{/if}
  </div>
  <small>{note}</small>
</div>

<style>
  .dial { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .cpu { --tone: var(--cpu); }
  .gpu { --tone: var(--gpu); }
  .face { position: relative; isolation: isolate; width: min(100%, clamp(84px, 13.2vh, 134px)); }
  .face::before { content: ''; position: absolute; inset: 4% 6% 0; z-index: -1; border-radius: 50%; background: radial-gradient(ellipse at 50% 35%, color-mix(in srgb, var(--tone) 10%, var(--panel)), transparent 71%); }
  svg { display: block; width: 100%; }
  path { stroke: var(--tick); stroke-width: 2.5; stroke-linecap: round; transition: stroke var(--t-fast); }
  .lit { stroke: var(--tone); }
  .ring { fill: none; stroke: var(--line); stroke-width: 1; }
  span, strong { position: absolute; left: 0; width: 100%; text-align: center; }
  span { top: 30%; font-size: 11px; font-weight: 700; letter-spacing: 0.07em; color: var(--tone); }
  /* The tone alone is too light for small text on white. */
  :global(:root[data-theme='light']) span { color: color-mix(in srgb, var(--tone) 70%, var(--text)); }
  strong { top: 44%; font: 700 clamp(24px, 3.45vh, 34px) / 1.4 var(--font-title); letter-spacing: -0.04em; font-variant-numeric: tabular-nums; }
  .word { top: 49%; font-size: 16px; letter-spacing: -0.02em; }
  em { position: absolute; font-style: normal; font-size: 0.72em; }
  small { min-height: 18px; font-size: 11.5px; color: var(--sub); font-variant-numeric: tabular-nums; }
</style>
