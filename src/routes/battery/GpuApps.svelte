<script lang="ts">
  import Card from '../../lib/components/Card.svelte';
  import * as ipc from '../../lib/ipc';
  import type { GpuApp } from '../../lib/ipc';
  import { controls } from '../../lib/stores/controls.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { strings } from '../../lib/strings';

  const gpu = $derived(live.now?.gpu);
  const apps = $derived(gpu?.state === 'awake' ? gpu.apps ?? [] : []);
  const line = $derived(
    gpu?.state === 'asleep' ? strings.gpuSleeps : gpu?.state === 'off' ? strings.gpuOffNotice : gpu?.state !== 'awake' || gpu.apps === null ? strings.noData : apps.length ? strings.gpuAppsWhy : strings.gpuAppsNone,
  );
  /** Shown at once; the next reading of the GPU can take half a minute. */
  let chosen = $state<Record<string, boolean>>({});
  const isIntel = (app: GpuApp) => (app.path !== null && chosen[app.path]) ?? app.intel;
  const choose = (path: string, intel: boolean) =>
    void controls.write('gpu-app', async () => {
      await ipc.setGpuChoice(path, intel);
      chosen[path] = intel;
    });
</script>

<Card title={strings.gpuApps} aside={gpu?.state === 'awake' ? strings.watts(gpu.power_w) : undefined}>
  <p>{line}</p>
  <ul>
    {#each apps as app (app.path ?? app.name)}
      {const intel = $derived(isIntel(app))}
      <li title={app.path}>
        <span>{app.name.replace(/\.exe$/i, '')}{#if intel}<small>{strings.gpuAppMoved}</small>{/if}</span>
        {#if app.path}{const path = $derived(app.path)}<button class="btn" onclick={() => choose(path, !intel)}>{intel ? strings.gpuAppBack : strings.gpuAppMove}</button>
        {:else}<em>{strings.gpuAppFixed}</em>{/if}
      </li>
    {/each}
  </ul>
</Card>

<style>
  p { margin-top: 6px; font-size: 13px; color: var(--sub); }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(340px, 1fr)); gap: 0 32px; margin-top: 4px; }
  li { display: flex; align-items: center; gap: 12px; min-height: 52px; }
  span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  small { display: block; font-size: 12px; color: var(--muted); }
  em { font-style: normal; font-size: 12px; color: var(--muted); }
</style>
