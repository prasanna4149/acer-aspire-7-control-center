<script lang="ts">
  import Zap from '@lucide/svelte/icons/zap';
  import { MODES } from '../../lib/modes';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';
  const wave = (i: number) =>
    Array.from({ length: 17 }, (_, n) => {
      const y = 18 + n * 2.6;
      return { d: `M-10 ${y + 15}C60 ${y - 16} 88 ${y + 20 - i * 9} 130 ${y + 6}S174 ${y - 18} 238 ${y - 10 - i * 12}`, opacity: 0.17 + Math.sin(n / 5) * 0.65 };
    });
</script>

<section>
  <header><Zap size={17} strokeWidth={1.8} /><h2>{strings.powerMode}</h2>{#if live.now?.gpu?.state === 'off'}<button class="btn gpu" onclick={() => controls.turnGpuOn()}>{strings.turnGpuOn}</button>{/if}<span class={{ bad: controls.error }} role="status">{controls.error ?? (controls.powerMode ? '' : strings.modeUnknown)}</span><em><kbd>Fn</kbd> + <kbd>3</kbd></em></header>
  <div class="modes">
    {#each MODES as { id, name, Icon, colour }, i (id)}
      <button aria-pressed={controls.powerMode === id} style:--mode={colour} onclick={() => controls.setPowerMode(id)}>
        <svg style:stroke={colour} viewBox="0 0 218 84" preserveAspectRatio="none" aria-hidden="true">{#each wave(i) as w (w.d)}<path d={w.d} opacity={w.opacity} />{/each}</svg>
        <Icon size={21} strokeWidth={1.7} />{name}
      </button>
    {/each}
  </div>
</section>

<style>
  section { padding: clamp(15px, 2.2vh, 25px) var(--indent) clamp(19px, 3vh, 31px); border-top: 1px solid var(--line); background: linear-gradient(180deg, var(--shine), transparent 3px), var(--side); }
  header { display: flex; align-items: center; gap: 8px; margin-bottom: clamp(12px, 1.98vh, 20px); }
  header > :global(svg) { color: var(--accent); }
  h2 { font-size: 16px; white-space: nowrap; }
  span { margin-left: 5px; font-size: 12px; color: var(--muted); }
  .gpu { min-height: 28px; }
  .bad { color: var(--crit); }
  em { margin-left: auto; font-style: normal; font-size: 10px; color: var(--muted); white-space: nowrap; }
  .modes { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: clamp(8px, 1vw, 16px); }
  .modes button { position: relative; height: clamp(54px, 7.75vh, 82px); padding: 0 7px; gap: 10px; overflow: hidden; border: 1px solid var(--line); border-radius: 11px; background: linear-gradient(165deg, var(--shine), transparent), var(--metal); box-shadow: inset 0 1px var(--edge), 0 3px 0 var(--well), 0 4px 0 var(--line), 0 6px 10px var(--shade); color: var(--sub); font-size: clamp(12px, 0.93vw, 15px); }
  .modes button:hover { color: var(--text); }
  .modes button[aria-pressed='true'] { color: var(--text); border-color: var(--accent); background: color-mix(in srgb, var(--accent) 13%, var(--well)); }
  .modes button > :global(svg) { position: relative; }
  .modes button > svg { position: absolute; inset: 0; width: 100%; height: 100%; fill: none; stroke-width: 0.9; opacity: 0.4; mask-image: linear-gradient(110deg, transparent 23%, #0002 59%, #000 94%); }
  @media (max-width: 1160px) { .modes button { flex-direction: column; gap: 4px; height: 66px; font-size: 11px; } em { display: none; } }
</style>
