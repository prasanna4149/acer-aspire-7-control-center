<script lang="ts">
  import { onMount } from 'svelte';
  import { Pose } from '../../lib/art/pose.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Later from '../../lib/components/Later.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import Rows from '../../lib/components/Rows.svelte';
  import { input } from '../../lib/stores/input.svelte';
  import { mouse } from '../../lib/stores/mouse.svelte';
  import { strings } from '../../lib/strings';
  import DeviceStage from './DeviceStage.svelte';
  import KeyRepeat from './KeyRepeat.svelte';

  const pose = new Pose([0.2, 0.8]);
  onMount(() => input.read());
  // Facts from docs/devices/external-mouse-and-keyboard.md
  const FACTS = [[strings.layout, '60%, 61 keys'], [strings.switches, strings.blue], [strings.polling, '100 Hz']] as const;
</script>

<div class="desk"><DeviceStage kind="keyboard" label={strings.miniKeyboardModel} {pose} dim={mouse.plugged?.keyboard === false} width={62} /></div>
<Notice />
<div class="columns"><Card title={strings.miniKeyboard} aside={strings.wired}><Rows rows={FACTS} /></Card><KeyRepeat /></div>
<Later text={strings.keyboardLightKeys} />

<style>
  .desk { flex: 1; display: grid; min-height: clamp(260px, 46vh, 560px); }
  .columns { display: grid; grid-template-columns: 1fr 1.4fr; gap: var(--gap); }
</style>
