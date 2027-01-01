<script lang="ts">
  import type { FanReading } from '../ipc';
  import { strings } from '../strings';
  import { steps, turned } from './spin.svelte';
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

<div class={['rotor', kind]}>
  <div class="wheel" aria-hidden="true">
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
  <span>{kind === 'cpu' ? strings.cpuFan : strings.gpuFan}</span>
  {#if fan}<strong>{fan.fan_rpm.toLocaleString('en-US')}<small>RPM</small></strong><em>{strings.dutyOf(fan.duty_pct)}</em>
  {:else}<strong>{strings.noData}</strong>{/if}
</div>

<style>
  .rotor { display: flex; flex-direction: column; align-items: center; min-width: 0; font-size: 11.5px; color: var(--sub); }
  .cpu { --tone: var(--cpu); }
  .gpu { --tone: var(--gpu); }
  .wheel { position: relative; height: clamp(65px, 11.4vh, 130px); aspect-ratio: 1; margin-bottom: 5px; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  svg:first-child { filter: drop-shadow(0 4px 5px var(--shade)); }
  .tick { stroke: var(--rail); stroke-width: 2.35; stroke-linecap: round; transition: stroke var(--t-fast); }
  .lit { stroke: var(--tone); }
  /* Own layer, so that turning it repaints nothing. */
  .blades { will-change: transform; }
  strong { font: 700 19px/1.25 var(--font-title); letter-spacing: -0.04em; color: var(--text); font-variant-numeric: tabular-nums; }
  small { margin-left: 5px; font: 10px var(--font-body); letter-spacing: 0.03em; color: var(--muted); }
  em { font-style: normal; color: var(--muted); }
</style>
