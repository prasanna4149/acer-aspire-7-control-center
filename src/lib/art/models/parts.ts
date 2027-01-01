/** One part of the laptop on its own: chip, memory or battery. */
import type { Shot } from './scene';
import { MONO, RATIO, box, c, circle, grad, label, light, path, rand, screw, setSeed, texture, usePen } from './pen';
import { chip } from './textures';

export type SinglePart = 'cpu' | 'gpu' | 'memory' | 'battery';
const { PI, sin, cos } = Math;
const cache = new Map<string, HTMLCanvasElement[]>();

function build(part: SinglePart, level: number): HTMLCanvasElement[] {
  const key = part === 'battery' ? part + level : part;
  const known = cache.get(key);
  if (known) return known;
  setSeed(424);
  const made =
    part === 'memory'
      ? [texture(322, 94, () => ramModule(0)), texture(322, 94, () => ramModule(1))]
      : part === 'battery'
        ? [texture(336, 136, () => batteryMap(level))]
        : [texture(210, 210, () => silicon(part === 'gpu', false)), texture(210, 210, () => silicon(part === 'gpu', true))];
  if (part === 'battery') for (const old of cache.keys()) if (old.startsWith(part)) cache.delete(old);
  cache.set(key, made);
  return made;
}

/** `level` is the battery charge in percent. */
export function drawPart(
  ctx: CanvasRenderingContext2D,
  part: SinglePart,
  { width: w, height: h, yaw, pitch, zoom }: Shot,
  level = 0,
): void {
  const items = build(part, level);
  const ram = part === 'memory',
    bat = part === 'battery',
    ww = items[0]!.width / RATIO,
    hh = items[0]!.height / RATIO;
  const u = cos(yaw),
    v = sin(yaw),
    sn = sin(pitch),
    cs = cos(pitch);
  const hei = ram ? 86 : bat ? 24 : 40;
  const scale =
    Math.min(
      (w * 0.77) / (Math.abs(u) * ww + Math.abs(v) * hh + 24),
      (h * 0.79) / ((Math.abs(v) * ww + Math.abs(u) * hh) * sn + hei * cs),
    ) * zoom;
  const origin = (x: number, y: number, z: number) =>
    [w / 2 + (x * u - y * v) * scale, h * 0.48 + ((x * v + y * u) * sn - (z - hei / 2) * cs) * scale] as const;
  function on(z: number, draw: () => void) {
    ctx.save();
    ctx.translate(...origin(0, 0, z));
    ctx.transform(scale * u, scale * v * sn, -scale * v, scale * u * sn, 0, 0);
    usePen(ctx);
    draw();
    ctx.restore();
  }
  on(-27, () => {
    ctx.scale(ww * 0.74, hh * 0.8);
    const g = ctx.createRadialGradient(0, 0, 0, 0, 0, 1);
    g.addColorStop(0, '#0000009a');
    g.addColorStop(0.6, '#0004');
    g.addColorStop(1, '#0000');
    circle(0, 0, 1, g);
  });
  function face(tex: HTMLCanvasElement, z: number, th: number, colour: string, x = 0, y = 0, edge = 0) {
    const b = ww / 2 - edge,
      d = hh / 2 - edge;
    for (let k = th; k > 0; k -= 0.65)
      on(z - k, () => box(x - b, y - d, 2 * b, 2 * d, 3, k < 2 ? '#858990' : k > th - 2 ? '#0a0c0e' : colour));
    on(z, () => {
      ctx.drawImage(tex, x - ww / 2, y - hh / 2, ww, hh);
      ctx.save();
      box(x - b, y - d, 2 * b, 2 * d, 3, null);
      ctx.clip();
      const off = 100 * v;
      const reflection = grad(
        -ww / 2 + off,
        -hh / 2,
        ww / 2 + off,
        hh / 2,
        '#ffffff00',
        '#ffffff1c',
        '#ffffff00',
        '#ffffff00',
        '#ffffff11',
      );
      box(x - b, y - d, 2 * b, 2 * d, 3, reflection);
      ctx.restore();
    });
  }
  if (bat) face(items[0]!, 18, 21, '#15191f');
  else if (ram) {
    face(items[1]!, 0, 6, '#123327', -8, 28);
    face(items[0]!, 84, 6, '#143e2d', 8, -28);
  } else {
    face(items[0]!, 0, 7, '#1b382d');
    on(2, () => {
      c.save();
      c.setLineDash([2, 4]);
      for (let i of [-1, 1])
        for (let j of [-1, 1]) {
          let dx = (-v * cs * 23) / sn,
            dy = (-u * cs * 23) / sn;
          path([i * 77, j * 77, i * 77 + dx, j * 77 + dy], '#fff7', 0.5);
        }
      c.restore();
    });
    face(items[1]!, 35, 10, '#3b3d42', 0, 0, 26);
  }
}
function silicon(gpu: boolean, die: boolean) {
  const tone = gpu ? '#66c8ff' : '#ff874b',
    size = 210;
  if (!die) {
    box(0, 0, size, size, 5, grad(0, 0, 210, 210, '#326657', '#16372e', '#235546', '#0c2826'), '#9cbea5', 1.1);
    for (let k = 0; k < 4; k++) {
      c.save();
      c.translate(105, 105);
      c.rotate((k * PI) / 2);
      c.translate(-105, -105);
      for (let j = 0; j < 64; j++) {
        const x = 8 + 3 * j,
          y = 6 + rand() * 4;
        path([x, y, x, 10 + rand() * 9, x + 9, 30, x + 9, 39], '#cde3937a', 0.44);
        circle(x, y, 0.9, '#dabd6f');
      }
      for (let j = 0; j < 18; j++) {
        const x = 20 + 9.5 * j;
        if (j % 5 === 0) continue;
        box(x, 14, 6.6, 11, 1.1, '#191d17', '#688065');
        box(x + 0.8, 15, 5, 9, 0.4, '#ad8257');
        box(x + 0.8, 15, 5, 2, 0.3, '#f3d9ab');
        box(x + 0.8, 22, 5, 2, 0.3, '#eee0c3');
      }
      c.restore();
    }
    box(27, 27, 156, 156, 5, '#111615', '#a1a097');
    for (let i = 0; i < 43; i++) for (let j = 0; j < 43; j++) circle(31 + i * 3.5, 31 + j * 3.5, 0.97, '#cda970');
    return;
  }
  const slab = grad(26, 32, 164, 184, '#1a1d22', '#a8afb2', '#525962', '#d0d5d7', '#404850', '#181c23');
  box(26, 26, 158, 158, 4, slab, '#d4d8d8', 0.7);
  box(31, 31, 148, 148, 2, '#090c10', '#2e3336', 1);
  const b = grad(29, 27, 187, 190, '#252e38', '#18202d', '#0a0c15', '#1b1a1e');
  box(36, 36, 138, 138, 2, b, tone, 1.1);
  for (let i = 0; i < 14; i++)
    for (let j = 0; j < 14; j++) {
      const x = 38 + i * 9.6,
        y = 38 + j * 9.6;
      box(x, y, 8.55, 8.55, 0.35, tone + (rand() > 0.65 ? '20' : '0b'), tone + '38', 0.33);
      for (let f = 0; f < 3; f++) box(x + 0.5, y + f * 2.4 + 0.7, 7.4, 1.7, 0, '#1119237c');
    }
  light(100, 100, 82, '#060709', 1);
  label(gpu ? 'RTX' : 'intel', 105, 92, 32, '#ffffff', 'center', 'bold');
  label(gpu ? '4 0 5 0' : 'C O R E   5', 105, 121, 12, tone, 'center');
  label(gpu ? 'NVIDIA  /  LAPTOP GPU' : '210H  /  8 CORES', 105, 154, 6.2, '#d5dce4', 'center', '400', MONO);
}
function ramModule(n: number) {
  box(0, 0, 322, 94, 3, grad(0, 0, 322, 90, '#2d6352', '#092820', '#214940'), '#90ba87', 0.75);
  for (let j = 0; j < 136; j++) {
    const x = 5 + j * 2.3;
    path([x, 86, x, 79, x + (rand() - 0.5) * 12, 68, x, 10], '#a8c69866', 0.38);
    if (j !== 77 && j !== 78) box(x, 86, 1.8, 8, 0, grad(0, 86, 0, 94, '#d4a255', '#ffe6a6', '#b78e43'));
  }
  for (let i = 0; i < 8; i++) {
    const x = 9 + i * 38.5;
    chip(x, 17, 33, 57, '');
    for (let j = 0; j < 5; j++) {
      box(x + j * 6.5, 8, 4, 3.7, 0.4, '#e6c48a');
      circle(x + 5 + j * 6, 80, 0.67, '#ddb46a');
    }
    label('DDR4', x + 16, 45, 5, '#a09d9b', 'center');
  }
  box(94, 20, 136, 50, 1.4, '#d2d6d5');
  label(n ? 'DDR4   /   16 GB' : 'SK hynix    /   8 GB', 101, 30, 8, '#1c1d1f');
  for (let j = 0; j < 82; j++) box(103 + j * 1.41, 37, 0.4 + rand() * 1.05, 15, 0, '#20262c');
  label('SO-DIMM      3200 MT/s', 101, 61, 6.4, '#2b2c2d', 'left', '400', MONO);
}
function batteryMap(level: number) {
  box(0, 0, 336, 136, 6, '#0c0f14', '#5a626b', 1);
  for (let i = 0; i < 4; i++) {
    const x = i * 82 + 5;
    box(x, 7, 79, 122, 4, grad(x, 7, x + 60, 128, '#343940', '#1e2128', '#111319', '#252931'), '#555c66');
    box(x + 3, 10, 73, 116, 2, null, '#0d0e12', 0.75);
    for (let k = 0; k < 4; k++) path([x + 9, 117 - k * 4, x + 70, 117 - k * 4], '#292d34', 0.9);
    box(x + 9, 16, 60, 2, 0.7, '#65696f');
    box(x + 9, 16, 60 * Math.max(0, Math.min(1, level / 25 - i)), 2, 0.7, '#5de0a9');
  }
  for (let x of [5, 331]) for (let y of [5, 131]) screw(x, y, 2.5);
  label('acer', 20, 45, 20, '#e1e4e8', 'left', 'italic bold');
  label('Li-ion', 20, 69, 12, '#d0d6d7');
  label('15.8 V', 20, 83, 6, '#c7cdd5');
  label('RECHARGEABLE BATTERY', 106, 37, 6.8, '#e3e6e9');
  label('DESIGN   52.5 Wh', 106, 50, 5.25, '#babec4', 'left', '400', MONO);
  for (let i = 0; i < 98; i++) box(107 + i * 1.27, 60, 0.25 + rand(), 18, 0, '#cfd3d6');
  label('ASPIRE    A715-79G', 106, 88, 5.6, '#aaaeb3', 'left', '400', MONO);
  label('Li-ion', 289, 62, 10, '#d4d9dd', 'center');
  label('4  CELLS', 289, 76, 4.6, '#b7c3c8', 'center');
}
