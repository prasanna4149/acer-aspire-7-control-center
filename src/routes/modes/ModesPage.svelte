<script lang="ts">
  import Monitor from '@lucide/svelte/icons/monitor';
  import Waves from '../../lib/art/Waves.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Later from '../../lib/components/Later.svelte';
  import Rows from '../../lib/components/Rows.svelte';
  import { MODES } from '../../lib/modes';
  import { system } from '../../lib/stores/system';
  import { strings } from '../../lib/strings';
</script>

<div class="top"><h2>{strings.profiles}</h2><span>{strings.cycleModes} <kbd>Fn</kbd> + <kbd>3</kbd></span></div>
<div class="grid">
  {#each MODES as { id, name, Icon, colour, text, speed, noise, nvidia }, i (id)}
    <article>
      <div class="tint" style:color={colour}><Icon size={25} strokeWidth={1.7} /><div class="art"><Waves bend={i} /></div></div>
      <h2>{name}</h2>
      <p>{text}</p>
      <Rows rows={[[strings.speed, speed], [strings.noise, noise], [strings.nvidia, nvidia ? strings.on : strings.off]]} />
    </article>
  {/each}
</div>
<Later text={strings.modesLater} />
{#await system() then { display }}
  {#if display}
    <Card title={strings.display} Icon={Monitor} aside="{display.width} × {display.height}, {display.refresh_hz} Hz">
      <p class="note">{strings.maximum} {display.max_refresh_hz} Hz</p>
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
  .note { margin-top: 10px; color: var(--muted); }
  @media (max-width: 1160px) { .grid { grid-template-columns: 1fr 1fr; } }
</style>
