<script lang="ts">
  import { onMount } from 'svelte';
  import { strings } from '../../lib/strings';

  /** Shows what really arrives from the mouse: reports and clicks a second, and the last buttons and keys. */
  const NAMES = ['Left', 'Wheel', 'Right', 'Back', 'Forward'];
  let reports = $state(0);
  let clicks = $state(0);
  let typed = $state<string[]>([]);
  let moved: number[] = [];
  let pressed: number[] = [];

  function move(e: Event) {
    const parts = (e as PointerEvent).getCoalescedEvents?.() ?? [];
    for (const part of parts.length ? parts : [e]) moved.push(part.timeStamp);
  }
  const note = (text: string) => (typed = [...typed, text].slice(-10));
  function down(e: PointerEvent | MouseEvent) {
    pressed.push(e.timeStamp);
    note(NAMES[e.button] ?? `Button ${e.button}`);
  }
  onMount(() => {
    const timer = setInterval(() => {
      const now = performance.now();
      moved = moved.filter((time) => now - time < 1000);
      pressed = pressed.filter((time) => now - time < 1000);
      // From the first to the last report, as the mouse says nothing while it lies still.
      const span = (moved.at(-1) ?? 0) - (moved[0] ?? 0);
      if (moved.length > 20 && span > 200) reports = Math.round(((moved.length - 1) / span) * 1000);
      clicks = pressed.length;
    }, 250);
    return () => clearInterval(timer);
  });
  // Not known to Svelte's types. It fires for every report, `pointermove` only once for each picture.
  const raw = (pad: HTMLElement) => {
    pad.addEventListener('pointerrawupdate', move);
    return () => pad.removeEventListener('pointerrawupdate', move);
  };
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="pad" role="group" aria-label={strings.tryIt} tabindex="0" {@attach raw} onmousedown={down} oncontextmenu={(e) => e.preventDefault()} onauxclick={(e) => e.preventDefault()}
  onkeydown={(e) => { if (e.key !== 'Tab') { e.preventDefault(); if (!e.repeat) note(e.key === ' ' ? 'Space' : e.key); } }}>
  <span>{strings.tryIt}<small>{typed.length ? typed.join('  ') : strings.tryHint}</small></span>
  <b class="num">{reports}<small>{strings.reportsA}</small></b>
  <b class="num">{clicks}<small>{strings.clicksA}</small></b>
</div>

<style>
  .pad { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; align-items: center; gap: 24px; min-height: 84px; padding: 0 var(--pad); border-radius: var(--round); background: var(--well); box-shadow: inset 0 0 0 1px var(--line); cursor: crosshair; }
  span small { display: block; overflow: hidden; white-space: nowrap; font-size: 13px; color: var(--muted); }
  b { min-width: 92px; font-size: 26px; text-align: right; }
  b small { display: block; margin-top: 4px; font: 12px/1.3 var(--font-body); color: var(--muted); }
</style>
