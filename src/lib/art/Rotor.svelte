<script lang="ts">
  import type { FanReading } from '../ipc';
  import { steps, turned } from './spin.svelte';
  /** A fan that turns as fast as the real one, with its duty around it. */
  let { kind, fan }: { kind: 'cpu' | 'gpu'; fan: FanReading | null } = $props();
  const TICKS = 64;
  const turns = (n: number) => Array.from({ length: n }, (_, i) => (i * 360) / n);
  const lit = $derived(fan ? Math.round((fan.duty_pct * TICKS) / 100) : 0);
  const rpm = $derived(fan?.fan_rpm ?? 0);
  let angle = $state(0);
  $effect(() => {
    if (rpm) return steps((ms) => (angle = (angle + turned(ms, rpm)) % (2 * Math.PI)));
  });
</script>

<div class={['wheel', kind]} aria-hidden="true">
    <svg viewBox="-66 -66 132 132">
      <defs>
        <linearGradient id="blade-{kind}" x2=".93" y2=".72"><stop stop-color="#353941" /><stop offset=".32" stop-color="#979ca5" /><stop offset=".53" stop-color="#5d636c" /><stop offset="1" stop-color="#232730" /></linearGradient>
        <linearGradient id="cap-{kind}" x1=".2" x2=".6" y2="1"><stop stop-color="#4a4d55" /><stop offset=".5" stop-color="#2b2e35" /><stop offset="1" stop-color="#101117" /></linearGradient>
      </defs>
      {#each turns(TICKS) as angle, i (angle)}<path class={['tick', { lit: i < lit }]} transform="rotate({angle})" d="M0-62v5.6" />{/each}
      <circle r="51" fill="#090b10" stroke="#393c45" stroke-width="1.4" />
    </svg>
    <svg class="blades" viewBox="-66 -66 132 132" style:transform="rotate({angle}rad)">
      {#each turns(17) as angle (angle)}
        <g transform="rotate({angle})">
          <path d="M-9-15Q-17-29-6-47Q2-49 10-46Q-4-33-2-17Z" fill="url(#blade-{kind})" stroke="#111217" stroke-width=".7" />
          <path d="M-8-16Q-16-29-5-46" fill="none" stroke="#fff" stroke-width=".75" opacity=".38" />
        </g>
      {/each}
    </svg>
    <svg viewBox="-66 -66 132 132">
      <circle r="19.3" fill="#0c0d11" />
      <circle r="17.6" fill="url(#cap-{kind})" stroke="#545760" />
    </svg>
</div>

<style>
  .wheel { position: relative; flex: none; width: var(--wheel, 96px); aspect-ratio: 1; }
  .cpu { --tone: var(--cpu); }
  .gpu { --tone: var(--gpu); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .tick { stroke: var(--rail); stroke-width: 2.35; transition: stroke var(--t-fast); }
  .lit { stroke: var(--tone); }
  /* Own layer, so that turning it repaints nothing. */
  .blades { will-change: transform; }
</style>
