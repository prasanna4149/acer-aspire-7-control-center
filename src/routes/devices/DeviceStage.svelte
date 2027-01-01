<script lang="ts">
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import type { Snippet } from 'svelte';
  import { drawDevice } from '../../lib/art/models/devices';
  import type { Pose } from '../../lib/art/pose.svelte';
  import Turntable from '../../lib/art/Turntable.svelte';
  import type { Rgb } from '../../lib/ipc';
  import { strings } from '../../lib/strings';

  /** A device on the lit floor. It goes dim when it is not plugged in. */
  interface Props { kind: 'mouse' | 'keyboard'; label: string; pose: Pose; colours?: readonly Rgb[]; dim: boolean; width?: number; children?: Snippet }
  let { kind, label, pose, colours, dim, width = 86, children }: Props = $props();
</script>

<div class="stage">
  <i class="floor" aria-hidden="true" style:width="{width}cqw" style:height="{Math.sin(pose.pitch) * width}cqw"></i>
  <div class={['device', { dim }]}><Turntable {label} {pose} draw={(ctx) => drawDevice(ctx, kind, pose.shot, colours)} /></div>
  {@render children?.()}
  <button class="icon-btn" aria-label={strings.resetView} title={strings.resetView} onclick={() => pose.reset()}><RotateCcw size={16} /></button>
</div>

<style>
  .stage { container-type: inline-size; min-height: 0; overflow: visible; }
  /* The same lit floor as under the laptop. */
  .floor { position: absolute; left: 50%; top: 54%; z-index: -1; max-height: 96%; translate: -50% -50%; border: 1px solid color-mix(in srgb, var(--accent) 34%, transparent); border-radius: 50%; background: radial-gradient(closest-side, color-mix(in srgb, var(--accent) 46%, transparent), color-mix(in srgb, var(--accent) 16%, transparent) 66%, color-mix(in srgb, var(--accent) 4%, transparent) 98%, transparent); }
  .floor::after { content: ''; position: absolute; inset: 11%; border: 2px solid color-mix(in srgb, var(--accent) 56%, transparent); border-radius: 50%; }
  .device { position: absolute; inset: 0; transition: opacity var(--t-entry); }
  .dim { opacity: 0.35; }
  .icon-btn { position: absolute; right: 0; bottom: 0; }
</style>
