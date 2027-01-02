<script lang="ts">
  import Dialog from '../../lib/components/Dialog.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Extra } from '../../lib/ipc';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  /** The parts that are only in a profile when they are added here. */
  let { name, close }: { name: string | null; close: () => void } = $props();
  const profile = $derived(settings.config?.profiles.find((p) => p.name === name));
  const mice = $derived(settings.config?.mouse_profiles ?? []);
  const set = (part: Extra, on: boolean) => {
    if (name) void settings.write('profiles', () => ipc.setProfilePart(name, part, on));
  };
</script>

<Dialog open={!!profile} title={strings.alsoIn(name ?? '')} yes={strings.done} onyes={close} onclose={close} cancel={false}>
  {#if profile}
    <p>{strings.alsoWhy}</p>
    <Toggle label={strings.screenBrightness} hint={profile.screen_pct == null ? undefined : `${profile.screen_pct}%`} on={profile.screen_pct != null} set={(on) => set('screen', on)} />
    <Toggle label={strings.boost} on={!!profile.boost} set={(on) => set('boost', on)} />
    <Toggle label={strings.chargeLimitNow} hint={profile.charge ? strings.chargeTo(profile.charge.on ? profile.charge.stop : 100) : undefined} on={!!profile.charge} set={(on) => set('charge', on)} />
    {#if mice.length}
      <select aria-label={strings.mouseProfiles} value={profile.mouse ?? ''} onchange={(e) => { const mouse = e.currentTarget.value || null; if (name) void settings.write('profiles', () => ipc.setProfileMouse(name, mouse)); }}>
        <option value="">{strings.mouseLeave}</option>
        {#each mice as mouse (mouse.name)}<option>{mouse.name}</option>{/each}
      </select>
    {/if}
  {/if}
</Dialog>
