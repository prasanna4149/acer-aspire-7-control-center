import type { Battery, System } from '../../lib/ipc';
import { wh } from '../../lib/format';

/** Some memory reports a maker number instead of a name. */
export const makerName = (maker: string) => (/^(0x)?[0-9A-F]{4,}$/i.test(maker) || !maker ? 'Unknown maker' : maker);

/** Plain text for "Copy details". No serial numbers, user name or computer name. */
export function describe(s: System, battery: Battery | null): string {
  const lines = [
    `${s.maker} ${s.model}`,
    `BIOS: ${s.bios}`,
    `Windows: ${s.windows}`,
    `Processor: ${s.cpu.name.trim()}`,
    ...s.graphics.map((g) => `Graphics: ${g.name}, driver ${g.driver}`),
    ...s.memory.sticks.map((m) => `Memory: ${m.size_gb} GB ${m.kind} ${m.speed_mts} MT/s, ${makerName(m.maker)} ${m.part}`),
    ...s.drives.map((d) => `Drive: ${d.name}, ${d.size_gb} GB`),
  ];
  if (s.display) lines.push(`Display: ${s.display.width} x ${s.display.height}, up to ${s.display.rates.at(-1) ?? s.display.refresh_hz} Hz`);
  if (battery?.full_mwh && battery.design_mwh) {
    lines.push(`Battery: ${wh(battery.full_mwh)} of ${wh(battery.design_mwh)} Wh`);
  }
  return lines.join('\n');
}
