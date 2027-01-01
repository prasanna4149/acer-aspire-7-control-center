/** The external mouse and keyboard as turnable 3D models. The mouse shows its real colours, standing still. */
import type { Rgb } from '../../ipc';
import type { Shot } from './scene';

const { sin, cos, PI, abs, min, max, sqrt } = Math;
type P = readonly [number, number];
type Ink = string | CanvasGradient;
let c: CanvasRenderingContext2D;
let [u, v, s, t] = [1, 0, 1, 0];

/** Colours of the light on the mouse, spread over it. None: the light is off. */
let lights: readonly Rgb[] = [];

export function drawDevice(ctx: CanvasRenderingContext2D, device: 'mouse' | 'keyboard', shot: Shot, colours: readonly Rgb[] = []): void {
  c = ctx;
  lights = colours;
  c.save();
  place(device, shot);
  if (device === 'mouse') mouse();
  else keyboard();
  c.restore();
}

/** Where the eight buttons of the mouse are on the canvas, in the order of its settings. */
export function mouseButtons(shot: Shot): P[] {
  const { scale, x, y } = fit('mouse', shot);
  const wheel = pos(0, -44, height(-44) + 5);
  const spots = [top(-16, -40), wheel, top(16, -40), surface(-1.02, 1.5), surface(-1.02, -11.5), pos(0, -16.5, height(-21) + 1), pos(0, -25.6, height(-21) + 1), top(-27, -47)];
  return spots.map(([a, b]) => [x + a * scale, y + b * scale]);
}

function place(device: 'mouse' | 'keyboard', shot: Shot) {
  const { scale, x, y } = fit(device, shot);
  c.translate(x, y);
  c.scale(scale, scale);
}
function fit(device: 'mouse' | 'keyboard', shot: Shot) {
  [u, v, s, t] = [cos(shot.yaw), sin(shot.yaw), sin(shot.pitch), cos(shot.pitch)];
  const [x, y, z] = device === 'mouse' ? [69, 126, 32] : [294, 104, 22];
  const scale = min((shot.width * 0.88) / (x * abs(u) + y * abs(v)), (shot.height * 0.83) / ((y * abs(u) + x * abs(v)) * s + z * t));
  return { scale, x: shot.width / 2, y: shot.height / 2 + scale * z * t * 0.42 };
}
function pos(x: number, y: number, z = 0): P {
  return [x * u - y * v, (x * v + y * u) * s - z * t];
}
function face(pts: P[], color: string, edge: string | null = color, weight = 0.35) {
  c.beginPath();
  for (const q of pts) c.lineTo(...q);
  c.closePath();
  c.fillStyle = color;
  c.fill();
  if (edge) {
    c.strokeStyle = edge;
    c.lineWidth = weight;
    c.stroke();
  }
}
function stroke(pts: P[], color: string, w: number) {
  c.lineJoin = c.lineCap = 'round';
  c.beginPath();
  for (const pt of pts) c.lineTo(...pt);
  c.strokeStyle = color;
  c.lineWidth = w;
  c.stroke();
}
function plane(x: number, y: number, z: number, fn: () => void) {
  c.save();
  c.translate(...pos(x, y, z));
  c.transform(u, v * s, -v, u * s, 0, 0);
  fn();
  c.restore();
}
function box(x: number, y: number, w: number, h: number, r: number, col: Ink, line?: string | null) {
  c.beginPath();
  c.roundRect(x, y, w, h, r);
  c.fillStyle = col;
  c.fill();
  if (line) {
    c.lineWidth = 0.42;
    c.strokeStyle = line;
    c.stroke();
  }
}
function ramp(y: number, h: number, ...cols: string[]) {
  let g = c.createLinearGradient(0, y, 0, y + h);
  cols.forEach((col, i) => g.addColorStop(i / (cols.length - 1), col));
  return g;
}
function stamp(str: string, x: number, y: number, size: number, color: Ink) {
  c.font = 'bold ' + size + 'px Arial';
  c.textAlign = 'center';
  c.textBaseline = 'middle';
  c.fillStyle = color;
  c.fillText(str, x, y);
}
function shadow(w: number, h: number, z: number) {
  c.save();
  c.translate(...pos(0, 1, z));
  c.transform(u, v * s, -v, u * s, 0, 0);
  c.scale(w, h);
  let g = c.createRadialGradient(0, 0, 0.17, 0, 0, 1);
  g.addColorStop(0, '#000a');
  g.addColorStop(0.65, '#0005');
  g.addColorStop(1, '#0000');
  c.fillStyle = g;
  c.fillRect(-1, -1, 2, 2);
  c.restore();
}
function cable(x: number, y: number, z: number, sign = 1) {
  let p = pos(x, y, z),
    a = pos(x, y - 55, z),
    b = pos(x + sign * 115, y - 41, z),
    d = pos(x + sign * 110, y - 182, z);
  c.save();
  c.beginPath();
  c.moveTo(...p);
  c.bezierCurveTo(...a, ...b, ...d);
  for (let [w, col] of [
    [4.2, '#0008'],
    [3.5, '#111216'],
    [2.6, '#2e3034'],
    [1.9, '#16171b'],
  ] as const) {
    c.strokeStyle = col;
    c.lineWidth = w;
    if (w < 2) c.setLineDash([0.7, 0.75]);
    c.stroke();
  }
  c.restore();
}
const keys: (readonly [number, number, number, string, number, number])[] = [];
(
  [
    ['Esc 1 2 3 4 5 6 7 8 9 0 - = Back', [...Array(13).fill(1), 2]],
    ['Tab Q W E R T Y U I O P [ ] \\', [1.5, ...Array(12).fill(1), 1.5]],
    ["Caps A S D F G H J K L ; ' Enter", [1.75, ...Array(11).fill(1), 2.25]],
    ['Shift Z X C V B N M , . / Shift', [2.25, ...Array(10).fill(1), 2.75]],
    ['Ctrl Win Alt ANT Alt Fn Menu Ctrl', [1.25, 1.25, 1.25, 6.25, 1.25, 1.25, 1.25, 1.25]],
  ] as [string, number[]][]
).forEach(([row, widths], i) => {
  let left = -142.5;
  row.split(' ').forEach((name, j) => {
    const w = widths[j]! * 19;
    keys.push([left + w / 2, (i - 2) * 19, w, name, i, j]);
    left += w;
  });
});
function keyboard() {
  const hue = (x: number) => ((x / 285) * 300 + 460) % 360;
  shadow(220, 82, -6);
  cable(0, -48, 6, -1);
  for (let z = 0; z <= 13; z++)
    plane(0, 0, z, () => box(-147, -52, 294, 104, 4, z === 0 ? '#07080a' : z > 11 ? '#3e4147' : '#131418', z === 13 ? '#908d8c' : null));
  plane(0, 0, 13.2, () => {
    box(-144, -49, 288, 98, 2, '#07080b');
    let g = c.createLinearGradient(-144, 0, 144, 0);
    for (let i = 0; i <= 24; i++) g.addColorStop(i / 24, 'hsl(' + hue(i * 12 - 144) + ' 100% 58%)');
    c.globalAlpha = 0.88;
    c.shadowColor = '#9373ff';
    c.shadowBlur = 7;
    box(-143, -48, 286, 96, 2, g);
  });
  for (const [x, y, w, name, i, j] of [...keys].sort((a, b) => v * (a[0] - b[0]) + u * (a[1] - b[1]))) {
    let k = w / 2 - 1.05,
      h = 18,
      depth = 6 + (i === 0 ? 1.6 : 0),
      z = 13.5;
    const led = 'hsl(' + hue(x) + ' 98% 69%)',
      off = '#aaaeb6';
    const top = (
      [
        [1, 1],
        [-1, 1],
        [-1, -1],
        [1, -1],
      ] as const
    ).map(([a, b]) => pos(x + a * (k - 1), y + b * 7.4, z + depth));
    const low = (
      [
        [1, 1],
        [-1, 1],
        [-1, -1],
        [1, -1],
      ] as const
    ).map(([a, b]) => pos(x + a * (k + 0.48), y + b * 8.92, z));
    for (let n = 0; n < 4; n++) {
      const m = (n + 1) % 4;
      face([low[n]!, low[m]!, top[m]!, top[n]!], ['#131315', '#18191e', '#111116', '#101015'][n]!, null);
    }
    plane(x, y, z + depth, () => {
      box(1 - k, -7.6, (k - 1) * 2, 15.2, 1.3, ramp(-8, 16, '#3e3f46', '#232429', '#303036'), '#595a60');
      {
        c.globalAlpha = 0.16;
        box(1 - k, -7.6, (k - 1) * 2, 15.2, 1.3, led);
        c.globalAlpha = 1;
      }
      const size = name.length > 1 ? (name === 'ANT' ? 5 : 4.2) : 6.3;
      stamp(name, 0, -0.6, size, off);
      {
        c.globalAlpha = 1;
        c.shadowColor = led;
        c.shadowBlur = 5;
        stamp(name, 0, -0.6, size, led);
        c.shadowBlur = 0;
        c.globalAlpha = 1;
      }
      if (i === 0 && j > 0 && j < 13) stamp('F' + j, 0, 4.4, 2.7, off);
      if (name === 'ANT') stamp('ESPORTS', 0, 3.2, 2.4, off);
    });
  }
}
// The shape of the mouse: how wide and how high it is along its length.
const radius = (y: number) =>
  (30 + 2.5 * cos((y - 30) * 0.071)) * (y > 23 ? sqrt(max(0.000001, 1 - ((y - 23) / 39) ** 2)) : y < -55 ? 1 - 0.025 * (-55 - y) : 1);
const height = (y: number) => 16 + 24 * Math.pow(max(0, 1 - ((y - 10) / (y < 10 ? 82 : 53)) ** 2), 0.73);
const surface = (a: number, y: number) => pos(radius(y) * sin(a), y, 1 + (height(y) - 1) * Math.pow(max(0, cos(a)), 0.64));
const top = (x: number, y: number) => surface(Math.asin(max(-0.999, min(0.999, x / radius(y)))), y);
function led(y: number, k: number): string {
  if (!lights.length) return '#26282e';
  const at = ((((y + 60) / 122 + 0.42 * k) % 1) + 1) * lights.length;
  const [a, b] = [lights[Math.floor(at) % lights.length]!, lights[(Math.floor(at) + 1) % lights.length]!];
  return `rgb(${a.map((part, i) => Math.round(part + (b[i]! - part) * (at % 1))).join()})`;
}
function mouse() {
  shadow(51, 88, -4);
  cable(0, -57, 11, -1);
  const pieces: [number, P[], string][] = [];
  for (let y = -61; y < 62; y += 1.5) {
    const yy = min(62, y + 1.5);
    for (let j = -26; j < 26; j++) {
      let a = (j * PI) / 52,
        b = ((j + 1) * PI) / 52,
        d = (a + b) / 2,
        ac = abs(d),
        x = radius(y) * sin(d),
        z = height(y) * cos(d);
      const f: [P, P, P, P] = [surface(a, y), surface(b, y), surface(b, yy), surface(a, yy)];
      if ((f[1][0] - f[0][0]) * (f[3][1] - f[0][1]) - (f[1][1] - f[0][1]) * (f[3][0] - f[0][0]) < 0) continue;
      let shine =
        Math.exp(-((d + 0.43) ** 2) * 6 - ((y - 2) / 43) ** 2) * 29 + 19 * Math.exp(-((d - 0.82) ** 2) * 8 - ((y - 15) / 53) ** 2);
      let L = 12 + 19 * cos(d) + shine + 10 * Math.exp(-(((y + 51) / 30) ** 2)) - max(0, y - 44) * 0.52;
      if (y < -11 && abs(x) < (y < -27 ? 6.4 : 4.8)) L = 7;
      if (y < -19 && ac > 1.02) L *= 0.62;
      if (y < -16 && ac > 1.15 && ac < 1.47 && j < 0 && y % 9 < -6) L += 12;
      L = Math.round(L);
      pieces.push([(x * v + y * u) * t + z * s, f, 'rgb(' + L + ',' + (L + 1) + ',' + (L + 4) + ')']);
    }
  }
  const front: P[] = [];
  for (let j = -26; j <= 26; j++) front.push(surface((j * PI) / 52, -61));
  face(front, '#111114');
  pieces.sort((a, b) => a[0] - b[0]).forEach(([, q, col]) => face(q, col, col, 0.62));
  for (let sign of [-1, 1]) {
    let last: P | null = null;
    for (let y = -61; y <= 62; y++) {
      let r = 0.98 - 0.31 * max(0, min(1, (y + 32) / 11)) + 0.67 * max(0, min(1, (y + 2) / 49));
      if (sign * v < -0.46 && r > 1.1 && abs(u) < 0.9) {
        last = null;
        continue;
      }
      const p = surface(sign * r, y);
      if (last) {
        stroke([last, p], '#090a0d', 2.45);
        c.save();
        c.shadowBlur = lights.length ? 6 : 0;
        c.shadowColor = led(y, sign);
        stroke([last, p], led(y, sign), 1.36);
        c.restore();
      }
      last = p;
    }
  }
  if (v < 0.36) {
    for (let j = 0; j < 2; j++) {
      let y = -17 + j * 13;
      const shape = [surface(-0.91, y), surface(-0.91, y + 11), surface(-1.13, y + 11), surface(-1.13, y)];
      face(shape, '#323337', '#07080c', 1.3);
      stroke(shape.slice(0, 2), '#707176', 0.5);
    }
    for (let j = 0; j < 3; j++) {
      let y = -42 + 4 * j;
      stroke([surface(-1.13, y), surface(-1.28, y + 1)], led(y, 1), 1.5);
    }
  }
  for (let b = -1; b <= 1; b += 2)
    stroke(
      Array.from({ length: 22 }, (_, j) => top(b * (5.7 - j * 0.07), -60 + j * 2.19)),
      '#08090a',
      0.86,
    );
  plane(0, -44, height(-44) + 3, () => {
    box(-6, -12, 12, 24, 4, '#08080a');
    box(-5.2, -10, 10.4, 20, 4, ramp(-10, 20, '#760408', '#ff302a', '#c0090f', '#4d0505'));
    box(-3.6, -10, 7.2, 20, 2, '#161619');
    for (let i = -9; i <= 8; i += 1.75) box(-3.4, i, 6.8, 0.85, 0.2, '#48484a');
  });
  plane(0, -21, height(-21) + 1, () => {
    box(-4.4, -10, 8.8, 20, 1.8, '#070709');
    for (let i = 0; i < 2; i++) {
      box(-3.6, -9 + i * 9.1, 7.2, 8.6, 1, ramp(-8 + i * 9, 9, '#454548', '#18181b'), '#525255');
      stamp(i ? '−' : '+', 0, -4.6 + i * 9.1, 4.6, '#adadb1');
    }
  });
  plane(0, 19, height(19) + 0.5, () => {
    c.transform(1, -0.02, -0.16, 1.05, 0, 0);
    let g = c.createLinearGradient(-10, 0, 10, 0);
    for (let i = 0; i <= 5; i++) g.addColorStop(i / 5, led(i * 14 + 15, 1));
    c.shadowBlur = lights.length ? 5 : 0;
    c.shadowColor = led(20, 1);
    stamp('ANT', 0, -2, 8, g);
    stamp('ESPORTS', 0, 3.5, 4.6, g);
  });
}
