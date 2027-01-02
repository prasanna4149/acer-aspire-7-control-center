<script lang="ts">
  import { cubicInOut } from 'svelte/easing';
  import { Tween, prefersReducedMotion } from 'svelte/motion';
  import { untrack } from 'svelte';
  import { COLD, camera, drawScene } from '../art/models/scene';
  import { Pose } from '../art/pose.svelte';
  import Turntable from '../art/Turntable.svelte';
  import * as ipc from '../ipc';
  import { light } from '../stores/light.svelte';
  import { live } from '../stores/live.svelte';
  import { settings } from '../stores/settings.svelte';
  import { system } from '../stores/system';
  import { theme } from '../stores/theme.svelte';
  import { strings } from '../strings';
  import Dialog from './Dialog.svelte';

  const open = $derived(!!settings.config && !settings.config.welcome_seen);
  const done = () => open && void settings.set('welcome_seen', true);

  const pose = new Pose([0.47, 0.47]);
  const spread = new Tween(0, { easing: cubicInOut });
  $effect(() => {
    if (open) untrack(() => void spread.set(1, { delay: 250, duration: prefersReducedMotion.current ? 0 : 1100 }));
  });
  const shape = $derived({ kind: 'laptop', spread: spread.current } as const);
</script>

<Dialog {open} title={strings.welcomeTitle} yes={strings.welcomeStart} cancel={false} onyes={done} onclose={done}>
  {#if open}
    <div><Turntable label={strings.laptopModel} {pose}
      draw={(ctx) => drawScene(ctx, camera(pose.shot, shape), { ...COLD, ...shape, look: light.look, lightTheme: theme.shown === 'light' })} /></div>
  {/if}
  {#await system() then found}<p>{strings.welcomeFound(found.model, found.cpu.name.replace(/\((R|TM)\)/gi, ''))}</p>{/await}
  <p>{live.now?.old_app_notice ?? (live.now?.old_app_running ? strings.welcomeOldRuns : strings.welcomeOldClosed)}</p>
  <p>{strings.welcomeSafe}</p>
</Dialog>

<style>
  div { position: relative; height: 230px; margin: 0 -8px 8px; }
</style>
