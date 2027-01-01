<script lang="ts">
  import { NEUTRAL_LOOK } from '../../lib/art/models/look';
  import { camera, drawScene } from '../../lib/art/models/scene';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Later from '../../lib/components/Later.svelte';
  import { theme } from '../../lib/stores/theme.svelte';
  import { strings } from '../../lib/strings';

  const pose = new Pose([0.035, 1.11]);
  const shape = { kind: 'keyboard', spread: 0, heat: null } as const;
</script>

<div class="top"><h2>{strings.keyboardBacklight}</h2><span>{strings.threeZones}</span></div>
<div class="stage desk">
  <Turntable label={strings.keyboardModel} {pose}
    draw={(ctx) => drawScene(ctx, camera(pose.shot, shape), { ...shape, look: NEUTRAL_LOOK, spin: { cpu: 0, gpu: 0 }, time: 0, lightTheme: theme.shown === 'light' })} />
</div>
<Later text={strings.lightLater} />

<style>
  .top { display: flex; align-items: center; justify-content: space-between; color: var(--muted); }
  h2 { font-size: 20px; color: var(--text); }
  .desk { height: clamp(300px, 60vh, 640px); border: 1px solid var(--line); border-radius: var(--round); }
</style>
