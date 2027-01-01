<script lang="ts">
  import { onMount } from 'svelte';
  import Card from '../../lib/components/Card.svelte';
  import Notice from '../../lib/components/Notice.svelte';
  import Slider from '../../lib/components/Slider.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import { input } from '../../lib/stores/input.svelte';
  import { strings } from '../../lib/strings';
  import KeyRepeat from './KeyRepeat.svelte';

  onMount(() => input.read());
  const now = $derived(input.now);
  let tried = $state(false);
</script>

<Notice />
<div class="columns">
  <Card title={strings.pointer} aside={strings.forAll}>
    {#if now}
      <Slider label={strings.pointerSpeed} min={1} max={20} value={now.speed} text="{now.speed} / 20" set={(speed) => input.show({ speed })} done={() => input.set()} />
      <Toggle label={strings.precision} hint={strings.precisionWhy} on={now.precision} set={(precision) => input.set({ precision })} />
      <Slider label={strings.scrollLines} min={1} max={100} value={Math.min(100, now.scroll_lines)} text={now.scroll_lines > 100 ? strings.onePage : String(now.scroll_lines)} set={(scroll_lines) => input.show({ scroll_lines })} done={() => input.set()} />
      <Slider label={strings.doubleClick} min={200} max={900} step={10} value={now.double_click_ms} text={strings.ms(now.double_click_ms)} set={(double_click_ms) => input.show({ double_click_ms })} done={() => input.set()} />
      <button class="btn" ondblclick={() => (tried = true)} onmousedown={(e) => e.detail === 1 && (tried = false)}>{tried ? strings.doubleClickGood : strings.doubleClickTry}</button>
      <Toggle label={strings.swapButtons} hint={strings.swapButtonsWhy} on={now.swapped} set={(swapped) => input.set({ swapped })} />
    {:else}<p>{strings.noData}</p>{/if}
  </Card>
  <KeyRepeat />
</div>

<style>
  .columns { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gap); align-items: start; }
  .columns :global(label + .switch), .columns :global(.switch + label), .columns :global(label + label) { border-top: 1px solid var(--line); }
  .btn { width: 100%; margin-bottom: 8px; }
  p { color: var(--muted); }
  @media (max-width: 1100px) { .columns { grid-template-columns: 1fr; } }
</style>
