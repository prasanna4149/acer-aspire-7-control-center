<script lang="ts">
  import Palette from '@lucide/svelte/icons/palette';
  import Card from '../../lib/components/Card.svelte';
  import Later from '../../lib/components/Later.svelte';
  import { MODES } from '../../lib/modes';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';

  const follows = $derived(theme.choice === 'windows');
</script>

<Card title={strings.appearance} Icon={Palette}>
  <div class="themes">
    {#each ['dark', 'light'] as const as id (id)}
      <button aria-pressed={theme.shown === id} onclick={() => theme.set(id)}><span class={['swatch', id]}><i></i><i></i><i></i><i></i></span>{strings[id]}</button>
    {/each}
  </div>
  <button class="switch" role="switch" aria-checked={follows} onclick={() => theme.set(follows ? theme.shown : 'windows')}>{strings.followWindows}<i></i></button>
  <div class="modes">
    <h3>{strings.modeColours}</h3>
    <p>{strings.modeColoursWhy}</p>
    <ul>{#each MODES as mode (mode.id)}<li><i style:background={mode.colour}></i>{mode.name}</li>{/each}</ul>
  </div>
</Card>
<Later text={strings.settingsLater} />

<style>
  .themes { display: grid; grid-template-columns: 1fr 1fr; gap: 15px; max-width: 760px; margin: 22px 0 14px; }
  .themes button { flex-direction: column; padding: 7px 7px 11px; border: 1px solid var(--line); border-radius: 10px; color: var(--sub); font-size: 12px; }
  .themes button[aria-pressed='true'] { border-color: var(--accent); color: var(--accent); }
  .swatch { --fill: #24262d; width: 100%; height: clamp(110px, 20vh, 220px); display: grid; grid-template: 1fr 1fr / 0.6fr 1.25fr 0.8fr; gap: 6px; padding: 9px; border-radius: 7px; background: #0c0d10; }
  .swatch.light { --fill: #fff; background: #e9eaec; }
  .swatch i { border-radius: 4px; background: var(--fill); }
  .swatch i:first-child { grid-row: span 2; }
  .swatch i:nth-child(2) { grid-column: span 2; background: linear-gradient(135deg, #1c1c20 25%, var(--accent) 170%); }
  .switch { justify-content: space-between; min-height: 52px; }
  .switch i { position: relative; width: 34px; height: 19px; border-radius: 19px; background: var(--rail); transition: background var(--t-fast); }
  .switch i::after { content: ''; position: absolute; left: 3px; top: 3px; width: 13px; height: 13px; border-radius: 50%; background: #fff; transition: translate var(--t-fast) var(--ease); }
  .switch[aria-checked='true'] i { background: var(--accent); }
  .switch[aria-checked='true'] i::after { translate: 15px; }
  .modes { padding-top: 18px; border-top: 1px solid var(--line); }
  h3 { font-size: 15px; }
  p { margin: 4px 0 16px; color: var(--muted); }
  ul { display: flex; flex-wrap: wrap; gap: 12px 32px; list-style: none; color: var(--sub); }
  li { display: flex; align-items: center; gap: 9px; }
  li i { width: 18px; height: 18px; border-radius: 50%; }
</style>
