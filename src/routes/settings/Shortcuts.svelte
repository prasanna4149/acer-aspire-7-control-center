<script lang="ts">
  import { onDestroy } from 'svelte';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Card from '../../lib/components/Card.svelte';
  import * as ipc from '../../lib/ipc';
  import type { ShortcutAction, ShortcutKeys, ShortcutRefusal } from '../../lib/ipc';
  import { actionName, choices, keyNames, pauseForRecording, pressed, sameKeys } from '../../lib/shortcuts';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const MOST = 30;
  /** Shorter than the 30 s after which the backend takes the shortcuts back by itself. */
  const RECORD_MS = 20_000;
  const NONE: ShortcutKeys = { ctrl: false, alt: false, shift: false, win: false, key: 0 };

  const list = $derived(settings.config?.shortcuts ?? []);
  const profiles = $derived(settings.config?.profiles.map((p) => p.name) ?? []);
  const groups = $derived(choices(profiles));
  let chosen = $state('');
  let words = $state('');
  let keys = $state.raw<ShortcutKeys | null>(null);
  /** What is held now, while recording. */
  let held = $state.raw<ShortcutKeys | null>(null);
  let starting = $state(false);
  let recordError = $state(false);
  let request = 0;
  let refused = $state<ShortcutRefusal | null>(null);
  let taken = $state.raw<ShortcutKeys[]>([]);
  const id = (a: ShortcutAction) => a.kind + ('mode' in a ? `:${a.mode}` : 'name' in a ? `:${a.name}` : '');
  const action = $derived(groups.flatMap((g) => g.actions).find((a) => id(a) === chosen));
  const needsWords = $derived(action?.kind === 'open' || action?.kind === 'type');
  const ready = $derived(!!action && !!keys && (!needsWords || !!words.trim()));
  const recording = $derived(held !== null);

  const ask = () => ipc.getTakenShortcuts().then((now) => (taken = now ?? []), () => undefined);
  // Again after every change, also by an import.
  $effect(() => {
    void list;
    void ask();
  });
  // The list is off while keys are recorded, so that the ones in it can be pressed too.
  $effect(() => {
    if (!recording) return;
    const timer = setTimeout(stop, RECORD_MS);
    return () => {
      clearTimeout(timer);
      void ipc.restShortcuts(false).then(ask, () => undefined);
    };
  });
  const stop = () => { request += 1; held = null; };
  onDestroy(() => {
    if (starting || recording) {
      stop();
      void ipc.restShortcuts(false).catch(() => undefined);
    }
  });

  async function record() {
    if (recording) return stop();
    if (starting) return;
    refused = null;
    recordError = false;
    const current = ++request;
    starting = true;
    try {
      if (await pauseForRecording(ipc.restShortcuts, () => current === request && document.hasFocus())) held = NONE;
    } catch {
      recordError = true;
      void ipc.restShortcuts(false).catch(() => undefined);
    } finally {
      starting = false;
    }
  }

  /** While recording every key belongs to the shortcut, also Ctrl K of the search. */
  function key(e: KeyboardEvent, down: boolean) {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    const now = pressed(e);
    if (down && e.key === 'Escape') return void stop();
    if (!down || !now.key) return void (held = { ...now, key: 0 });
    stop();
    keys = now;
    void ipc.checkShortcutKeys(now).then((why) => { if (keys === now) refused = why; }, () => undefined);
  }

  function choose(value: string) {
    chosen = value;
    words = '';
  }

  async function add(event: SubmitEvent) {
    event.preventDefault();
    if (!ready || !action || !keys) return;
    const full: ShortcutAction = action.kind === 'open' ? { ...action, target: words } : action.kind === 'type' ? { ...action, text: words } : action;
    const shortcut = { keys, action: full, on: true };
    await settings.write('shortcuts', async () => {
      refused = await ipc.addShortcut(shortcut);
      if (refused) return;
      chosen = words = '';
      keys = null;
    });
  }
</script>

{#snippet chips(names: string[])}{#each names as name, i (i)}{#if i}<span>+</span>{/if}<kbd>{name}</kbd>{/each}{/snippet}

<svelte:window onkeydowncapture={(e) => key(e, true)} onkeyupcapture={(e) => key(e, false)} onblur={stop} />

<Card title={strings.shortcuts} aside={list.length ? strings.ofMost(list.length, MOST) : undefined}>
  <p>{strings.shortcutsWhy}</p>
  {#if list.length}
    <ul>
      {#each list as { keys: own, action: does, on } (JSON.stringify(own))}
        {const names = $derived(keyNames(own).join(' + '))}
        <li>
          <div class="keys">{@render chips(keyNames(own))}</div>
          <div class="what">
            <b>{actionName(does)}</b>
            {#if !on}<small>{strings.shortcutCheck}</small>{:else if does.kind === 'profile' && !profiles.includes(does.name)}<small>{strings.shortcutProfileGone}</small>{:else if !recording && taken.some((t) => sameKeys(t, own))}<small>{strings.shortcutTaken}</small>{/if}
          </div>
          {#if does.kind === 'open' || does.kind === 'type'}<button class="switch" role="switch" aria-checked={on} aria-label={strings.shortcutOn(names)} onclick={() => settings.write('shortcuts', () => ipc.switchShortcut(own, !on))}><i></i></button>{/if}
          <button class="icon-btn" title={strings.remove} aria-label={strings.shortcutRemove(names)} onclick={() => settings.write('shortcuts', () => ipc.removeShortcut(own))}><Trash size={16} /></button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if list.length < MOST}
    <form onsubmit={add}>
      <select aria-label={strings.shortcutDoes} value={chosen} onchange={(e) => choose(e.currentTarget.value)}>
        <option value="" disabled hidden>{strings.shortcutChoose}</option>
        {#each groups as { group, actions } (group)}
          <optgroup label={group}>{#each actions as a (id(a))}<option value={id(a)}>{actionName(a)}</option>{/each}</optgroup>
        {/each}
      </select>
      {#if needsWords}
        {const open = $derived(action?.kind === 'open')}
        <input class="field" bind:value={words} maxlength={open ? 502 : 200} autocomplete="off" spellcheck="false" placeholder={open ? strings.shortcutTargetHint : strings.shortcutText} aria-label={open ? strings.shortcutTarget : strings.shortcutText} />
      {/if}
      <div class="keys" role="status">{#if held}{#if keyNames(held).length}{@render chips(keyNames(held))}{:else}{strings.shortcutPress}{/if}{:else if keys}{@render chips(keyNames(keys))}{/if}</div>
      <button class="btn" type="button" disabled={starting} onclick={record}>{recording ? strings.stopRecording : keys ? strings.shortcutRecordAgain : strings.shortcutRecord}</button>
      <button class="btn primary" disabled={!ready || recording || starting}>{strings.shortcutAdd}</button>
    </form>
    <p class={{ warn: !!refused || recordError }} role="status">{#if starting}{strings.shortcutPreparing}{:else if recording}{strings.shortcutPressHint}{:else if recordError}{strings.shortcutUnavailable}{:else if refused}{strings.shortcutRefused[refused]}{:else if action?.kind === 'open'}{strings.shortcutTargetWhy}{:else if action?.kind === 'type'}{strings.shortcutTextWhy}{:else if action?.kind === 'mode' && action.mode === 'power-saving'}{strings.shortcutSaving}{/if}</p>
  {/if}
</Card>

<style>
  p { margin-top: 8px; font-size: 12px; color: var(--muted); }
  .warn, small { color: var(--warn); }
  ul { margin-top: 8px; list-style: none; }
  li { display: flex; align-items: center; gap: 16px; min-height: 52px; padding: 6px 0; border-bottom: 1px solid var(--line); }
  .keys { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; font-size: 12px; color: var(--muted); }
  .keys kbd { color: var(--text); }
  li .keys { flex: 0 0 220px; }
  .what { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  small { display: block; font-size: 12px; line-height: 1.4; }
  .switch { width: 38px; min-height: 32px; }
  form { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 16px; }
  select { flex: 0 1 300px; }
  .field { flex: 1 1 220px; min-width: 0; }
</style>
