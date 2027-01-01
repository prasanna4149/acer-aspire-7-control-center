<script lang="ts">
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import { drawDevice } from '../../lib/art/models/devices';
  import { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import Later from '../../lib/components/Later.svelte';
  import PageHead from '../../lib/components/PageHead.svelte';
  import { strings } from '../../lib/strings';

  // Facts from docs/devices/external-mouse-and-keyboard.md
  const devices = [
    {
      kind: 'mouse', name: strings.mouse, label: strings.mouseModel, pose: new Pose([-0.44, 0.8]),
      facts: [[strings.sensor, strings.optical], [strings.buttons, '8'], [strings.maxDpi, '12,800'], [strings.polling, '1000 Hz']],
    },
    {
      kind: 'keyboard', name: strings.miniKeyboard, label: strings.miniKeyboardModel, pose: new Pose([0.2, 0.8]),
      facts: [[strings.layout, '60%, 61 keys'], [strings.switches, strings.red], [strings.polling, '100 Hz']],
    },
  ] as const;
</script>

<PageHead title={strings.titles.devices} />
<div class="grid">
  {#each devices as d (d.kind)}
    <section>
      <div class="stage">
        <i class="floor" aria-hidden="true" style:height="{Math.sin(d.pose.pitch) * 86}cqw"></i>
        <Turntable label={d.label} pose={d.pose} draw={(ctx) => drawDevice(ctx, d.kind, d.pose.shot)} />
        <button class="icon-btn" aria-label="{strings.resetView}: {d.name}" title={strings.resetView} onclick={() => d.pose.reset()}><RotateCcw size={16} /></button>
      </div>
      <h2>{d.name}</h2><p>{strings.wired}</p>
      <dl>{#each d.facts as [name, value] (name)}<div><dt>{name}</dt><dd>{value}</dd></div>{/each}</dl>
    </section>
  {/each}
</div>
<Later text={strings.devicesLater} />

<style>
  .grid { flex: 1; display: grid; grid-template-columns: 1fr 1fr; gap: var(--gap); }
  section { display: flex; flex-direction: column; min-width: 0; text-align: center; }
  .stage { flex: 1; min-height: clamp(260px, 50vh, 620px); container-type: inline-size; overflow: visible; }
  /* The same lit floor as under the laptop. */
  .floor { position: absolute; left: 50%; top: 54%; z-index: -1; width: 86cqw; max-height: 96%; translate: -50% -50%; border: 1px solid color-mix(in srgb, var(--accent) 34%, transparent); border-radius: 50%; background: radial-gradient(closest-side, color-mix(in srgb, var(--accent) 46%, transparent), color-mix(in srgb, var(--accent) 16%, transparent) 66%, color-mix(in srgb, var(--accent) 4%, transparent) 98%, transparent); }
  .floor::after { content: ''; position: absolute; inset: 11%; border: 2px solid color-mix(in srgb, var(--accent) 56%, transparent); border-radius: 50%; }
  h2 { font-size: 20px; }
  p { font-size: 13px; color: var(--muted); }
  dl { display: flex; justify-content: center; margin: 14px 0 4px; padding: 14px 0; border-radius: var(--round); background: var(--card); box-shadow: var(--lift); }
  dl div { flex: 1; min-width: 0; }
  dl div + div { border-left: 1px solid var(--line); }
  dt { font-size: 12px; color: var(--muted); }
  dd { margin-top: 2px; font: 600 20px/1.2 var(--font-num); white-space: nowrap; }
  .icon-btn { position: absolute; right: 8px; bottom: 8px; }
  @media (max-width: 1160px) { dd { font-size: 16px; } }
</style>
