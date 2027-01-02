<script lang="ts">
  import Pencil from '@lucide/svelte/icons/pencil';
  import Save from '@lucide/svelte/icons/save';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Card from '../../lib/components/Card.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Rules } from '../../lib/ipc';
  import { summary } from '../../lib/profiles';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const MOST = 10;
  const profiles = $derived(settings.config?.profiles ?? []);
  const rules = $derived(settings.config?.rules);
  const ruled = $derived(profiles.filter((p) => rules && [rules.charger, rules.battery, rules.low].includes(p.name)));
  const asks = $derived(ruled.some((p) => p.power_mode === 'power-saving'));

  let name = $state('');
  let renaming = $state<string | null>(null);
  let newName = $state('');
  /** The profile to replace or delete, once that is confirmed. */
  let asking = $state.raw<{ kind: 'update' | 'delete'; name: string } | null>(null);

  async function save(event: SubmitEvent) {
    event.preventDefault();
    await settings.write('profiles', async () => {
      await ipc.saveProfile(name);
      name = '';
    });
  }

  async function rename(event: SubmitEvent) {
    event.preventDefault();
    const from = renaming;
    if (!from) return;
    await settings.write('profiles', async () => {
      await ipc.renameProfile(from, newName);
      renaming = null;
    });
  }

  function agree() {
    if (!asking) return;
    const { kind, name } = asking;
    asking = null;
    void settings.write('profiles', () => (kind === 'update' ? ipc.updateProfile(name) : ipc.deleteProfile(name)));
  }

  function change(part: Partial<Rules>) {
    if (rules) void settings.write('profiles', () => ipc.setRules({ ...rules, ...part }));
  }

  function level(field: HTMLInputElement) {
    const wanted = field.valueAsNumber;
    const low_pct = Number.isFinite(wanted) ? Math.round(Math.max(10, Math.min(50, wanted))) : rules!.low_pct;
    field.value = String(low_pct);
    change({ low_pct });
  }

  /** Starts typing at once after a click on Rename. */
  const focus = (field: HTMLInputElement) => field.select();
</script>

<div class="cards">
  <Card title={strings.myProfiles} aside={profiles.length ? strings.ofMost(profiles.length, MOST) : undefined}>
    {#if profiles.length}
      <ul>
        {#each profiles as profile (profile.name)}
          {const on = $derived(settings.inUse(profile))}
          <li class={{ on }}>
            {#if renaming === profile.name}
              <form onsubmit={rename}>
                <input class="field" bind:value={newName} maxlength="24" aria-label={strings.profileName} {@attach focus} onkeydown={(e) => e.key === 'Escape' && (renaming = null)} />
                <button class="btn primary">{strings.save}</button>
                <button class="btn" type="button" onclick={() => (renaming = null)}>{strings.cancel}</button>
              </form>
            {:else}
              {#if on}<span class="cut"></span>{/if}
              <div><b>{profile.name}</b><small>{summary(profile)}</small></div>
              <span class="tools">
                <button class="icon-btn" title={strings.updateProfile} aria-label="{strings.updateProfile}: {profile.name}" onclick={() => (asking = { kind: 'update', name: profile.name })}><Save size={16} /></button>
                <button class="icon-btn" title={strings.rename} aria-label="{strings.rename}: {profile.name}" onclick={() => { newName = profile.name; renaming = profile.name; }}><Pencil size={16} /></button>
                <button class="icon-btn" title={strings.remove} aria-label="{strings.remove}: {profile.name}" onclick={() => (asking = { kind: 'delete', name: profile.name })}><Trash size={16} /></button>
              </span>
              <button class={['btn', 'use', { on }]} aria-label={strings.applyProfile(profile.name)} aria-pressed={on} disabled={live.watchOnly} onclick={() => controls.applyProfile(profile)}>{on ? strings.selected : strings.apply}</button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if profiles.length < MOST}
      <form class="new" onsubmit={save}>
        <input class="field" bind:value={name} maxlength="24" placeholder={strings.profileName} aria-label={strings.profileName} />
        <button class="btn" disabled={!name.trim()}>{strings.saveCurrent}</button>
      </form>
    {/if}
    <p>{strings.profilesWhy}</p>
  </Card>

  <Card title={strings.rules}>
    {#if rules && profiles.length}
      {#each [['charger', strings.rulePlugged], ['battery', strings.ruleBattery], ['low', strings.ruleLow]] as const as [source, label] (source)}
        <div class="rule">
          <span>{label}{#if source === 'low'}<input class="field" type="number" min="10" max="50" aria-label={strings.ruleLevel} value={rules.low_pct} onchange={(e) => level(e.currentTarget)} />%{/if}</span>
          <select aria-label={label} value={rules[source] ?? ''} onchange={(e) => change({ [source]: e.currentTarget.value || null })}>
            <option value="">{strings.ruleNothing}</option>
            {#each profiles as profile (profile.name)}<option>{profile.name}</option>{/each}
          </select>
        </div>
      {/each}
    {/if}
    <div class="rule"><Toggle label={strings.matchCharger} hint={controls.matchCharger && ruled.some((p) => p.refresh_hz) ? strings.ruleScreen : strings.matchChargerWhy} on={controls.matchCharger} set={(on) => controls.setMatchCharger(on)} /></div>
    {#if asks}<p class="warn">{strings.ruleAsks}</p>{/if}
    <p>{profiles.length ? strings.rulesWhy : strings.rulesEmpty}</p>
  </Card>
</div>
<Dialog open={!!asking} title={asking ? (asking.kind === 'update' ? strings.updateConfirm : strings.removeConfirm)(asking.name) : ''}
  yes={asking?.kind === 'update' ? strings.save : strings.remove} onyes={agree} onclose={() => (asking = null)} />

<style>
  .cards { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(330px, 1fr); gap: var(--gap); }
  p { margin-top: auto; padding-top: 14px; font-size: 12px; color: var(--muted); }
  .warn { color: var(--warn); }
  ul { margin: 6px -12px 0; list-style: none; }
  li { position: relative; display: flex; align-items: center; gap: 8px; min-height: 56px; padding: 0 12px 0 24px; border-radius: 12px; transition: background var(--t-fast); }
  li:hover { background: color-mix(in srgb, var(--text) 4%, transparent); }
  li.on { background: color-mix(in srgb, var(--accent) 11%, transparent); }
  .cut { position: absolute; left: 9px; }
  li div { flex: 1; display: flex; flex-direction: column; min-width: 0; }
  b { font-family: var(--font-title); }
  b, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { font-size: 12px; color: var(--muted); }
  /* Quiet until the row is pointed at or reached with the keyboard. */
  .tools { display: flex; opacity: 0; transition: opacity var(--t-fast); }
  li:hover .tools, li:focus-within .tools { opacity: 1; }
  .use { min-height: 36px; min-width: 76px; }
  .use.on { background: none; color: color-mix(in srgb, var(--accent) 78%, var(--text)); font-weight: 700; }
  form { flex: 1; display: flex; gap: 8px; }
  .new { flex: none; margin-top: 12px; }
  form .field { flex: 1; min-width: 0; max-width: 320px; }
  .rule { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 56px; }
  .rule + .rule { border-top: 1px solid var(--line); }
  .rule span { display: flex; align-items: center; gap: 8px; white-space: nowrap; }
  .rule .field { width: 62px; }
  select { flex: 0 1 220px; width: 46%; min-width: 90px; }
</style>
