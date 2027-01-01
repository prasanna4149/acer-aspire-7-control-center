<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Rows from '../../lib/components/Rows.svelte';
  import { PART_INFO } from '../../lib/components/pages';
  import { batteryHealth, batteryState, chipName, gb, ghz, gpuRest, wh } from '../../lib/format';
  import type { System } from '../../lib/ipc';
  import { light } from '../../lib/stores/light.svelte';
  import { live } from '../../lib/stores/live.svelte';
  import { isNvidia, memoryGb } from '../../lib/stores/system';
  import { view, type Part } from '../../lib/stores/view.svelte';
  import { strings } from '../../lib/strings';
  import { makerName } from '../system/describe';

  let { part, system }: { part: Part; system: System | null } = $props();

  type Row = readonly [string, string | false | null | undefined];
  interface Facts { title: string; value: string; note: string; rows: Row[] }

  const facts: Facts = $derived.by(() => {
    const now = live.now;
    const fans = now?.fans;
    const gpu = now?.gpu?.state === 'awake' ? now.gpu : null;
    const asleep = gpuRest(now?.gpu);
    const battery = now?.battery ?? null;
    const degrees = (t: number | undefined) => (t === undefined ? strings.noData : `${t} °C`);
    const energy = (mwh: number | null | undefined) => mwh != null && `${wh(mwh)} Wh`;
    const gpuTemp = asleep ? asleep : degrees(fans?.gpu.temp_c);
    switch (part) {
      case 'cpu':
        return {
          title: system ? chipName(system.cpu.name) : strings.processor, value: degrees(fans?.cpu.temp_c), note: strings.temperature,
          rows: [
            [strings.load, now?.cpu && `${now.cpu.load_pct}%`],
            [strings.clock, now?.cpu && ghz(now.cpu.clock_mhz)],
            [strings.cores, system && String(system.cpu.cores.reduce((a, b) => a + b, 0))],
            [strings.threads, system && String(system.cpu.threads)],
            [strings.cpuFan, fans && strings.rpm(fans.cpu.fan_rpm)],
          ],
        };
      case 'gpu':
        return {
          title: chipName(system?.graphics.find(isNvidia)?.name ?? '') || strings.graphics, value: gpuTemp, note: strings.temperature,
          rows: [
            [strings.load, asleep ? asleep : gpu && `${gpu.load_pct}%`],
            [strings.clock, asleep ? asleep : gpu && ghz(gpu.clock_mhz)],
            [strings.gpuPower, asleep ? asleep : gpu && `${gpu.power_w.toFixed(1)} W`],
            [strings.gpuMemory, asleep ? asleep : gpu && `${gb(gpu.memory_used_mb)} / ${gb(gpu.memory_total_mb)} GB`],
            [strings.gpuFan, fans && strings.rpm(fans.gpu.fan_rpm)],
          ],
        };
      case 'cooling':
        return {
          title: strings.dualFan, value: fans ? strings.rpm(fans.cpu.fan_rpm) : strings.noData, note: strings.cpuFan,
          rows: [
            [strings.gpuFan, fans && strings.rpm(fans.gpu.fan_rpm)],
            [`CPU ${strings.duty.toLowerCase()}`, fans && `${fans.cpu.duty_pct}%`],
            [`GPU ${strings.duty.toLowerCase()}`, fans && `${fans.gpu.duty_pct}%`],
            ['CPU', degrees(fans?.cpu.temp_c)],
            ['GPU', gpuTemp],
          ],
        };
      case 'memory':
        return {
          title: system?.memory.sticks[0]?.kind ?? strings.memory, value: system ? `${memoryGb(system)} GB` : strings.noData, note: strings.installed,
          rows: [
            [strings.memoryUsed, now?.memory && `${gb(now.memory.used_mb)} GB`],
            [strings.speed, system?.memory.sticks[0] && strings.speedMts(system.memory.sticks[0].speed_mts)],
            ...(system?.memory.sticks ?? []).map((m, i): Row => [strings.slot(i + 1), `${m.size_gb} GB, ${makerName(m.maker)}`]),
            [strings.maximum, system && `${system.memory.max_gb} GB`],
          ],
        };
      case 'battery': {
        const health = batteryHealth(battery);
        return {
          title: strings.batteryLevel, value: battery ? `${battery.level_pct}%` : strings.noData, note: battery ? batteryState(battery) : '',
          rows: [
            [strings.stored, energy(battery?.stored_mwh)],
            [strings.current, energy(battery?.full_mwh)],
            [strings.whenNew, energy(battery?.design_mwh)],
            [strings.health, health !== null && `${health}%`],
            [strings.voltage, battery?.voltage_mv != null && `${(battery.voltage_mv / 1000).toFixed(1)} V`],
            [strings.chargeLimit, now?.charge_limit != null && `${now.charge_limit.on ? now.charge_limit.stop_pct : 100}%`],
          ],
        };
      }
      case 'lighting':
        return {
          title: strings.keyboardBacklight, value: strings.threeZones, note: light.summary,
          rows: [
            [strings.breathing, light.now.breathing !== null && (light.now.breathing ? strings.on : strings.off)],
            [strings.sleepTimer, light.now.sleep_s !== null && strings.sleepName(light.now.sleep_s)],
          ],
        };
    }
  });
  const info = $derived(PART_INFO[part]);
</script>

<article style:--part={info.colour}>
  <div class="kind"><info.Icon size={18} strokeWidth={1.75} />{strings.parts[part]}</div>
  <h2>{facts.title}</h2>
  <div class="value">{facts.value}<small>{facts.note}</small></div>
  <Rows rows={facts.rows} />
  <button class="btn primary" onclick={() => view.open(info.page)}>{strings.openPage(strings.titles[info.page])}<ArrowUpRight size={16} /></button>
</article>

<style>
  article { --ink: color-mix(in srgb, var(--part) 84%, var(--text)); --row: 44px; flex: 1; display: flex; flex-direction: column; padding: clamp(14px, 1.6vw, 28px); border: 1px solid var(--line); border-radius: var(--round); background: linear-gradient(147deg, color-mix(in srgb, var(--part) 9%, transparent), transparent 36%), var(--panel); }
  :global(:root[data-theme='light']) article { --ink: color-mix(in srgb, var(--part) 54%, #000); }
  .kind { display: flex; align-items: center; gap: 9px; margin-bottom: 14px; color: var(--ink); font: 13px var(--font-mono); }
  h2 { font-size: clamp(18px, 1.6vw, 27px); }
  .value { padding: clamp(20px, 4vh, 50px) 0; font: 700 clamp(28px, 2.9vw, 50px)/1.2 var(--font-title); letter-spacing: -0.046em; color: var(--ink); font-variant-numeric: tabular-nums; }
  small { display: block; margin-top: 6px; font: 12px/1.5 var(--font-body); letter-spacing: 0; color: var(--sub); }
  .btn { margin-top: 20px; }
</style>
