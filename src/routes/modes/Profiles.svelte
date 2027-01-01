<script lang="ts">
  import Bookmark from '@lucide/svelte/icons/bookmark';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Save from '@lucide/svelte/icons/save';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Zap from '@lucide/svelte/icons/zap';
  import Card from '../../lib/components/Card.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Rules } from '../../lib/ipc';
  import { summary } from '../../lib/profiles';
  import { controls } from '../../lib/stores/controls.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const MOST = 10;
  const profiles = $derived(settings.config?.profiles ?? []);
  const rules = $derived(settings.config?.rules);
  const asks = $derived(profiles.some((p) => p.power_mode === 'power-saving' && rules && [rules.charger, rules.battery, rules.low].includes(p.name)));

  let name = $state('');
  let renaming = $state<string | null>(null);
  let newName = $state('');

  async function save(event: SubmitEvent) {
    event.preventDefault();
    await settings.write(async () => {
      await ipc.saveProfile(name);
      name = '';
    });
  }

  async function rename(event: SubmitEvent) {
    event.preventDefault();
    const from = renaming;
    if (!from) return;
    await settings.write(async () => {
      await ipc.renameProfile(from, newName);
      renaming = null;
    });
  }

  function change(part: Partial<Rules>) {
    if (rules) void settings.write(() => ipc.setRules({ ...rules, ...part }));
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
  <Card title={strings.myProfiles} Icon={Bookmark} aside={profiles.length ? strings.ofMost(profiles.length, MOST) : undefined}>
    <p>{strings.profilesWhy}</p>
    {#if profiles.length}
      <ul>
        {#each profiles as profile (profile.name)}
          {const on = $derived(settings.inUse(profile))}
          <li>
            {#if renaming === profile.name}
              <form onsubmit={rename}>
                <input bind:value={newName} maxlength="24" aria-label={strings.profileName} {@attach focus} onkeydown={(e) => e.key === 'Escape' && (renaming = null)} />
                <button class="btn primary">{strings.save}</button>
                <button class="btn" type="button" onclick={() => (renaming = null)}>{strings.cancel}</button>
              </form>
            {:else}
              <div><b>{profile.name}</b><small>{summary(profile)}</small></div>
              <button class={['btn', { primary: on }]} aria-label={strings.applyProfile(profile.name)} aria-pressed={on} onclick={() => controls.applyProfile(profile)}>{on ? strings.selected : strings.apply}</button>
              <button class="icon-btn" title={strings.updateProfile} aria-label="{strings.updateProfile}: {profile.name}" onclick={() => confirm(strings.updateConfirm(profile.name)) && settings.write(() => ipc.updateProfile(profile.name))}><Save size={16} /></button>
              <button class="icon-btn" title={strings.rename} aria-label="{strings.rename}: {profile.name}" onclick={() => { newName = profile.name; renaming = profile.name; }}><Pencil size={16} /></button>
              <button class="icon-btn" title={strings.remove} aria-label="{strings.remove}: {profile.name}" onclick={() => confirm(strings.removeConfirm(profile.name)) && settings.write(() => ipc.deleteProfile(profile.name))}><Trash size={16} /></button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if profiles.length < MOST}
      <form class="new" onsubmit={save}>
        <input bind:value={name} maxlength="24" placeholder={strings.profileName} aria-label={strings.profileName} />
        <button class="btn" disabled={!name.trim()}>{strings.saveCurrent}</button>
      </form>
    {/if}
  </Card>

  <Card title={strings.rules} Icon={Zap}>
    <p>{profiles.length ? strings.rulesWhy : strings.rulesEmpty}</p>
    {#if rules && profiles.length}
      {#each [['charger', strings.rulePlugged], ['battery', strings.ruleBattery], ['low', strings.ruleLow]] as const as [source, label] (source)}
        <div class="rule">
          <span>{label}{#if source === 'low'}<input type="number" min="10" max="50" aria-label={strings.ruleLevel} value={rules.low_pct} onchange={(e) => level(e.currentTarget)} />%{/if}</span>
          <select aria-label={label} value={rules[source] ?? ''} onchange={(e) => change({ [source]: e.currentTarget.value || null })}>
            <option value="">{strings.ruleNothing}</option>
            {#each profiles as profile (profile.name)}<option>{profile.name}</option>{/each}
          </select>
        </div>
      {/each}
      {#if asks}<p class="warn">{strings.ruleAsks}</p>{/if}
    {/if}
  </Card>
</div>

<style>
  .cards { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(330px, 1fr); gap: var(--gap); }
  p { margin-top: 6px; font-size: 12.5px; color: var(--muted); }
  .warn { color: var(--warn); }
  ul { margin-top: 10px; list-style: none; }
  li { display: flex; align-items: center; gap: 8px; min-height: 56px; }
  li + li { border-top: 1px solid var(--line); }
  li div { flex: 1; display: flex; flex-direction: column; min-width: 0; }
  b, small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { font-size: 12px; color: var(--muted); }
  form { flex: 1; display: flex; gap: 10px; }
  .new { flex: none; margin-top: 14px; }
  input, select { height: 37px; padding: 0 11px; border: 1px solid var(--line); border-radius: 9px; background: var(--well); color: var(--text); font: inherit; }
  form input { flex: 1; min-width: 0; max-width: 300px; }
  .btn:disabled { opacity: 0.45; }
  .rule { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 52px; }
  .rule + .rule { border-top: 1px solid var(--line); }
  .rule span { display: flex; align-items: center; gap: 8px; white-space: nowrap; }
  .rule input { width: 62px; }
  select { flex: 0 1 220px; width: 46%; min-width: 90px; }
</style>
