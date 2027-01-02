<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Save from '@lucide/svelte/icons/save';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Card from '../../lib/components/Card.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import * as ipc from '../../lib/ipc';
  import { summary } from '../../lib/profiles';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';
  import ProfileMore from './ProfileMore.svelte';
  import Rules from './Rules.svelte';

  const result = $derived(live.now?.profile_result);
  const labels = { Gpu: 'NVIDIA GPU', Refresh: 'Refresh rate', Power: 'Power mode', Boost: 'CPU boost' } as Record<string, string>;
  const MOST = 10;
  const profiles = $derived(settings.config?.profiles ?? []);
  let more = $state<string | null>(null);

  let name = $state('');
  let renaming = $state<string | null>(null);
  let newName = $state('');
  /** The profile to replace or delete, once that is confirmed. */
  let asking = $state.raw<{ kind: 'update' | 'delete'; name: string } | null>(null);

  function dismiss(id: number) {
    void controls.write('profiles', async () => {
      await ipc.dismissProfileResult(id);
      if (live.now?.profile_result?.id === id) live.now = { ...live.now, profile_result: null };
    });
  }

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

  /** Starts typing at once after a click on Rename. */
  const focus = (field: HTMLInputElement) => field.select();
</script>

{#if result}
  <section aria-live="polite" class="attempt">
    <Card title={result.name || (result.manual ? 'Profile' : 'Automatic rule')} aside={result.interrupted ? 'Interrupted' : result.running ? 'Applying' : 'Last attempt'}>
      {#each result.rows as row (row.part)}
        <div class="component">
          <b>{labels[row.part] ?? row.part}</b>
          <span class={{ problem: row.status === 'Failed' || row.status === 'Unknown' }}>{row.status}</span>
          <span>{row.detail}</span>
        </div>
      {/each}
      {#if result.interrupted}
        <p>Check the current settings before applying this profile again.
          {#if result.before_brightness != null}Previous brightness was {result.before_brightness}%.{/if}
          {#if result.before_hz != null}Previous refresh rate was {result.before_hz} Hz.{/if}
          {#if result.before_charge}Previous charging limit was {result.before_charge.on ? result.before_charge.stop + '%' : 'off'}.{/if}
        </p>
      {:else if result.retry}
        <button class="btn retry" disabled={controls.isBusy('mode') || live.watchOnly} onclick={() => result && controls.retryProfile(result.id)}>
          {result.rows.some((r) => r.status === 'Applied' || r.status === 'Verified' || r.status === 'Restored') ? 'Retry failed settings' : 'Retry profile'}
        </button>
      {/if}
      {#if !result.running}
        <button class="btn retry" onclick={() => result && dismiss(result.id)}>Dismiss report</button>
      {/if}
    </Card>
  </section>
{/if}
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
                <button class="icon-btn" title={strings.more} aria-label="{strings.more}: {profile.name}" onclick={() => (more = profile.name)}><Plus size={16} /></button>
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

  <Rules />
</div>
<Dialog open={!!asking} title={asking ? (asking.kind === 'update' ? strings.updateConfirm : strings.removeConfirm)(asking.name) : ''}
  yes={asking?.kind === 'update' ? strings.save : strings.remove} onyes={agree} onclose={() => (asking = null)} />
<ProfileMore name={more} close={() => (more = null)} />

<style>
  .attempt { margin-bottom: var(--gap); }
  .component { display: grid; grid-template-columns: 9rem 6rem 1fr; align-items: baseline; gap: 8px; padding: 7px 0; font-size: 13px; overflow-wrap: anywhere; }
  .component span:last-child { color: var(--sub); }
  .problem { color: var(--crit); }
  .retry { align-self: flex-start; margin-top: 10px; }
  @media (max-width: 680px) {
    .component { grid-template-columns: 1fr auto; }
    .component span:last-child { grid-column: 1 / -1; }
  }
  .cards { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--gap); }
  @media (max-width: 1360px) { .cards { grid-template-columns: minmax(0, 1fr); } }
  p { margin-top: auto; padding-top: 14px; font-size: 12px; color: var(--muted); }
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
</style>
