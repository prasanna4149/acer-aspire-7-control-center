<script lang="ts">
  import Monitor from '@lucide/svelte/icons/monitor';
  import Waves from '../../lib/art/Waves.svelte';
  import Card from '../../lib/components/Card.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import Rows from '../../lib/components/Rows.svelte';
  import { MODES } from '../../lib/modes';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { system } from '../../lib/stores/system';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';
  import Profiles from './Profiles.svelte';

  const ruled = $derived.by(() => {
    const { rules, profiles } = settings.config ?? {};
    return !!profiles?.some((p) => p.refresh_hz && rules && [rules.charger, rules.battery, rules.low].includes(p.name));
  });
</script>

<PageHead title={strings.titles.modes} />
<div class="top"><h2>{strings.powerModes}</h2><span>{strings.cycleModes} <kbd>Fn</kbd> + <kbd>3</kbd></span></div>
<div class="grid">
  {#each MODES as { id, name, Icon, colour, text, speed, noise, nvidia }, i (id)}
    <article class={{ on: controls.powerMode === id }}>
      <div class="tint" style:color={colour}><Icon size={25} strokeWidth={1.7} /><div class="art"><Waves bend={i} /></div></div>
      <h2>{name}</h2>
      <p>{text}</p>
      <Rows rows={[[strings.speed, speed], [strings.noise, noise], [strings.nvidia, nvidia ? strings.on : strings.off]]} />
      <button class={['btn', { primary: controls.powerMode === id }]} aria-pressed={controls.powerMode === id} onclick={() => controls.setPowerMode(id)}>
        {controls.powerMode === id ? strings.selected : strings.select}
      </button>
    </article>
  {/each}
</div>
<Notice />
<Profiles />
{#await system() then { display }}
  {#if display}
    {const hz = $derived(live.now?.refresh_hz ?? display.refresh_hz)}
    <Card title={strings.display} Icon={Monitor} aside="{display.width} × {display.height}, {strings.hz(hz)}">
      <div class="display">
        <div class="segment" role="group" aria-label={strings.refreshRate}>
          {#each display.rates as rate (rate)}
            <button aria-pressed={hz === rate} onclick={() => controls.setRefreshRate(rate)}>{strings.hz(rate)}</button>
          {/each}
        </div>
        <button class="switch" role="switch" aria-checked={controls.matchCharger} onclick={() => controls.setMatchCharger(!controls.matchCharger)}>{strings.matchCharger}<i></i></button>
        {#if ruled && controls.matchCharger}<p>{strings.ruleScreen}</p>{/if}
      </div>
    </Card>
  {/if}
{:catch}<p>{strings.systemFailed}</p>{/await}

<style>
  .top { display: flex; align-items: center; justify-content: space-between; color: var(--muted); }
  .top h2 { font-size: 20px; color: var(--text); }
  .grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--gap); }
  article { display: flex; flex-direction: column; padding: var(--pad); overflow: hidden; border: 1px solid var(--line); border-radius: var(--round); background: linear-gradient(155deg, color-mix(in srgb, var(--text) 2%, transparent), transparent 50%), var(--panel); box-shadow: inset 0 1px var(--shine); }
  .art { width: calc(100% + 60px); height: clamp(85px, 15vh, 170px); margin: 15px -30px; }
  article h2 { font-size: clamp(17px, 1.3vw, 21px); }
  article p { flex: 1; margin: 7px 0 18px; color: var(--muted); }
  article.on { border-color: var(--accent); }
  article .btn { margin-top: 14px; }
  .display { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 32px; margin-top: 12px; }
  .display p { font-size: 12px; color: var(--muted); }
  .switch { gap: 16px; min-height: 38px; }
  @media (max-width: 1160px) { .grid { grid-template-columns: 1fr 1fr; } }
</style>
