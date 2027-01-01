<script lang="ts">
  import Meter from '../../lib/components/Meter.svelte';
  import { batteryState, gb } from '../../lib/format';
  import { controls } from '../../lib/stores/controls.svelte';
  import { light } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { view } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';

  /** Battery, memory, keyboard light and profile, each in one look. */
  const battery = $derived(live.now?.battery ?? null);
  const memory = $derived(live.now?.memory ?? null);
  const profiles = $derived(settings.config?.profiles ?? []);
  const inUse = $derived(profiles.find((p) => settings.inUse(p))?.name ?? '');
  const power = $derived(battery?.rate_mw ? ` · ${Math.abs(battery.rate_mw / 1000).toFixed(1)} W` : '');
  const level = $derived(light.now.brightness);
</script>

<section>
  <button onclick={() => view.open('battery')}>
    <span>{strings.titles.battery}</span>
    <strong>{battery ? battery.level_pct : strings.noData}{#if battery}<small>%</small>{/if}</strong>
    <div><Meter value={battery?.level_pct} tone={battery?.charging ? 'var(--ok)' : battery && battery.level_pct <= 20 ? 'var(--warn)' : 'var(--sub)'} height={8} /></div>
    <em>{battery ? batteryState(battery) + power : ''}</em>
  </button>
  <button onclick={() => view.inspect('memory')}>
    <span>{strings.memory}</span>
    <strong>{memory ? gb(memory.used_mb) : strings.noData}{#if memory}<small>GB</small>{/if}</strong>
    <div><Meter value={memory && (memory.used_mb / memory.total_mb) * 100} tone="var(--sub)" height={8} /></div>
    <em>{memory ? strings.ofMemory(gb(memory.total_mb)) : ''}</em>
  </button>
  <button onclick={() => view.open('lighting')}>
    <span>{strings.titles.lighting}</span>
    <strong class="word">{light.now.colour ? strings.colourNames[light.now.colour] : strings.lightNotSet}</strong>
    <div class={{ zones: true, off: level === 0 }}>{#each light.look.zones as zone, i (i)}<i style:background={light.now.zones ? zone : 'var(--rail)'}></i>{/each}</div>
    <em>{level === null ? '' : level ? strings.levelOf(level) : strings.lightOff}</em>
  </button>
  <div class="profile">
    <span>{strings.profile}</span>
    {#if profiles.length}
      <select aria-label={strings.profile} value={inUse} onchange={(e) => {
        const profile = profiles.find((p) => p.name === e.currentTarget.value);
        // The list follows what is in use, also after Cancel or a failure.
        e.currentTarget.value = inUse;
        if (profile) void controls.applyProfile(profile);
      }}>
        <option value="" disabled hidden>{strings.chooseProfile}</option>
        {#each profiles as profile (profile.name)}<option>{profile.name}</option>{/each}
      </select>
      <em>{inUse ? strings.selected : strings.ofMost(profiles.length, 10)}</em>
    {:else}<button class="btn" onclick={() => view.open('modes')}>{strings.makeProfile}</button>{/if}
  </div>
</section>

<style>
  section { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 8px; }
  section > * { display: flex; flex-direction: column; align-items: stretch; justify-content: flex-start; gap: 8px; min-width: 0; padding: 16px; border-radius: var(--round); background: var(--panel); box-shadow: var(--lift); text-align: left; }
  section > button:hover { background: var(--raised); }
  span { font-size: 12px; line-height: 1.2; color: var(--sub); white-space: nowrap; }
  strong { min-height: 28px; font: 600 28px/1 var(--font-num); font-variant-numeric: tabular-nums; white-space: nowrap; }
  strong small { margin-left: 4px; font-size: 14px; color: var(--muted); }
  em { overflow: hidden; font-style: normal; font-size: 12px; line-height: 1.3; color: var(--muted); font-variant-numeric: tabular-nums; text-overflow: ellipsis; white-space: nowrap; }
  .word { overflow: hidden; font-size: 24px; line-height: 28px; text-overflow: ellipsis; }
  .zones { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; height: 8px; }
  .zones i { transform: skewX(-18deg); border-radius: 1px; }
  .zones.off { opacity: 0.25; }
  select, .btn { min-width: 0; width: 100%; height: 40px; min-height: 40px; margin: auto 0; font-weight: 700; }
  .btn { padding: 0 8px; font-weight: 400; }
  @media (max-width: 1160px) { section > * { padding: 12px; } }
  /* Short windows: name and value side by side, without the rest. */
  @media (max-height: 800px) {
    section > * { flex-direction: row; align-items: center; justify-content: space-between; height: 52px; padding: 0 16px; }
    strong, .word { min-height: 0; font-size: 20px; }
    section > * > div, em { display: none; }
    .profile span { display: none; }
    .profile { padding: 6px; }
  }
  @media (max-height: 800px) and (max-width: 1160px) { section > button { padding: 0 12px; } .word { font-size: 16px; } }
</style>
