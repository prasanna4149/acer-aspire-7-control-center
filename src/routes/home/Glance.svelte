<script lang="ts">
  import { PART_INFO } from '../../lib/components/pages';
  import Bookmark from '@lucide/svelte/icons/bookmark';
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
    <span><PART_INFO.battery.Icon size={16} strokeWidth={1.75} />{strings.titles.battery}</span>
    <strong>{battery ? battery.level_pct : strings.noData}{#if battery}<small>%</small>{/if}</strong>
    <div><Meter value={battery?.level_pct} tone={battery?.charging ? 'var(--ok)' : battery && battery.level_pct <= 20 ? 'var(--warn)' : 'var(--accent)'} height={8} /></div>
    <em>{battery ? batteryState(battery) + power : ''}</em>
  </button>
  <button onclick={() => view.inspect('memory')}>
    <span><PART_INFO.memory.Icon size={16} strokeWidth={1.75} />{strings.memory}</span>
    <strong>{memory ? gb(memory.used_mb) : strings.noData}{#if memory}<small>GB</small>{/if}</strong>
    <div><Meter value={memory && (memory.used_mb / memory.total_mb) * 100} height={8} /></div>
    <em>{memory ? strings.ofMemory(gb(memory.total_mb)) : ''}</em>
  </button>
  <button onclick={() => view.open('lighting')}>
    <span><PART_INFO.lighting.Icon size={16} strokeWidth={1.75} />{strings.titles.lighting}</span>
    <strong class="word">{light.now.colour ? strings.colourNames[light.now.colour] : strings.lightNotSet}</strong>
    <div class={{ zones: true, off: level === 0 }}>{#each light.look.zones as zone, i (i)}<i style:background={light.now.zones ? zone : 'var(--rail)'}></i>{/each}</div>
    <em>{level === null ? '' : level ? strings.levelOf(level) : strings.lightOff}</em>
  </button>
  <div class="profile">
    <span><Bookmark size={16} strokeWidth={1.75} />{strings.profile}</span>
    {#if profiles.length}
      <select aria-label={strings.profile} disabled={live.watchOnly} value={inUse} onchange={(e) => {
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
  /* One card in four parts, so it stays quiet under the power modes. */
  section { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); overflow: hidden; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  section > * { position: relative; display: grid; grid-template: auto 28px 8px / auto minmax(0, 1fr); align-items: end; justify-content: stretch; gap: 8px 12px; min-width: 0; padding: 14px 20px 18px; text-align: left; }
  section > button:active { transform: none; }
  section > button:hover { background: color-mix(in srgb, var(--text) 4%, transparent); }
  section > :focus-visible { outline-offset: -4px; border-radius: var(--round); }
  section > * + *::before { content: ''; position: absolute; inset: 20% auto 20% 0; width: 1px; background: var(--line); }
  span { grid-column: span 2; display: flex; align-items: center; gap: 8px; font-size: 12px; line-height: 1.3; color: var(--sub); white-space: nowrap; }
  span :global(svg) { color: var(--accent); }
  strong { font: 600 28px/1 var(--font-num); font-variant-numeric: tabular-nums; white-space: nowrap; }
  strong small { margin-left: 4px; font-size: 14px; color: var(--muted); }
  em { grid-area: 2 / 2; overflow: hidden; padding-bottom: 2px; font-style: normal; font-size: 12px; line-height: 1.3; color: var(--muted); font-variant-numeric: tabular-nums; text-align: right; text-overflow: ellipsis; white-space: nowrap; }
  section > button > div { grid-area: 3 / 1 / auto / span 2; }
  .zones { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; height: 8px; }
  .zones i { transform: skewX(-18deg); border-radius: 1px; }
  .zones.off { opacity: 0.25; }
  .profile select, .btn { grid-area: 2 / 1 / span 2 / span 2; align-self: center; width: 100%; min-width: 0; height: 40px; min-height: 40px; }
  .profile em { grid-area: 1 / 2; }
  .profile span { grid-column: 1; }
  .btn { padding: 0 8px; }
  @media (max-width: 1160px) { section > * { padding: 12px 14px 14px; } em { font-size: 12px; } }
  /* Short windows: name and value side by side, without the rest. */
  @media (max-height: 760px) {
    section > * { display: flex; align-items: center; justify-content: space-between; gap: 8px; height: 52px; padding: 0 16px; }
    strong { font-size: 20px; }
    section > button > div, em, .profile span { display: none; }
    .profile { padding: 0 8px; }
  }
  @media (max-height: 760px) and (max-width: 1160px) { section > button { padding: 0 12px; } .word { font-size: 16px; } }
</style>
