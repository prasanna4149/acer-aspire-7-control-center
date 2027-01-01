<script lang="ts">
  import Card from '../../lib/components/Card.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import Segment from '../../lib/components/Segment.svelte';
  import type { MediaKey, MouseAction, MouseFunction, MouseSettings } from '../../lib/ipc';
  import { isModifier, keyName, usbCode } from '../../lib/keys';
  import { actionName } from '../../lib/macro';
  import { mouse } from '../../lib/stores/mouse.svelte';
  import { strings } from '../../lib/strings';
  import MacroEditor from './MacroEditor.svelte';

  let { draft, button = $bindable() }: { draft: MouseSettings; button: number } = $props();

  type Kind = Exclude<MouseAction['kind'], 'other'>;
  const KINDS = (['plain', 'media', 'shortcut', 'macro'] as const).map((id) => ({ id, name: strings.actionKinds[id] }));
  const FUNCTIONS = Object.keys(strings.functions) as MouseFunction[];
  const MEDIA = Object.keys(strings.mediaKeys) as MediaKey[];
  const MODIFIERS = ['ctrl', 'shift', 'alt', 'win'] as const;
  const NAMES = strings.mouseButtons.map((name, id) => ({ id, name }));

  const action = $derived(draft.buttons[button]!);
  /** Chosen by hand, until another button is looked at. */
  let chosen = $state<Kind | null>(null);
  const kind = $derived(chosen ?? (action.kind === 'other' ? null : action.kind));
  let held = $state({ ctrl: false, shift: false, alt: false, win: false });
  let listening = $state(false);
  let recording = $state(false);
  /** An action that takes the left click away from this button, until that is confirmed. */
  let asking = $state.raw<MouseAction | null>(null);

  const isLeft = (a: MouseAction) => a.kind === 'plain' && a.function === 'left';
  const onlyLeft = $derived(isLeft(action) && draft.buttons.filter(isLeft).length === 1);
  $effect(() => {
    void button;
    chosen = null;
    listening = false;
    held = { ctrl: false, shift: false, alt: false, win: false };
  });
  $effect(() => {
    if (action.kind === 'shortcut') held = { ctrl: action.ctrl, shift: action.shift, alt: action.alt, win: action.win };
  });

  function choose(next: MouseAction) {
    if (isLeft(action) && !isLeft(next)) asking = next;
    else put(next);
  }
  function put(next: MouseAction) {
    asking = null;
    mouse.change({ buttons: draft.buttons.map((old, i) => (i === button ? next : old)) });
  }
  function hold(name: (typeof MODIFIERS)[number]) {
    held = { ...held, [name]: !held[name] };
    if (action.kind === 'shortcut') put({ ...action, ...held });
  }
  function listen(e: KeyboardEvent) {
    if (!listening) return;
    e.preventDefault();
    e.stopPropagation();
    const key = usbCode(e.code);
    // Enter may still be held from choosing this button.
    if (e.repeat || key === undefined || isModifier(key)) return;
    listening = false;
    choose({ kind: 'shortcut', ...held, key });
  }
</script>

<svelte:window onkeydowncapture={listen} onblur={() => (listening = false)} />

<Card title={strings.buttonDoes(strings.mouseButtons[button]!)} aside={actionName(action)}>
  <div class="which"><Segment wide label={strings.buttons} options={NAMES} value={button} choose={(i) => (button = i)} /></div>
  {#if onlyLeft}<p>{strings.leftNeeded}</p>{:else}
    <Segment label={strings.actionKind} options={KINDS} value={kind} choose={(id) => (chosen = id)} />
    {#if kind === 'plain'}
      <div class="grid">{#each FUNCTIONS as id (id)}<button aria-pressed={action.kind === 'plain' && action.function === id} onclick={() => choose({ kind: 'plain', function: id })}>{strings.functions[id]}</button>{/each}</div>
    {:else if kind === 'media'}
      <div class="grid">{#each MEDIA as id (id)}<button aria-pressed={action.kind === 'media' && action.key === id} onclick={() => choose({ kind: 'media', key: id })}>{strings.mediaKeys[id]}</button>{/each}</div>
    {:else if kind === 'shortcut'}
      <div class="keys">
        {#each MODIFIERS as name (name)}<button aria-pressed={held[name]} onclick={() => hold(name)}>{strings.modifiers[name]}</button>{/each}
        <span>+</span>
        <button class={['key', { listening }]} onclick={() => (listening = !listening)}>{listening ? strings.pressKey : action.kind === 'shortcut' ? keyName(action.key) : strings.chooseKey}</button>
      </div>
      <p>{strings.shortcutNeedsKey}</p>
    {:else if kind === 'macro'}
      <div class="keys"><button class="btn" onclick={() => (recording = true)}>{action.kind === 'macro' ? strings.changeMacro : strings.editMacro}</button></div>
      <p>{strings.macroSafe}</p>
    {/if}
  {/if}
</Card>
{#if recording}<MacroEditor name={strings.mouseButtons[button]!} macro={action.kind === 'macro' ? action : null} use={(next) => { recording = false; choose(next); }} close={() => (recording = false)} />{/if}
<Dialog open={!!asking} title={strings.leftMoves} yes={strings.leftMovesYes} onyes={() => asking && put(asking)} onclose={() => (asking = null)}><p>{strings.leftMovesText}</p></Dialog>

<style>
  .which { margin: 12px 0; }
  .which :global(button) { padding: 0 4px; }
  @media (max-width: 1200px) { .which :global(button) { padding: 0; font-size: 11px; letter-spacing: -0.01em; } }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 8px; margin-top: 12px; }
  .grid button, .keys button { height: 40px; padding: 0 12px; border-radius: var(--radius); background: var(--raised); color: var(--sub); font-size: 13px; white-space: nowrap; }
  .grid button:hover, .keys button:hover { background: var(--elevated); color: var(--text); }
  button[aria-pressed='true'] { background: var(--accent) !important; color: var(--on) !important; font-weight: 700; }
  .which :global(button[aria-pressed='true']) { font-weight: 700; }
  .keys { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; }
  .keys .key { min-width: 130px; color: var(--text); }
  .keys .listening { box-shadow: 0 0 0 2px var(--accent); }
  p { margin-top: 12px; font-size: 13px; color: var(--muted); }
</style>
