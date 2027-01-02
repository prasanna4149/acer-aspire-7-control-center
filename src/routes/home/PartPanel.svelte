<script lang="ts">
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Rows from '../../lib/components/Rows.svelte';
  import { PART_INFO } from '../../lib/components/pages';
  import { batteryHealth, batteryState, batteryTime, chipName, gb, ghz, gpuRest, wh } from '../../lib/format';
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
    const degrees = (t: number | null | undefined) => (t == null ? strings.noData : `${t} °C`);
    const energy = (mwh: number | null | undefined) => mwh != null && `${wh(mwh)} Wh`;
    const gpuTemp = asleep ? asleep : degrees(fans?.gpu.temp_c);
    switch (part) {
      case 'cpu':
        return {
          title: system ? chipName(system.cpu.name) : strings.processor, value: degrees(fans?.cpu.temp_c), note: strings.temperature,
          rows: [
            [strings.load, now?.cpu && `${now.cpu.load_pct}%`],
            [strings.clock, now?.cpu && ghz(now.cpu.clock_mhz)],
            [strings.cpuPower, now?.cpu?.power_w != null && strings.watts(now.cpu.power_w)],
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
            [strings.gpuPower, asleep ? asleep : gpu && strings.watts(gpu.power_w)],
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
            ...(batteryTime(now) ? [[strings.timeLeft, batteryTime(now).replace('about ', '').replace(' left', '')] as const] : []),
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
            [strings.effect, light.now.effect ? strings.effects[light.now.effect].name : light.now.breathing !== null && (light.now.breathing ? strings.breathe.name : strings.still.name)],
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
  article { --row: 40px; flex: 1; display: flex; flex-direction: column; min-height: 0; padding: var(--pad); border-radius: var(--round); background: radial-gradient(ellipse 90% 45% at 80% 0, color-mix(in srgb, var(--part) 14%, transparent), transparent), var(--panel); box-shadow: var(--lift); overflow: auto; }
  .kind { display: flex; align-items: center; gap: 8px; margin-bottom: 8px; font-size: 13px; color: var(--sub); }
  .kind :global(svg) { color: color-mix(in srgb, var(--part) 84%, var(--text)); }
  :global(:root[data-theme='light']) .kind :global(svg) { color: color-mix(in srgb, var(--part) 54%, #000); }
  h2 { font-size: 20px; }
  .value { padding: clamp(16px, 4vh, 40px) 0; font: 600 44px/1 var(--font-num); font-variant-numeric: tabular-nums; white-space: nowrap; }
  small { display: block; margin-top: 8px; font: 12px/1.5 var(--font-body); color: var(--sub); white-space: normal; }
  article > :global(dl) { flex: 1; max-height: 340px; }
  .btn { flex: none; margin-top: auto; }
</style>
