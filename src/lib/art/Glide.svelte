<script lang="ts">
  import { untrack } from 'svelte';
  import { opening } from './opening';
  import { steps } from './spin.svelte';

  /** A number that runs to its new value instead of jumping. It jumps where nothing else moves either. */
  let { value }: { value: number } = $props();
  let shown = $state(untrack(() => (opening.done ? value : 0)));

  $effect(() => {
    const target = value;
    if (untrack(() => shown) === target) return;
    const stop = steps(() => {
      const left = target - shown;
      shown = Math.abs(left) < 1 ? target : shown + left * 0.44;
      if (shown === target) stop?.();
    });
    if (!stop) shown = target;
    return stop;
  });
</script>

{Math.round(shown).toLocaleString('en-US')}
