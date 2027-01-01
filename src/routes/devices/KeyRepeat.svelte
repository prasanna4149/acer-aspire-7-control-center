<script lang="ts">
  import Card from '../../lib/components/Card.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import Slider from '../../lib/components/Slider.svelte';
  import { input } from '../../lib/stores/input.svelte';
  import { strings } from '../../lib/strings';

  const DELAYS = strings.repeatDelays.map((name, id) => ({ id, name }));
  /** Windows counts from 0 to 31, which is about 2 to 30 letters a second. */
  const letters = (rate: number) => Math.round(2.5 + (rate * 27.5) / 31);
  const now = $derived(input.now);
</script>

<Card title={strings.typing} aside={strings.forAllKeys}>
  {#if now}
    <div class="row">{strings.repeatDelay}<Segment label={strings.repeatDelay} options={DELAYS} value={now.repeat_delay} choose={(repeat_delay) => input.set({ repeat_delay })} /></div>
    <Slider label={strings.repeatRate} min={0} max={31} value={now.repeat_rate} text={strings.lettersA(letters(now.repeat_rate))} set={(repeat_rate) => input.show({ repeat_rate })} done={() => input.set()} />
    <input class="field" placeholder={strings.typeHere} aria-label={strings.typeHere} spellcheck="false" />
  {:else}<p>{strings.noData}</p>{/if}
</Card>

<style>
  .row { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 60px; border-bottom: 1px solid var(--line); }
  .field { width: 100%; margin-top: 8px; }
  p { color: var(--muted); }
</style>
