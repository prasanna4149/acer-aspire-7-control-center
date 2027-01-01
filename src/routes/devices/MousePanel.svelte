<script lang="ts">
  import LoaderCircle from '@lucide/svelte/icons/loader-circle';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import { mouseButtons } from '../../lib/art/models/devices';
  import { Pose } from '../../lib/art/pose.svelte';
  import Card from '../../lib/components/Card.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import { actionName } from '../../lib/macro';
  import { shownColours } from '../../lib/mouse-light';
  import { mouse } from '../../lib/stores/mouse.svelte';
  import { strings } from '../../lib/strings';
  import DeviceStage from './DeviceStage.svelte';
  import MouseButtons from './MouseButtons.svelte';
  import MouseDpi from './MouseDpi.svelte';
  import MouseLight from './MouseLight.svelte';
  import MouseProfiles from './MouseProfiles.svelte';
  import TestPad from './TestPad.svelte';

  const PARTS = (['dpi', 'light', 'buttons', 'profiles'] as const).map((id) => ({ id, name: strings.mouseParts[id] }));
  let part = $state<(typeof PARTS)[number]['id']>('dpi');
  let button = $state(0);

  const pose = new Pose([-0.3, 0.98]);
  const draft = $derived(mouse.draft);
  const colours = $derived(draft ? shownColours(draft) : []);

  // The labels beside the model: which button, on which side, and how high.
  const PLACES = [
    { i: 7, right: false, y: 0.17 },
    { i: 0, right: false, y: 0.34 },
    { i: 4, right: false, y: 0.53 },
    { i: 3, right: false, y: 0.7 },
    { i: 1, right: true, y: 0.1 },
    { i: 2, right: true, y: 0.25 },
    { i: 6, right: true, y: 0.4 },
    { i: 5, right: true, y: 0.55 },
  ] as const;
  const REACH = 108;
  const spots = $derived(pose.width ? mouseButtons(pose.shot) : []);
  const lead = (i: number, right: boolean, y: number) => {
    const [x, at] = spots[i]!;
    return `M${right ? pose.width - REACH : REACH} ${y * pose.height}H${right ? pose.width - REACH - 16 : REACH + 16}L${x} ${at}`;
  };
  function pick(i: number) {
    button = i;
    part = 'buttons';
  }
</script>

<div class="mouse">
  <div class="left">
    <DeviceStage kind="mouse" label={strings.mouseModel} {pose} {colours} dim={mouse.plugged?.mouse === false} width={72}>
      {#if draft && spots.length}
        <svg aria-hidden="true">
          {#each PLACES as { i, right, y } (i)}
            <path d={lead(i, right, y)} /><circle class={{ on: part === 'buttons' && button === i }} cx={spots[i]![0]} cy={spots[i]![1]} r="3.4" />
          {/each}
        </svg>
        {#each PLACES as { i, right, y } (i)}
          <button class={['spot', { right }]} style:top="{y * 100}%" aria-pressed={part === 'buttons' && button === i} onclick={() => pick(i)}>
            <small>{strings.mouseButtons[i]}</small><b>{actionName(draft.buttons[i]!)}</b>
          </button>
        {/each}
      {/if}
    </DeviceStage>
  </div>
  <div class="right">
    {#if mouse.status?.undo === 'unfinished'}
      <p class="note bad"><TriangleAlert size={15} strokeWidth={1.8} />{strings.cutOff}<button class="btn" disabled={!!mouse.working} onclick={() => mouse.undo()}>{strings.putBack}</button></p>
    {/if}
    {#if mouse.status?.other_program}<p class="note"><TriangleAlert size={15} strokeWidth={1.8} />{strings.makersProgram}</p>{/if}
    {#if mouse.error}<p class="note bad" role="alert"><TriangleAlert size={15} strokeWidth={1.8} />{strings.writeFailed} {mouse.error}{#if !draft && mouse.plugged?.mouse}<button class="btn" onclick={() => mouse.read()}>{strings.mouseAgain}</button>{/if}</p>{/if}
    {#if draft}
      <Segment wide label={strings.mousePart} options={PARTS} value={part} choose={(id) => (part = id)} />
      {#if part === 'dpi'}<MouseDpi {draft} />
      {:else if part === 'light'}<MouseLight {draft} />
      {:else if part === 'buttons'}<MouseButtons {draft} bind:button />
      {:else}<MouseProfiles {draft} />{/if}
      {#if part === 'dpi' || part === 'buttons'}<TestPad />{/if}
    {:else if mouse.plugged && !mouse.plugged.mouse}
      <Card title={strings.notPlugged}><p class="plug">{strings.plugMouse}</p></Card>
    {/if}
    {#if mouse.working || mouse.changes}
      <div class="bar" role="status">
        {#if mouse.working}<LoaderCircle size={18} /><span>{mouse.working}</span>
        {:else}<i class="cut"></i><span>{strings.changesWaiting(mouse.changes)}</span>
          <button class="btn" onclick={() => mouse.discard()}>{strings.discard}</button>
          <button class="btn primary" disabled={!mouse.canSave} onclick={() => mouse.save()}>{strings.saveMouse}</button>{/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .mouse { flex: 1; display: grid; grid-template-columns: minmax(360px, 1fr) minmax(420px, 1.08fr); gap: calc(var(--gap) * 1.5); }
  .left :global(.stage) { position: sticky; top: 0; height: clamp(360px, 70vh, 680px); }
  .right { display: flex; flex-direction: column; gap: var(--gap); min-width: 0; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  path { fill: none; stroke: var(--wire); }
  circle { fill: var(--text); stroke: var(--bg); stroke-width: 1.2; }
  circle.on { fill: var(--accent); r: 5px; }
  .spot { position: absolute; left: 0; flex-direction: column; align-items: flex-start; gap: 0; width: 102px; padding: 4px 6px; border-radius: var(--small); text-align: left; translate: 0 -50%; }
  .spot.right { left: auto; right: 0; align-items: flex-end; text-align: right; }
  .spot small { font-size: 12px; color: var(--muted); }
  .spot b { max-width: 100%; overflow: hidden; text-overflow: ellipsis; font: 600 16px/1.25 var(--font-num); }
  .spot:hover b, .spot[aria-pressed='true'] b { color: color-mix(in srgb, var(--accent) 78%, var(--text)); }
  .note { display: flex; align-items: center; gap: 10px; font-size: 13px; color: var(--warn); }
  .bad { color: var(--crit); }
  .note .btn { margin-left: auto; color: var(--text); }
  .plug { margin-top: 8px; color: var(--sub); }
  .bar { position: sticky; bottom: 0; z-index: 1; display: flex; align-items: center; gap: 12px; min-height: 64px; margin-top: auto; padding: 0 12px 0 20px; border-radius: var(--round); background: var(--raised); box-shadow: inset 0 0 0 1px var(--line), var(--float); }
  .bar span { flex: 1; font-weight: 700; font-variant-numeric: tabular-nums; }
  .bar :global(svg) { position: static; width: 18px; height: 18px; color: var(--accent); }
</style>
