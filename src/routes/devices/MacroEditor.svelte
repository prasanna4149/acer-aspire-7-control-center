<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Circle from '@lucide/svelte/icons/circle';
  import Square from '@lucide/svelte/icons/square';
  import X from '@lucide/svelte/icons/x';
  import { onMount, untrack } from 'svelte';
  import Meter from '../../lib/components/Meter.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import type { MacroStep, MouseAction } from '../../lib/ipc';
  import { keyName, usbCode } from '../../lib/keys';
  import { MOST_STEPS, Recorder, stepsUsed, without } from '../../lib/macro';
  import { strings } from '../../lib/strings';

  type Macro = Extract<MouseAction, { kind: 'macro' }>;
  let { name, macro, use, close }: { name: string; macro: Macro | null; use: (macro: Macro) => void; close: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  const start = untrack(() => macro);
  let steps = $state.raw<MacroStep[]>(start?.steps ?? []);
  let held = $state(start?.held ?? false);
  let times = $state(start?.times ?? 1);
  let recorder = $state.raw<Recorder | null>(null);
  const PLAY = [{ id: false, name: strings.playTimes }, { id: true, name: strings.playHeld }];
  const used = $derived(stepsUsed(steps));
  const good = $derived(!recorder && steps.length > 0 && used <= MOST_STEPS);
  const id = $props.id();

  onMount(() => dialog?.showModal());

  function toggle() {
    if (recorder) return stop();
    steps = [];
    recorder = new Recorder();
  }
  function stop() {
    if (recorder) steps = [...recorder.finish()];
    recorder = null;
  }
  /** While recording every key belongs to the macro, also Esc, Tab and Enter. */
  function key(e: KeyboardEvent, down: boolean) {
    if (!recorder) return;
    e.preventDefault();
    e.stopPropagation();
    // The way out without a mouse. This Esc is not part of the macro.
    if (down && e.repeat && e.code === 'Escape' && recorder.heldFor(e.timeStamp) > 800) {
      stop();
      steps = without(steps, steps.findLastIndex((step) => step.down));
      return;
    }
    const code = usbCode(e.code);
    if (code !== undefined && recorder.press(code, down, e.timeStamp)) steps = [...recorder.steps];
  }
  const wait = (index: number, ms: number) => (steps = steps.map((step, i) => (i === index ? { ...step, wait_ms: ms } : step)));
  const clean = (ms: number, least: number, most: number) => (Number.isFinite(ms) ? Math.round(Math.max(least, Math.min(most, ms))) : least);
</script>

<svelte:window onkeydowncapture={(e) => key(e, true)} onkeyupcapture={(e) => key(e, false)} onblur={stop} />

<dialog bind:this={dialog} aria-labelledby="{id}-title" oncancel={(e) => recorder && e.preventDefault()} onclose={close}>
  <h2 id="{id}-title">{strings.macroFor(name)}</h2>
  <div class="top">
    <button class={['btn', { primary: !recorder }]} onclick={toggle}>{#if recorder}<Square size={15} />{strings.stopRecording}{:else}<Circle size={15} />{strings.record}{/if}</button>
    <span role="status">{recorder ? strings.recording : steps.length ? '' : strings.macroEmpty}</span>
    {#if steps.length && !recorder}
      <button class="btn" onclick={() => (steps = steps.map((step) => ({ ...step, wait_ms: 30 })))}>{strings.evenPauses}</button>
      <button class="btn" onclick={() => (steps = [])}>{strings.clearMacro}</button>
    {/if}
  </div>
  {#if steps.length}
    <ol>
      {#each steps as step, i (i)}
        <li class={{ up: !step.down }}>
          {#if step.down}<ArrowDown size={14} />{:else}<ArrowUp size={14} />{/if}<b>{keyName(step.key)}</b>
          <input class="field" type="number" min="1" max="10000" aria-label={strings.waitAfter(keyName(step.key))} disabled={!!recorder} value={step.wait_ms} onchange={(e) => wait(i, clean(e.currentTarget.valueAsNumber, 1, 10000))} />ms
          {#if step.down && !recorder}<button class="icon-btn" aria-label={strings.removeKey(keyName(step.key))} onclick={() => (steps = without(steps, i))}><X size={14} /></button>{/if}
        </li>
      {/each}
    </ol>
    <div class="length"><Meter value={(used / MOST_STEPS) * 100} height={8} tone={used > MOST_STEPS ? 'var(--crit)' : undefined} /><span>{strings.macroLength(used, MOST_STEPS)}</span></div>
    {#if used > MOST_STEPS}<p class="bad">{strings.macroTooLong}</p>{/if}
  {/if}
  <div class="play">{strings.playMacro}<Segment label={strings.playMacro} options={PLAY} value={held} choose={(on) => (held = on)} />
    {#if !held}<input class="field" type="number" min="1" max="255" aria-label={strings.timesToPlay} value={times} onchange={(e) => { times = clean(e.currentTarget.valueAsNumber, 1, 255); e.currentTarget.value = String(times); }} />{/if}</div>
  <p>{strings.macroSafe}</p>
  <div class="actions"><button class="btn" onclick={() => dialog?.close()}>{strings.cancel}</button><button class="btn primary" disabled={!good} onclick={() => use({ kind: 'macro', held, times: held ? 1 : times, steps: [...steps] })}>{strings.useMacro}</button></div>
</dialog>

<style>
  dialog { width: min(94vw, 620px); max-height: 88vh; margin: auto; padding: 24px; border: 0; border-radius: var(--round); background: var(--panel); color: var(--text); box-shadow: inset 0 0 0 1px var(--line), var(--float); overflow: auto; }
  dialog::backdrop { background: #05081199; }
  h2 { font-size: 20px; }
  .top { display: flex; align-items: center; gap: 8px; margin: 16px 0; }
  .top span { flex: 1; color: var(--sub); }
  ol { display: grid; grid-template-columns: repeat(auto-fill, minmax(228px, 1fr)); gap: 6px; max-height: 38vh; padding: 8px; overflow: auto; list-style: none; border-radius: 12px; background: var(--well); }
  li { display: flex; align-items: center; gap: 8px; height: 40px; padding: 0 4px 0 10px; border-radius: 8px; background: var(--raised); color: var(--muted); font-size: 12px; }
  li.up { background: none; }
  li b { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; color: var(--text); }
  li .field { width: 66px; height: 30px; padding: 0 6px; background: var(--panel); text-align: right; }
  li .icon-btn { width: 32px; height: 32px; }
  li.up::after { content: ''; width: 32px; }
  .length { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 12px; margin-top: 12px; font-size: 12px; color: var(--muted); white-space: nowrap; }
  .play { display: flex; align-items: center; gap: 12px; min-height: 40px; margin-top: 16px; }
  .play .field { width: 76px; }
  p { margin-top: 12px; font-size: 12px; color: var(--muted); }
  .bad { color: var(--crit); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 20px; }
</style>
