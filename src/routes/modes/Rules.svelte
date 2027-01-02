<script lang="ts">
  import Down from '@lucide/svelte/icons/arrow-down';
  import Up from '@lucide/svelte/icons/arrow-up';
  import Trash from '@lucide/svelte/icons/trash-2';
  import Card from '../../lib/components/Card.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import Toggle from '../../lib/components/Toggle.svelte';
  import * as ipc from '../../lib/ipc';
  import type { Program, Rule, When } from '../../lib/ipc';
  import { controls } from '../../lib/stores/controls.svelte';
  import { settings } from '../../lib/stores/settings.svelte';
  import { strings } from '../../lib/strings';

  const MOST = 20;
  const KINDS: When['kind'][] = ['program', 'charger', 'battery', 'low', 'time', 'screen', 'hot'];
  const START: Record<Exclude<When['kind'], 'program'>, When> = {
    charger: { kind: 'charger' }, battery: { kind: 'battery' }, screen: { kind: 'screen' },
    low: { kind: 'low', pct: 20 }, time: { kind: 'time', from: 22 * 60, to: 7 * 60 }, hot: { kind: 'hot', temp_c: 85, minutes: 5 },
  };
  const profiles = $derived(settings.config?.profiles ?? []);
  const rules = $derived(settings.config?.rules ?? []);
  const winner = $derived(settings.config?.ruled?.winner ?? null);
  const ruled = $derived(profiles.filter((p) => rules.some((rule) => rule.profile === p.name)));
  // Going back to Power saving after a game switches the GPU off too.
  const asks = $derived(ruled.some((p) => p.power_mode === 'power-saving') || (controls.powerMode === 'power-saving' && ruled.some((p) => p.power_mode)));

  /** The rule that gets a program: 0 is a new one. */
  let choosing = $state<number | null>(null);
  let programs = $state.raw<Program[]>([]);

  const save = (next: Rule[]) => settings.write('profiles', () => ipc.setRules(next));
  const change = (id: number, part: Partial<Rule>) => void save(rules.map((rule) => (rule.id === id ? { ...rule, ...part } : rule)));
  const add = (when: When) => void save([{ id: Math.max(0, ...rules.map((r) => r.id)) + 1, when, profile: profiles[0]!.name }, ...rules]);
  function move(at: number, by: number) {
    const next = [...rules];
    next.splice(at + by, 0, ...next.splice(at, 1));
    void save(next);
  }
  async function choose(id: number) {
    programs = await ipc.getPrograms().catch(() => []);
    choosing = id;
  }
  function take(path: string | null) {
    const id = choosing;
    choosing = null;
    if (!path || id === null) return;
    if (id) change(id, { when: { kind: 'program', path } });
    else add({ kind: 'program', path });
  }
  /** Keeps a number within its limits, and what was there when the field is empty. */
  function number(field: HTMLInputElement, old: number): number {
    const n = field.valueAsNumber;
    const good = Number.isFinite(n) ? Math.round(Math.max(+field.min, Math.min(+field.max, n))) : old;
    field.value = String(good);
    return good;
  }
  const clock = (minute: number) => `${String(Math.floor(minute / 60)).padStart(2, '0')}:${String(minute % 60).padStart(2, '0')}`;
  const minutes = (text: string, old: number) => (text ? Number(text.slice(0, 2)) * 60 + Number(text.slice(3, 5)) : old);
  const file = (path: string) => (path.split('\\').pop() ?? path).replace(/\.exe$/i, '');
</script>

<Card title={strings.rules}>
  {#if profiles.length}
    <ol>
      {#each rules as rule, i (rule.id)}
        {const when = $derived(rule.when)}
        <li class={{ on: winner === rule.id }}>
          <div>
            <span>{strings.ruleKinds[when.kind]}{#if winner === rule.id}<small>{strings.ruleNow}</small>{/if}</span>
            {#if when.kind === 'low'}<input class="field" type="number" min="10" max="50" aria-label={strings.ruleLevel} value={when.pct} onchange={(e) => change(rule.id, { when: { ...when, pct: number(e.currentTarget, when.pct) } })} />%
            {:else if when.kind === 'program'}<button class="btn" title={when.path} onclick={() => choose(rule.id)}>{file(when.path)}</button>
            {:else if when.kind === 'time'}
              <input class="field" type="time" aria-label={strings.ruleFrom} value={clock(when.from)} onchange={(e) => change(rule.id, { when: { ...when, from: minutes(e.currentTarget.value, when.from) } })} />
              {strings.ruleTo}<input class="field" type="time" aria-label={strings.ruleTo} value={clock(when.to)} onchange={(e) => change(rule.id, { when: { ...when, to: minutes(e.currentTarget.value, when.to) } })} />
            {:else if when.kind === 'hot'}
              <input class="field" type="number" min="60" max="95" aria-label={strings.ruleTemp} value={when.temp_c} onchange={(e) => change(rule.id, { when: { ...when, temp_c: number(e.currentTarget, when.temp_c) } })} />{strings.ruleFor}
              <input class="field" type="number" min="1" max="30" aria-label={strings.ruleMinutes} value={when.minutes} onchange={(e) => change(rule.id, { when: { ...when, minutes: number(e.currentTarget, when.minutes) } })} />{strings.ruleMin}
            {/if}
          </div>
          <em>{strings.ruleThen}</em>
          <select aria-label="{strings.ruleProfile}: {strings.ruleKinds[when.kind]}" value={rule.profile} onchange={(e) => change(rule.id, { profile: e.currentTarget.value })}>
            {#each profiles as profile (profile.name)}<option>{profile.name}</option>{/each}
          </select>
          <button class="icon-btn" title={strings.ruleUp} aria-label="{strings.ruleUp}: {strings.ruleKinds[when.kind]}" disabled={i === 0} onclick={() => move(i, -1)}><Up size={16} /></button>
          <button class="icon-btn" title={strings.ruleDown} aria-label="{strings.ruleDown}: {strings.ruleKinds[when.kind]}" disabled={i === rules.length - 1} onclick={() => move(i, 1)}><Down size={16} /></button>
          <button class="icon-btn" title={strings.remove} aria-label="{strings.remove}: {strings.ruleKinds[when.kind]}" onclick={() => void save(rules.filter((r) => r.id !== rule.id))}><Trash size={16} /></button>
        </li>
      {/each}
    </ol>
    {#if rules.length < MOST}
      <select class="add" aria-label={strings.ruleAdd} value="" onchange={(e) => {
        const kind = e.currentTarget.value as When['kind'];
        e.currentTarget.value = '';
        if (kind === 'program') void choose(0);
        else if (kind) add(START[kind]);
      }}>
        <option value="" disabled hidden>{strings.ruleAdd}</option>
        {#each KINDS as kind (kind)}<option value={kind}>{strings.ruleKinds[kind]}</option>{/each}
      </select>
    {/if}
  {/if}
  <Toggle label={strings.matchCharger} hint={controls.matchCharger && ruled.some((p) => p.refresh_hz) ? strings.ruleScreen : strings.matchChargerWhy} on={controls.matchCharger} set={(on) => controls.setMatchCharger(on)} />
  {#if asks}<p class="warn">{strings.ruleAsks}</p>{/if}
  <p>{profiles.length ? strings.rulesWhy : strings.rulesEmpty}</p>
</Card>
<Dialog open={choosing !== null} title={strings.programChoose} yes={strings.programFile} onyes={async () => take(await ipc.pickProgram())} onclose={() => (choosing = null)}>
  <ul>
    {#each programs as program (program.path)}<li><button class="btn" title={program.path} onclick={() => take(program.path)}><b>{file(program.path)}</b><small>{program.title}</small></button></li>
    {:else}<li>{strings.programsNone}</li>{/each}
  </ul>
</Dialog>

<style>
  p { margin-top: auto; padding-top: 14px; font-size: 12px; color: var(--muted); }
  .warn { color: var(--warn); }
  ol, ul { list-style: none; }
  ol li { display: flex; align-items: center; gap: 6px; min-height: 56px; border-bottom: 1px solid var(--line); }
  ol div { flex: 1; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; min-width: 0; padding: 6px 0; }
  .on span { color: color-mix(in srgb, var(--accent) 78%, var(--text)); font-weight: 700; }
  small { display: block; font-size: 12px; font-weight: 400; color: var(--muted); }
  em { font-style: normal; color: var(--muted); }
  ol select { flex: 0 1 150px; min-width: 90px; }
  ol .btn { max-width: 160px; overflow: hidden; text-overflow: ellipsis; }
  .field { width: 62px; }
  .field[type='time'] { width: 104px; }
  .icon-btn:disabled { opacity: 0.3; }
  .add { align-self: flex-start; margin-top: 12px; }
  ul { display: grid; gap: 6px; max-height: 320px; overflow: auto; }
  ul .btn { display: block; width: 100%; padding: 6px 12px; overflow: hidden; text-align: left; text-overflow: ellipsis; }
</style>
