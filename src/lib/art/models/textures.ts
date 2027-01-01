/** Surfaces of the laptop model, drawn once and then placed in 3D by scene.ts. One unit is about 1 mm. */
import { TOTAL_WIDTH, keys } from '../keyboard';
import { box, c, circle, grad, grain, label, light, paint, path, rand, screw, setSeed, texture } from './pen';

/** The real laptop is 359.5 x 238 x 22.7 mm. */
export const WIDTH = 360;
export const DEPTH = 238;
/** Width of the metal edge around the open base. */
export const RIM = 5;
const [W, D, TAU] = [WIDTH, DEPTH, Math.PI * 2];
const KEY_FONT = '"Segoe UI"';

export interface Look {
  /** Accent colour of the power mode, as #rrggbb. */
  accent: string;
  /** Keyboard zone colours, left to right, as #rrggbb. */
  zones: [string, string, string];
  /** 0 (off) to 1. */
  brightness: number;
  /** The NVIDIA chip is drawn dark while it sleeps. */
  gpuAwake: boolean;
}

const kept = new Map<string, { key: string; surface: HTMLCanvasElement }>();
/** Draws a surface once, and again only when its `key` changes. */
function keep(name: string, key: string, make: () => HTMLCanvasElement): HTMLCanvasElement {
  const known = kept.get(name);
  if (known?.key === key) return known.surface;
  setSeed(41);
  const surface = make();
  kept.set(name, { key, surface });
  return surface;
}
/** A dark copy, for the sides under something that stands up. */
const darker = (surface: HTMLCanvasElement, share: number) =>
  texture(W, D, () => {
    c.filter = `brightness(${share})`;
    c.drawImage(surface, 0, 0, W, D);
  });

/** The surfaces, each drawn when it is first asked for. */
export function surfaces({ accent, zones, brightness, gpuAwake }: Look) {
  const lit = [...zones, brightness].join();
  const awake = String(gpuAwake);
  const art = {
    get cool() { return keep('cool', '', () => texture(W, D, coolingBase)); },
    get coolSide() { return keep('coolSide', '', () => darker(art.cool, 0.27)); },
    get pipes() { return keep('pipes', '', () => texture(W, D, pipes)); },
    get fan() { return keep('fan', accent, () => texture(84, 84, () => fanWheel(accent))); },
    get side() { return keep('side', '', () => texture(D - 30, 12, side)); },
    get rim() { return keep('rim', '', () => texture(W, D, rim)); },
    get board() { return keep('board', '', () => texture(W, D, board)); },
    get modules() { return keep('modules', awake, () => texture(W, D, () => modules(gpuAwake))); },
    get moduleSide() { return keep('moduleSide', awake, () => darker(art.modules, 0.42)); },
    get deck() { return keep('deck', lit + accent, () => texture(W, D, () => deck(zones, brightness, accent))); },
    get keys() { return keep('keys', lit, () => texture(W, D, () => keycaps(zones, brightness))); },
    get keySide() { return keep('keySide', lit, () => darker(art.keys, 0.3)); },
  };
  return art;
}

function metal() {
  box(0.4, 0.4, W - 0.8, D - 0.8, 7, grad(20, 0, 330, D, '#3d4149', '#25282e', '#17191e', '#2c2f36', '#1a1c21'), '#9ba1ad', 0.7);
  grain(4, 4, W - 8, D - 8);
}
/** The edge of the open base. */
function rim() {
  metal();
  c.globalCompositeOperation = 'destination-out';
  box(RIM, RIM, W - 2 * RIM, D - 2 * RIM, 4, '#000');
  c.globalCompositeOperation = 'source-over';
  box(RIM, RIM, W - 2 * RIM, D - 2 * RIM, 4, null, '#6d7480', 0.5);
}

const place = (key: (typeof keys)[number]) => {
  const unit = 336 / TOTAL_WIDTH;
  return { x: 13 + key.x * unit, y: 30 + key.row * 18.6, w: key.width * unit - 2.1, h: 16.2 };
};
function deck(zones: Look['zones'], brightness: number, accent: string) {
  metal();
  // Hinges and the line between them.
  for (const x of [13, 272]) box(x, 1.5, 75, 8, 1, grad(0, 1.5, 0, 9.5, '#020307', '#70747c', '#2b2e34', '#0e0f12'), '#0c0d10');
  path([92, 10.5, 268, 10.5], '#00000080', 0.5);
  path([92, 11.1, 268, 11.1], '#ffffff1c', 0.4);
  for (let j = 0; j < 4; j++) for (let i = 0; i < 168; i++) circle(i * 1.72 + 26 + (j % 2) * 0.86, 16 + j * 1.6, 0.5, '#07080b');
  label('A   S   P   I   R   E', 180, 6, 3.4, '#aeb3bf', 'center', '600', KEY_FONT);

  // The keyboard lies in a well; the light comes out between the keys.
  box(10.4, 27.4, 339.2, 115.2, 4.6, '#050608', '#5d626d', 0.5);
  path([14, 142.9, 346, 142.9], '#ffffff2e', 0.4);
  c.save();
  box(10.4, 27.4, 339.2, 115.2, 4.6, null);
  c.clip();
  for (const key of keys) {
    const { x, y, w, h } = place(key);
    const zone = zones[key.zone - 1]!;
    for (const [out, alpha] of [[2.6, 0.13], [1.7, 0.3], [0.9, 0.75]] as const) {
      c.globalAlpha = brightness * alpha;
      box(x - out, y - out, w + 2 * out, h + 2 * out, 2 + out / 2, zone);
    }
  }
  c.restore();
  // It also falls on the metal around it.
  c.save();
  c.globalAlpha = brightness;
  zones.forEach((zone, i) => {
    for (const [y, tall, alpha] of [[146, 34, 0.3], [22, 18, 0.22]] as const) {
      c.save();
      c.translate(67 + i * 113, y);
      c.scale(1, tall / 84);
      light(0, 0, 84, zone, alpha);
      c.restore();
    }
  });
  zones.forEach((zone, i) => path([13 + i * 113, 143.2, 121 + i * 113, 143.2], zone + '70', 0.5));
  c.restore();

  box(91, 151, 121, 77, 4, '#0c0d10', '#6f7580', 0.5);
  box(91.8, 151.8, 119.4, 75.4, 3.5, grad(96, 152, 206, 228, '#23262c', '#2c3037', '#202329'), '#08090b', 0.4);
  grain(93, 153, 117, 73);
  box(96.5, 156.5, 9, 9, 1.4, '#16181c', '#4c515b', 0.4);

  box(309, 197, 16, 19, 1, grad(309, 197, 325, 216, '#2d5bc4', '#17377e'), '#8fa4cd', 0.4);
  label('intel', 317, 202.5, 4.3, '#fff', 'center', '600', KEY_FONT);
  label('CORE', 317, 209, 3.6, '#fff', 'center', '600', KEY_FONT);
  box(327, 197, 19, 19, 1, '#0c0d10', '#7f868f', 0.4);
  box(327, 197, 19, 4.5, 0.8, '#84c41f');
  label('GEFORCE', 336.5, 205.4, 2.7, '#fff', 'center', '600', KEY_FONT);
  label('RTX', 336.5, 211, 5, '#fff', 'center', 'bold', KEY_FONT);
  // Power light in the colour of the mode.
  light(336, 20, 5, accent, 0.6);
  circle(336, 20, 1.2, accent);
  circle(343, 20, 1, '#8ac9ff');
}
function keycaps(zones: Look['zones'], brightness: number) {
  for (const key of keys) {
    const { x, y, w, h } = place(key);
    const zone = zones[key.zone - 1]!;
    box(x, y, w, h, 1.8, grad(x, y, x + w * 0.3, y + h, '#30333a', '#1b1d22', '#121317'), '#454952', 0.35);
    box(x + 1, y + 0.7, w - 2, h - 2.2, 1.5, grad(0, y, 0, y + h, '#ffffff12', '#ffffff05', '#ffffff00'));
    path([x + 1.6, y + 0.35, x + w - 1.6, y + 0.35], '#ffffff3d', 0.35);
    c.save();
    c.globalAlpha = brightness * 0.85;
    box(x, y, w, h, 1.8, null, zone, 0.4);
    if ('WASD'.includes(key.text) && key.text.length === 1) box(x + 0.9, y + 0.9, w - 1.8, h - 1.8, 1.2, zone + '26', zone, 0.6);
    c.restore();
    const ink = brightness > 0 ? '#f6f6fa' : '#8b8f98';
    if (key.text) label(key.text, x + w / 2, y + h * 0.48, key.text.length > 2 ? 3.3 : key.text.length > 1 ? 4 : 5, ink, 'center', '600', KEY_FONT);
    else box(x + w * 0.44, y + h * 0.62, w * 0.12, 0.6, 0.3, ink);
  }
}
export function chip(x: number, y: number, w: number, h: number, t = '') {
  box(x - 0.7, y - 0.4, w + 1.4, h + 1.5, 1, '#050609a3');
  box(x, y, w, h, 0.75, grad(x, y, x + w, y + h, '#30343c', '#111318', '#242832'), '#8b8f99', 0.25);
  circle(x + 1.3, y + 1.3, 0.4, '#899197');
  if (t) label(t, x + w * 0.5, y + h * 0.5, Math.min(2.8, w / 4), '#8e929a', 'center');
}
/** The green board, its small parts and the sockets. */
function board() {
  box(1, 1, W - 2, D - 2, 6, '#0b0e13');
  for (const x of [9, 264]) {
    box(x, 6, 87, 9, 2, '#050607');
    for (let j = 0; j < 45; j++) box(x + 2 + j * 1.85, 6, 1, 8, 0, '#3c3f46');
  }
  box(8, 16, 344, 129, 3, grad(0, 0, 360, 142, '#153d42', '#0c272e', '#12232c', '#123a46'), '#6d8a88', 0.5);
  c.save();
  c.clip();
  for (let i = 0; i < 460; i++) {
    const x = rand() * 360,
      y = rand() * 130 + 16,
      n = rand() * 12;
    path([x, y, x + 13, y, x + 13 + n, y + n, x + 35, y + n], ['#8bdede3d', '#b9deec3a', '#b6e5af45', '#060f17c7'][i % 4]!, 0.28);
    circle(x, y, 0.55, '#d9ae65');
  }
  for (let i = 0; i < 390; i++) {
    const x = rand() * 344 + 9,
      y = rand() * 129 + 16;
    box(x, y, 3, 1, 0, '#d8cdb9');
    box(x + 0.6, y, 1.8, 1, 0, rand() > 0.5 ? '#151719' : '#b5813f');
  }
  for (let i = 0; i < 22; i++) chip(11 + rand() * 324, 20 + rand() * 95, 10 + rand() * 7, 8 + rand() * 6);
  for (const x of [100, 198]) {
    box(x - 8, 38, 77, 71, 3, '#0d1117', '#5b636b', 0.6);
    for (let n = 0; n < 6; n++) chip(x - 4 + n * 11, 101, 9, 5);
    for (let n = 0; n < 10; n++) {
      box(x + 60, 46 + n * 5, 6, 4, 0.4, '#b9a585');
      box(x + 61, 46 + n * 5, 4, 4, 0, '#17191b');
    }
  }
  for (let k = 0; k < 16; k++) {
    box(40 + 17 * k, 123, 13, 11, 1, '#8d959a');
    chip(41 + 17 * k, 124, 11, 9, 'R15');
  }
  c.restore();
  for (const [x, y] of [[11, 11], [349, 11], [11, 227], [349, 227], [30, 142], [329, 142], [92, 82], [269, 79], [183, 35], [184, 113]] as const) screw(x, y, 1.8);
}
/** What stands up from the board: chips, memory, drives, battery and speakers. */
function modules(gpuAwake: boolean) {
  for (const gpu of [false, true]) {
    const [x, y] = [gpu ? 198 : 100, 46];
    const tone = gpu ? (gpuAwake ? '#6ecbff' : '#3f444f') : '#ff8a4d';
    box(x, y, 54, 50, 2, '#235748', '#d4b873', 0.55);
    for (let j = 0; j < 23; j++) for (const at of [2, 46]) box(x + 2 + j * 2.2, y + at, 0.75, 2, 0, '#e4bc58');
    box(x + 4, y + 5, 46, 40, 2, grad(x, y, x + 50, y + 45, '#b4b6ba', '#424954', '#e6eaee', '#5b606b'), '#8d929b', 0.5);
    box(x + 7, y + 8, 40, 34, 1, grad(x, y, x + 50, y + 45, '#2a2e37', '#0c0d11', '#1c1e23'), tone, 1);
    const ink = gpu && !gpuAwake ? '#858a95' : '#ffffff';
    label(gpu ? 'RTX' : 'intel', x + 27, y + 21, 8.5, ink, 'center', 'bold', KEY_FONT);
    label(gpu ? '4050' : 'CORE 5', x + 27, y + 31, 4.6, gpu && !gpuAwake ? '#858a95' : tone, 'center', 'bold', KEY_FONT);
  }
  for (const y of [47, 84]) {
    box(276, y, 70, 30, 1, grad(276, y, 346, y + 30, '#226b59', '#134437'), '#95b4a3', 0.4);
    for (let k = 0; k < 32; k++) box(277 + 2.1 * k, y + 27, 1.4, 3, 0, '#ecbb66');
    for (let k = 0; k < 4; k++) chip(278 + k * 17, y + 5, 14, 18, 'DDR4');
  }
  for (const [y, name, colour] of [[38, 'SAMSUNG', '#173d35'], [80, 'BIWIN', '#173250']] as const) {
    box(13, y, 75, 28, 1.7, colour, '#b49965');
    for (const [x, w] of [[16, 23], [42, 18], [63, 15]] as const) chip(x, y + 3, w, 22);
    box(17, y + 4, 47, 19, 0.7, '#b9bbbd');
    label(name, 20, y + 9, 4.9, '#1d1d21', 'left', 'bold', KEY_FONT);
    for (let k = 0; k < 36; k++) box(20 + k * 1.05, y + 13, 0.3 + rand() * 0.6, 7, 0, '#0f1013');
    screw(85, y + 14);
  }
  box(34, 148, 292, 79, 3.4, '#0b0c0f', '#7b808c', 0.6);
  for (let i = 0; i < 4; i++) {
    const x = 37 + 72 * i;
    box(x, 150, 70, 75, 2, grad(x, 150, x + 46, 232, '#2c3038', '#1a1c22', '#0c0e12'), '#3d4049', 0.5);
    path([x + 4, 153.5, x + 66, 153.5], '#545963', 0.5);
  }
  label('acer', 46, 175, 13, '#c9ccd4', 'left', 'italic bold');
  label('Li-ion battery', 46, 189, 4.8, '#c3c6cd', 'left', '600', KEY_FONT);
  label('52.5 Wh  /  15.8 V', 46, 197, 4.2, '#9ea2ac', 'left', '400', KEY_FONT);
  for (let j = 0; j < 7; j++) for (let k = 0; k < 20; k++) box(124 + k * 6, 170 + j * 3, rand() * 5.8, 1, 0, '#8a8c9478');
  for (const x of [8, 333]) {
    box(x + 1, 152, 18, 70, 3, '#0d0f13', '#4b515c', 0.5);
    for (let j = 0; j < 20; j++) path([x + 4, 156 + j * 3.3, x + 16, 156 + j * 3.3], '#2f333c', 1);
  }
}
function coolingBase() {
  // Finned radiators, nickel contact plates and centrifugal blower housings.
  for (let i = 0; i < 2; i++) {
    const x = i ? 304 : 56,
      x1 = i ? 205 : 100;
    box(x - 42, 35, 84, 16, 1, '#0b0d10', '#9b8e80');
    for (let j = 0; j < 48; j++) box(x - 41 + 1.73 * j, 35, 0.92, 15, 0, grad(0, 35, 0, 50, '#bd9e83', '#503823', '#a78058'));
    box(x - 43, 51, 86, 64, 7, grad(x, 51, x, 120, '#737880', '#212731', '#494c53'), '#afb1b5', 0.75);
    circle(x, 91, 44, grad(x - 32, 57, x + 37, 125, '#90949b', '#15171c', '#797e8a'), '#b1b3ba', 0.65);
    circle(x, 91, 41, '#07080a', '#191b22', 1.6);
    for (let j = 0; j < 4; j++) screw(x + (j % 2 ? 1 : -1) * 37, 55 + Math.floor(j / 2) * 53);
    box(x1, 65, 55, 62, 2, grad(x1, 65, x1 + 55, 125, '#777d82', '#171b20', '#a1a3a7'), '#b3bcc7');
    box(x1 + 3, 68, 49, 56, 2, '#17191d', '#888');
    for (let j = 0; j < 4; j++) screw(x1 + (j % 2 ? 50 : 5), 70 + Math.floor(j / 2) * 52);
  }
}
function pipes() {
  for (let k = 0; k < 3; k++) {
    let y = k * 9;
    for (const [w, col, offset] of [
      [10, '#090809', 1.4],
      [8.8, '#773816', 0],
      [7.3, '#b3531a', -0.3],
      [5.6, '#dd7c36', -0.6],
      [3.7, '#f9a45c', -1],
      [1.5, '#ffe0a8', -1.5],
      [0.5, '#fffaf0', -1.9],
    ] as const) {
      c.save();
      c.translate(0, offset);
      c.beginPath();
      c.moveTo(37, 38 + y * 0.52);
      c.lineTo(75 - y * 0.4, 38 + y * 0.52);
      c.bezierCurveTo(107 - y * 0.38, 38 + y * 0.52, 103 - y * 0.2, 84 + y, 133, 84 + y);
      c.lineTo(227, 84 + y);
      c.bezierCurveTo(257 + y * 0.2, 84 + y, 253 + y * 0.38, 38 + y * 0.52, 285 + y * 0.4, 38 + y * 0.52);
      c.lineTo(325, 38 + y * 0.52);
      paint(null, col, w);
      c.restore();
    }
  }
  for (let x of [155, 196]) box(x, 76, 8, 35, 1.4, grad(x, 76, x + 8, 76, '#211b19', '#bea68a', '#644d3b', '#211d1a'), '#3c2921');
}
function fanWheel(accent: string) {
  c.translate(42, 42);
  const ink = grad(-9, -11, 8, -35, '#20222a', '#9098a0', '#373e49', '#a3abb7', '#20272f');
  for (let j = 0; j < 38; j++) {
    c.rotate(TAU / 38);
    c.beginPath();
    c.moveTo(-1, -12);
    c.quadraticCurveTo(-6, -26, 6, -38);
    c.lineTo(11, -37);
    c.quadraticCurveTo(-3, -26, 1.1, -12);
    c.closePath();
    paint(ink, '#12151a', 0.5);
  }
  circle(0, 0, 13.8, grad(-10, -14, 9, 12, '#787e87', '#222630', '#11141a'), '#06070c', 1);
  circle(0, 0, 10, null, '#868b91', 0.45);
  circle(0, 0, 4, '#abaeac', '#0c0d15', 0.7);
  circle(0, 0, 38.7, null, accent + '55', 3);
  circle(0, 0, 38.7, null, accent, 1.3);
}
/** The plain cut-outs in the left and right side. */
function side() {
  for (let j = 0; j < 20; j++) box(8 + 3.2 * j, 2.5, 1.9, 6, 0.9, '#040507', '#4a4e57', 0.25);
  for (const [x, w] of [[92, 15], [114, 15], [140, 17]] as const) box(x, 3, w, 5.4, 1, '#030406', '#7d828c', 0.45);
  circle(176, 5.7, 2.9, '#030406', '#7d828c', 0.5);
}
