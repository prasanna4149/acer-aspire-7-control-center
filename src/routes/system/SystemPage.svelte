<script lang="ts">
  import Box from '@lucide/svelte/icons/box';
  import Copy from '@lucide/svelte/icons/copy';
  import Card from '../../lib/components/Card.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import { batteryHealth, chipName, gpuRest, wh } from '../../lib/format';
  import type { System } from '../../lib/ipc';
  import { live } from '../../lib/stores/live.svelte';
  import { isNvidia, memoryGb, system } from '../../lib/stores/system';
  import { view } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';
  import ChipArt from './ChipArt.svelte';
  import PartArt from './PartArt.svelte';
  import WaveArt from './WaveArt.svelte';
  import { describe, makerName } from './describe';

  let copyText = $state<string>(strings.copyDetails);

  const now = $derived(live.now);
  const battery = $derived(now?.battery ?? null);
  const health = $derived(batteryHealth(battery));

  const nvidia = (s: System) => s.graphics.find(isNvidia);
  const other = (s: System) => s.graphics.find((g) => !isNvidia(g));
  const largest = (s: System) => Math.max(...s.memory.sticks.map((m) => m.size_gb));
  const degrees = (t: number | null | undefined) => (t == null ? undefined : `${t} °C`);

  async function copy(s: System) {
    try {
      await navigator.clipboard.writeText(describe(s, battery));
      copyText = strings.copied;
    } catch {
      copyText = strings.copyFailed;
    }
    setTimeout(() => (copyText = strings.copyDetails), 2000);
  }
</script>

<PageHead title={strings.titles.system} />
{#await system() then s}
  <div class="top">
    <div><h2>{s.maker} {s.model}</h2><p>{s.windows} · BIOS {s.bios}</p></div>
    <button class="btn" onclick={() => view.open('home')}><Box size={16} strokeWidth={1.75} />{strings.insideView}</button>
    <button class="btn copy" onclick={() => copy(s)}><Copy size={16} strokeWidth={1.75} /><span role="status">{copyText}</span></button>
  </div>

  <div class="grid three">
    <Card title={strings.processor} dot="cpu" aside={degrees(now?.fans?.cpu.temp_c)}>
      <h2>{chipName(s.cpu.name)}</h2>
      <p>{strings.coresAndThreads(s.cpu.cores.reduce((a, b) => a + b, 0), s.cpu.threads)}</p>
      <ChipArt kind="cpu" cores={s.cpu.cores} />
    </Card>
    <Card title={strings.graphics} dot="gpu" aside={gpuRest(now?.gpu) ?? degrees(now?.fans?.gpu.temp_c)}>
      <h2>{chipName(nvidia(s)?.name ?? '') || strings.noData}</h2>
      <p>{other(s) ? strings.alsoHas(other(s)!.name.replace(/\((R|TM)\)/gi, '')) : ''}</p>
      <ChipArt kind="gpu" />
    </Card>
    <Card title={strings.memory} dot="none" aside={s.memory.sticks[0] && strings.speedMts(s.memory.sticks[0].speed_mts)}>
      <h2>{memoryGb(s)} GB {s.memory.sticks[0]?.kind ?? ''}</h2>
      <p>{strings.slots(s.memory.sticks.length, s.memory.slots, s.memory.max_gb)}</p>
      <div class="sticks">
        {#each s.memory.sticks as stick, i (i)}
          <div class="stick"><span>{makerName(stick.maker)}<small>{stick.part}</small></span><b>{stick.size_gb} GB</b></div>
          <div class="chips">{#each { length: 8 }, n (n)}<i class={{ on: n < Math.ceil((stick.size_gb / largest(s)) * 8) }}></i>{/each}</div>
        {/each}
      </div>
    </Card>
  </div>

  <div class="grid four">
    <Card title={strings.display} dot="none">
      <h2>{s.display ? `${s.display.refresh_hz} Hz` : strings.noData}</h2>
      {#if s.display}
        <p>{s.display.width} × {s.display.height}</p>
        <WaveArt fast={s.display.refresh_hz} slow={60} />
      {/if}
    </Card>
    {#each s.drives as drive, i (i)}
      <Card title={strings.drive(i + 1)} dot="none">
        {#snippet aside()}{#if drive.health}<em class={drive.health.healthy ? 'ok' : 'crit'}>{drive.health.healthy ? strings.healthy : strings.needsAttention}</em>{/if}{/snippet}
        <h2>{drive.size_gb} GB</h2>
        <p class="cut" title={drive.name}>{drive.name}</p>
        <PartArt tint={i % 2 ? 'green' : 'blue'} />
        <footer>{#if drive.health}<span>{drive.health.temp_c} °C</span><span>{strings.wear(drive.health.wear_pct)}</span>{:else}{strings.noData}{/if}</footer>
      </Card>
    {/each}
    <Card title={strings.titles.battery} dot="none">
      <h2>{battery?.full_mwh ? `${wh(battery.full_mwh)} Wh` : strings.noData}</h2>
      <p>{battery?.voltage_mv ? `${(battery.voltage_mv / 1000).toFixed(1)} V` : ''}</p>
      <PartArt fill={(health ?? 0) / 100} />
      <footer><span>{battery?.design_mwh ? `${wh(battery.design_mwh)} Wh ${strings.whenNew.toLowerCase()}` : strings.noData}</span><span>{health === null ? '' : `${health}% ${strings.health.toLowerCase()}`}</span></footer>
    </Card>
  </div>
{:catch}
  <p>{strings.systemFailed}</p>
{/await}

<style>
  .top { display: flex; align-items: center; gap: 10px; }
  .top div { margin-right: auto; }
  .top h2 { font-size: 23px; }
  .copy { min-width: 134px; }
  p { color: var(--muted); }
  .grid { display: grid; gap: var(--gap); }
  .three { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .four { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .grid h2 { margin: 10px 0 3px; font-size: clamp(20px, 1.6vw, 26px); white-space: nowrap; }
  .cut { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sticks { display: grid; gap: 7px; margin: auto 0; padding-top: 14px; }
  .stick { display: flex; justify-content: space-between; color: var(--sub); }
  .stick small { margin-left: 8px; font-size: 11.5px; color: var(--muted); }
  .stick b { color: var(--text); }
  .chips { display: flex; gap: 3px; margin-bottom: 8px; padding: 8px; border-radius: 5px; border-bottom: 3px solid var(--art-copper); background: var(--art-ram); }
  .chips i { flex: 1; height: 20px; border-radius: 2px; background: var(--art-hole); opacity: 0.44; }
  .chips .on { opacity: 1; }
  em { font-style: normal; font-size: 12px; }
  .ok { color: var(--ok); }
  .crit { color: var(--crit); }
  footer { display: flex; justify-content: space-between; font-size: 12px; color: var(--sub); font-variant-numeric: tabular-nums; }
</style>
