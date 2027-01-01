<script lang="ts">
  import Keyboard from '@lucide/svelte/icons/keyboard';
  import Mouse from '@lucide/svelte/icons/mouse';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import { onMount } from 'svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import { mouse } from '../../lib/stores/mouse.svelte';
  import { strings } from '../../lib/strings';
  import KeyboardPanel from './KeyboardPanel.svelte';
  import MousePanel from './MousePanel.svelte';
  import WindowsInput from './WindowsInput.svelte';

  const TABS = [
    { id: 'mouse', name: strings.deviceTabs.mouse, Icon: Mouse },
    { id: 'keyboard', name: strings.deviceTabs.keyboard, Icon: Keyboard },
    { id: 'windows', name: strings.deviceTabs.windows, Icon: SlidersHorizontal },
  ] as const;
  let tab = $state<(typeof TABS)[number]['id']>('mouse');
  onMount(() => mouse.watch());

  const line = $derived.by(() => {
    if (tab === 'windows') return undefined;
    const name = tab === 'mouse' ? strings.mouse : strings.miniKeyboard;
    if (!mouse.plugged) return name;
    return `${name} · ${mouse.plugged[tab] ? strings.plugged : strings.notPlugged}`;
  });
</script>

<PageHead title={strings.titles.devices} state={line}><Segment label={strings.deviceTab} options={TABS} value={tab} choose={(id) => (tab = id)} /></PageHead>
{#if tab === 'mouse'}<MousePanel />{:else if tab === 'keyboard'}<KeyboardPanel />{:else}<WindowsInput />{/if}
