<script lang="ts">
  import Keyboard from '@lucide/svelte/icons/keyboard';
  import Mouse from '@lucide/svelte/icons/mouse';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import { drawDevice } from '../../lib/art/models/devices';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Card from '../../lib/components/Card.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Facts from '../../lib/components/Facts.svelte';
  import Later from '../../lib/components/Later.svelte';
  import { strings } from '../../lib/strings';

  // Facts from docs/devices/external-mouse-and-keyboard.md
  const devices = [
    {
      kind: 'mouse', name: strings.mouse, Icon: Mouse, label: strings.mouseModel, pose: new Pose([-0.44, 0.91]),
      facts: [[strings.sensor, strings.optical], [strings.buttons, '8'], [strings.maxDpi, '12,800'], [strings.polling, '1000 Hz']],
    },
    {
      kind: 'keyboard', name: strings.miniKeyboard, Icon: Keyboard, label: strings.miniKeyboardModel, pose: new Pose([0.12, 0.94]),
      facts: [[strings.layout, '60%, 61 keys'], [strings.switches, strings.red], [strings.polling, '100 Hz']],
    },
  ] as const;
</script>

<PageHead title={strings.titles.devices} />
<div class="grid">
  {#each devices as d (d.kind)}
    <Card title={d.name} Icon={d.Icon} aside={strings.wired}>
      <div class="stage model">
        <Turntable label={d.label} pose={d.pose} draw={(ctx) => drawDevice(ctx, d.kind, d.pose.shot)} />
        <button class="icon-btn" aria-label={strings.resetView} title={strings.resetView} onclick={() => d.pose.reset()}><RotateCcw size={16} /></button>
      </div>
      <Facts facts={d.facts} />
    </Card>
  {/each}
</div>
<Later text={strings.devicesLater} />

<style>
  .grid { --fact: clamp(14px, 1.2vw, 18px); display: grid; grid-template-columns: 1fr 1fr; gap: var(--gap); }
  .model { height: clamp(260px, 48vh, 560px); margin: 16px 0; border-radius: 11px; box-shadow: inset 0 0 0 1px var(--line); }
  button { position: absolute; right: 8px; bottom: 6px; }
</style>
