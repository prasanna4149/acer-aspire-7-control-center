<script lang="ts">
  import type { BatteryDay } from '../../lib/ipc';
  import { healthPoints } from '../../lib/format';
  import { strings } from '../../lib/strings';

  /** The health over time as one line. The scale follows the values, at least 5% high. */
  let { days }: { days: BatteryDay[] } = $props();
  const H = 56;
  let width = $state(240);
  const points = $derived(healthPoints(days));
  const line = $derived(points.map((p) => `${(p.x * (width - 8) + 4).toFixed(1)},${(H - 6 - p.y * (H - 12)).toFixed(1)}`).join(' '));
  const first = $derived(days[0]!);
  const date = (d: BatteryDay) => new Date(d.time * 1000).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
  const percent = (d: BatteryDay) => Math.round((d.full_mwh / d.design_mwh) * 100);
</script>

<div bind:clientWidth={width}>
  <svg {width} height={H} role="img" aria-label={strings.healthChart}><polyline points={line} /></svg>
  <p>{strings.healthSince(date(first), percent(first))}</p>
</div>

<style>
  div { min-width: 0; margin-top: 12px; }
  svg { display: block; }
  polyline { fill: none; stroke: var(--accent); stroke-width: 2.5; stroke-linejoin: round; stroke-linecap: round; }
  p { margin-top: 4px; font-size: 12px; color: var(--muted); }
</style>
