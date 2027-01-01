<script lang="ts">
  import { live } from '../stores/live.svelte';
  import { strings } from '../strings';
  import { light } from '../stores/light.svelte';
  import { COLD, camera, drawScene, movingArea, type Layer } from './models/scene';
  import { Pose } from './pose.svelte';
  import { Spin } from './spin.svelte';
  import Turntable from './Turntable.svelte';

  const pose = new Pose([-0.28, 0.87]);
  const spin = new Spin();
  const shape = { kind: 'cooling', spread: 0, ...COLD, lightTheme: false } as const;
  const cam = $derived(camera(pose.shot, shape));
  const draw = (layer: Layer, turn = { cpu: 0, gpu: 0 }) => (ctx: CanvasRenderingContext2D) => drawScene(ctx, cam, { ...shape, look: light.look, spin: turn }, layer);
  const motion = $derived({
    area: movingArea(cam),
    draw: (ctx: CanvasRenderingContext2D) => draw('moving', { cpu: spin.cpu, gpu: spin.gpu })(ctx),
    tick: (ms: number) => spin.step(ms, live.now?.fans ?? null),
  });
</script>

<Turntable label={strings.coolingModel} {pose} draw={draw('still')} {motion} />
