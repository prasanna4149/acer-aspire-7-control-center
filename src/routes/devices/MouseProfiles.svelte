<script lang="ts">
  import Save from '@lucide/svelte/icons/save';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Undo from '@lucide/svelte/icons/undo-2';
  import Card from '../../lib/components/Card.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import type { MouseSettings } from '../../lib/ipc';
  import { mouse } from '../../lib/stores/mouse.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  let { draft }: { draft: MouseSettings } = $props();
  const MOST = 10;
  const profiles = $derived(settings.config?.mouse_profiles ?? []);
  let name = $state('');
  const taken = $derived(profiles.some((p) => p.name.toLowerCase() === name.trim().toLowerCase()));
  let asking = $state.raw<{ kind: 'replace' | 'remove' | 'restore'; name: string } | null>(null);
  const idle = $derived(!mouse.working && mouse.status?.backup === true && !mouse.status.other_program);

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (taken || !name.trim()) return;
    await mouse.saveProfile(name.trim());
    name = '';
  }
  function agree() {
    const what = asking;
    asking = null;
    if (what?.kind === 'replace') void mouse.saveProfile(what.name);
    else if (what?.kind === 'remove') void mouse.removeProfile(what.name);
    else if (what) void mouse.restore();
  }
  // The stage in use is left out: the DPI button of the mouse changes it.
  const same = (a: MouseSettings, b: MouseSettings | null) => JSON.stringify({ ...a, stage: 0 }) === JSON.stringify({ ...b, stage: 0 });
</script>

<Notice />
<Card title={strings.mouseProfiles} aside={profiles.length ? strings.ofMost(profiles.length, MOST) : undefined}>
  <ul>
    {#each profiles as profile (profile.name)}
      {const on = $derived(same(profile.settings, mouse.saved))}
      <li class={{ on }}>
        {#if on}<i class="cut"></i>{/if}
        <div><b>{profile.name}</b>{#if on}<small>{strings.mouseProfileInUse}</small>{/if}</div>
        <button class="icon-btn" title={strings.replaceProfile} aria-label="{strings.replaceProfile}: {profile.name}" onclick={() => (asking = { kind: 'replace', name: profile.name })}><Save size={16} /></button>
        <button class="icon-btn" title={strings.remove} aria-label="{strings.remove}: {profile.name}" onclick={() => (asking = { kind: 'remove', name: profile.name })}><Trash size={16} /></button>
        <button class="btn" disabled={same(profile.settings, draft)} aria-label="{strings.useProfile} {profile.name}" onclick={() => mouse.change(profile.settings)}>{strings.useProfile}</button>
      </li>
    {/each}
  </ul>
  {#if profiles.length < MOST}
    <form onsubmit={save}>
      <input class="field" bind:value={name} maxlength="24" placeholder={strings.profileName} aria-label={strings.profileName} />
      <button class="btn" disabled={!name.trim() || taken}>{strings.saveProfile}</button>
    </form>
  {/if}
  <p>{taken && name ? strings.sameName : strings.mouseProfilesWhy}</p>
</Card>
<Card title={strings.safety}>
  <div class="row"><span>{strings.undoSave}<small>{strings.undoSaveWhy}</small></span><button class="btn" disabled={!idle || mouse.status?.undo === 'none'} onclick={() => mouse.undo()}><Undo size={16} />{strings.undo}</button></div>
  <div class="row"><span>{strings.restoreMouse}<small>{strings.restoreMouseWhy}</small></span><button class="btn" disabled={!idle} onclick={() => (asking = { kind: 'restore', name: '' })}>{strings.restore}</button></div>
</Card>
<Dialog open={!!asking} title={asking?.kind === 'replace' ? strings.replaceMouseProfile(asking.name) : asking?.kind === 'remove' ? strings.removeMouseProfile(asking.name) : strings.restoreMouse}
  yes={asking?.kind === 'replace' ? strings.replaceProfile : asking?.kind === 'remove' ? strings.remove : strings.restore} onyes={agree} onclose={() => (asking = null)}>
  {#if asking?.kind === 'restore'}<p>{strings.restoreMouseText}</p>{/if}
</Dialog>

<style>
  ul { margin: 6px -12px 0; list-style: none; }
  li { position: relative; display: flex; align-items: center; gap: 8px; min-height: 56px; padding: 0 12px 0 24px; border-radius: 12px; }
  li.on { background: color-mix(in srgb, var(--accent) 11%, transparent); }
  .cut { position: absolute; left: 9px; }
  li div { flex: 1; min-width: 0; }
  li b { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--font-title); }
  small { display: block; font-size: 12px; line-height: 1.4; color: var(--muted); }
  form { display: flex; gap: 8px; margin-top: 12px; }
  form .field { flex: 1; min-width: 0; }
  p { margin-top: 12px; font-size: 12px; color: var(--muted); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 60px; }
  .row + .row { border-top: 1px solid var(--line); }
</style>
