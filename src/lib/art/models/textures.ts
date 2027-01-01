/** Surfaces of the laptop model, drawn once and then placed in 3D by scene.ts. One unit is about 1 mm. */
import { TOTAL_WIDTH, keys } from '../keyboard';
import { box, c, circle, grad, grain, label, light, paint, path, rand, screw, setSeed, texture } from './pen';

export const WIDTH = 360;
export const DEPTH = 232;
export const SCREEN = 218;
const [W, D, TAU, PI, sin] = [WIDTH, DEPTH, Math.PI * 2, Math.PI, Math.sin];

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
type Name = 'cool' | 'shadow' | 'pipes' | 'side' | 'board' | 'deck' | 'fan' | 'screen';
export type Surfaces = Record<Name, HTMLCanvasElement>;

let hue = '';
let zones: Look['zones'] = ['', '', ''];
let brightness = 0;
let gpuAwake = true;
let fixed: Pick<Surfaces, 'cool' | 'shadow' | 'pipes' | 'side'> | undefined;
let made: { key: string; surfaces: Surfaces } | undefined;

export function surfaces(look: Look): Surfaces {
  const key = [look.accent, ...look.zones, look.brightness, look.gpuAwake].join();
  if (made?.key === key) return made.surfaces;
  setSeed(41);
  hue = look.accent;
  zones = look.zones;
  brightness = look.brightness;
  gpuAwake = look.gpuAwake;
  if (!fixed) {
    const cool = texture(W, D, coolingBase);
    const shadow = texture(W, D, () => {
      c.filter = 'brightness(.27)';
      c.drawImage(cool, 0, 0, W, D);
    });
    fixed = { cool, shadow, pipes: texture(W, D, pipes), side: texture(D, 12, side) };
  }
  const changing = {
    board: texture(W, D, mobo),
    deck: texture(W, D, makeDeck),
    fan: texture(84, 84, fanWheel),
    screen: texture(W, SCREEN, screen),
  };
  made = { key, surfaces: { ...fixed, ...changing } };
  return made.surfaces;
}
function metalBody() {
  box(0.6, 0.6, W - 1.2, D - 1.2, 7, grad(25, 0, 320, 231, '#52565c', '#383d44', '#252931', '#484b52', '#272b34'), '#a2a7ad', 0.85);
  box(2, 2, 356, 228, 6, null, '#131518aa', 0.5);
  grain(5, 4, 350, 223);
}
function makeDeck() {
  metalBody();
  for (let i = 0; i < 2; i++) {
    const x = i ? 272 : 13;
    box(x, 2, 75, 8, 1, grad(0, 2, 0, 10, '#020307', '#a7a7a7', '#44454a', '#15161a'), '#131417');
  }
  for (let j = 0; j < 5; j++)
    for (let i = 0; i < 186; i++) {
      const x = i * 1.72 + 20 + (j % 2) * 0.7;
      circle(x, 15 + j * 1.41, 0.56, '#0d1017');
    }
  label('A   S   P   I   R   E', 180, 7, 3.6, '#d8dbe2', 'center');
  box(11, 27, 338, 113, 4, '#06070a', '#888d98', 0.6);
  c.save();
  c.clip();
  c.globalAlpha = brightness * 0.45;
  for (let i = 0; i < 3; i++) {
    box(11 + 113 * i, 26, 113, 115, 0, zones[i]!);
  }
  c.restore();
  box(266, 28, 5, 111, 1, '#13161b');
  for (const key of keys) {
    const x = 13 + (key.x / TOTAL_WIDTH) * 336,
      y = 29 + key.row * 18.47;
    const w = (key.width / TOTAL_WIDTH) * 336 - 1.68,
      h = 16.55;
    const zone = key.zone - 1;
    box(x - 0.48, y - 0.43, w + 1.2, h + 1.25, 1.8, '#080a0ef5');
    box(x, y, w, h, 1.65, grad(0, y, 0, y + h, '#30343a', '#14161a', '#1d2028'), '#56585d', 0.48);
    c.save();
    c.globalAlpha = brightness;
    box(x - 0.29, y - 0.33, w + 0.58, h + 0.66, 1.67, null, zones[zone]!, 0.58);
    if (['W', 'A', 'S', 'D'].includes(key.text)) {
      box(x + 0.8, y + 0.9, w - 1.6, h - 1.8, 1.2, zones[zone]! + '38', zones[zone]!, 0.85);
    }
    c.restore();
    const text = key.text;
    const ink = brightness > 0 ? '#eeeef4' : '#9a9ea4';
    if (text) label(text, x + w / 2, y + h * 0.49, text.length > 2 ? 3.45 : 4.9, ink, 'center');
    if (text === 'Back') path([x + 3, y + h - 3, x + w - 3, y + h - 3], ink, 0.45);
    if (!text) box(x + w * 0.42, y + 11, w * 0.16, 0.8, 0.3, ink);
  }
  box(91, 149, 121, 72, 4, '#121419', '#a8abb1', 0.67);
  box(92, 150, 119, 70, 3.4, grad(100, 150, 209, 224, '#30333b', '#454951', '#34373d'), '#090a0c', 0.57);
  grain(93, 151, 117, 68);
  box(98, 155, 10, 10, 1.4, '#1a1c22', '#666c76');
  box(310, 189, 15, 19, 1, '#20459a', '#afb6c4');
  label('intel', 317.5, 194, 4, '#fff', 'center');
  label('CORE', 317.5, 200, 3.9, '#fff', 'center');
  box(327, 189, 18, 19, 1, '#101215', '#c2c6c8');
  box(327, 189, 18, 5, 0.7, '#91cf26');
  label('GEFORCE', 336, 198, 2.8, '#fff', 'center');
  label('RTX', 336, 204, 5, '#fff', 'center');
  for (let i = 0; i < 2; i++) circle(335 + 6 * i, 16, 1.35, i ? '#8ac9ff' : hue);
  c.save();
  c.globalAlpha = brightness * 0.26;
  for (let i = 0; i < 3; i++) {
    light(70 + i * 112, 78, 95, zones[i]!, 0.41);
  }
  c.restore();
}
export function chip(x: number, y: number, w: number, h: number, t = '') {
  box(x - 0.7, y - 0.4, w + 1.4, h + 1.5, 1, '#050609a3');
  box(x, y, w, h, 0.75, grad(x, y, x + w, y + h, '#30343c', '#111318', '#242832'), '#8b8f99', 0.25);
  circle(x + 1.3, y + 1.3, 0.4, '#899197');
  if (t) label(t, x + w * 0.5, y + h * 0.5, Math.min(2.8, w / 4), '#8e929a', 'center');
}
function mobo() {
  metalBody();
  box(3, 3, 354, 226, 6, '#12171f', '#000');
  for (let i = 0; i < 2; i++) {
    const x = i ? 264 : 9;
    box(x, 4, 87, 10, 2, '#09090b');
    for (let j = 0; j < 45; j++) box(x + 2 + j * 1.85, 4, 1, 9, 0, '#51545c');
  }
  box(8, 16, 344, 129, 3, grad(0, 0, 360, 142, '#19454b', '#103139', '#162b35', '#174354'), '#8a9998', 0.56);
  c.save();
  c.clip();
  for (let i = 0; i < 460; i++) {
    const x = rand() * 360,
      y = rand() * 130 + 16,
      n = rand() * 12;
    path([x, y, x + 13, y, x + 13 + n, y + n, x + 35, y + n], ['#8bdede49', '#b9deec4a', '#b6e5af57', '#060f17c7'][i % 4]!, 0.28);
    circle(x, y, 0.6, '#d9ae65');
  }
  for (let i = 0; i < 390; i++) {
    const x = rand() * 344 + 9,
      y = rand() * 129 + 16;
    box(x, y, 3, 1, 0, '#e1d6c2');
    box(x + 0.6, y, 1.8, 1, 0, rand() > 0.5 ? '#151719' : '#bf8849');
  }
  for (let i = 0; i < 22; i++) {
    let x = 11 + rand() * 324,
      y = 20 + rand() * 95;
    chip(x, y, 10 + rand() * 7, 8 + rand() * 6);
  }
  for (let i = 0; i < 2; i++) {
    const x = i ? 198 : 100,
      y = 46,
      col = i ? (gpuAwake ? '#6ecbff' : '#3a3e47') : hue;
    box(x - 8, y - 8, 77, 71, 3, '#11151c', '#687078', 0.65);
    for (let n = 0; n < 6; n++) chip(x - 4 + n * 11, y + 55, 9, 5);
    for (let n = 0; n < 10; n++) {
      box(x + 60, y + n * 5, 6, 4, 0.4, '#c1ad8d');
      box(x + 61, y + n * 5, 4, 4, 0, '#17191b');
    }
    box(x, y, 54, 50, 2, '#296054', '#d4b873', 0.55);
    for (let j = 0; j < 23; j++) {
      box(x + 2 + j * 2.2, y + 2, 0.75, 2, 0, '#e4bc58');
      box(x + 2 + j * 2.2, y + 46, 0.75, 2, 0, '#e4bc58');
    }
    box(x + 4, y + 5, 46, 40, 2, grad(x, y, x + 50, y + 45, '#ababaf', '#424954', '#e0e4e7', '#656974'), '#818790');
    box(x + 7, y + 8, 40, 34, 1, grad(x, y, x + 50, y + 45, '#343842', '#111215', '#27282a'), col, 1);
    label(i ? 'RTX' : 'intel', x + 27, y + 22, 8, '#fff', 'center');
    label(i ? '4050' : 'CORE 5', x + 27, y + 31, 4, col, 'center');
    light(x + 27, y + 25, 43, col, 0.55);
    box(x + 7, y + 8, 40, 34, 1, null, col, 1.4);
  }
  for (let j = 0; j < 2; j++) {
    let x = 276,
      y = 47 + j * 37;
    box(x - 2, y - 2, 74, 34, 1, '#080b0f', '#6e7679');
    box(x, y, 70, 30, 1, '#1e6252', '#95b4a3');
    for (let k = 0; k < 32; k++) box(x + 1 + 2.1 * k, y + 27, 1.4, 3, 0, '#ecbb66');
    for (let k = 0; k < 4; k++) chip(x + 2 + k * 17, y + 5, 14, 18, 'DDR4');
  }
  for (let j = 0; j < 2; j++) {
    const y = 38 + j * 42;
    box(13, y, 75, 28, 1.7, j ? '#173250' : '#173d35', '#b49965');
    chip(16, y + 3, 23, 22);
    chip(42, y + 3, 18, 22);
    chip(63, y + 3, 15, 22);
    box(17, y + 4, 47, 19, 0.7, '#a7a9aa');
    label(j ? 'BIWIN' : 'SAMSUNG', 20, y + 9, 4.7, '#27272c');
    for (let k = 0; k < 36; k++) box(20 + k * 1.05, y + 13, 0.3 + rand() * 0.6, 7, 0, '#0f1013');
    screw(85, y + 14);
  }
  for (let k = 0; k < 16; k++) {
    box(40 + 17 * k, 123, 13, 11, 1, '#99a1a6');
    chip(41 + 17 * k, 124, 11, 9, 'R15');
  }
  c.restore();
  box(34, 146, 292, 73, 3.4, '#0b0c0f', '#666972');
  for (let i = 0; i < 4; i++) {
    let x = 37 + 72 * i;
    box(x, 148, 70, 68, 2, grad(x, 148, x + 40, 224, '#23262a', '#16181d', '#0a0c10'), '#35363c', 0.55);
    path([x + 4, 152, x + 66, 152], '#44464a', 0.6);
  }
  label('acer', 52, 171, 12, '#b7b9c1', 'left', 'italic bold');
  label('Li-ion Battery', 52, 184, 4.3, '#cbccce');
  label('52.5 Wh   /   15.8 V', 52, 192, 3.1, '#acadad');
  label('CE   ◇   Li-ion', 261, 198, 5, '#888b94');
  for (let j = 0; j < 7; j++) for (let k = 0; k < 20; k++) box(124 + k * 6, 167 + j * 3, rand() * 5.8, 1, 0, '#88889190');
  for (let i = 0; i < 2; i++) {
    let x = i ? 333 : 8;
    box(x, 150, 19, 65, 3, '#07090b', '#505661');
    circle(x + 9, 181, 7, '#23252c', '#444');
    circle(x + 9, 181, 4, '#0a0c11', '#636673');
    for (let j = 0; j < 5; j++) path([x + 3, 154 + j * 3, x + 16, 154 + j * 3], '#444853', 1.1);
  }
  for (const [x, y] of [
    [6, 9],
    [354, 9],
    [6, 224],
    [354, 224],
    [30, 142],
    [329, 142],
    [92, 82],
    [269, 79],
    [183, 35],
    [184, 113],
    [109, 211],
    [253, 211],
  ] as const)
    screw(x, y, 1.8);
  for (let i = 0; i < 32; i++) box(120 + i * 3.5, 226, 2, 1, 0, '#777d88');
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
      [1.2, '#ffdb99', -1.3],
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
function fanWheel() {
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
  circle(0, 0, 38.7, null, hue, 1.28);
}
function side() {
  box(0, 0, 232, 12, 0, grad(0, 0, 0, 12, '#9a9ca1', '#43464c', '#26292e', '#30343b', '#111215'));
  box(8, 1.5, 68, 9, 0, '#08090b');
  for (let j = 0; j < 21; j++) path([10 + 3.15 * j, 2, 9 + 3.15 * j, 10], '#595c62', 1.25);
  for (let x of [93, 115, 149]) {
    box(x, 2.5, 16, 6, 1, '#020305', '#9b9da3');
    box(x + 1, 3.5, 14, 2, 0.25, x === 93 ? '#21508a' : '#52545a');
  }
  circle(183, 6, 3.4, '#090a0b', '#a5a8ac');
  circle(211, 6, 1, '#76c6ff');
}
function screen() {
  box(0.6, 0.6, W - 1.2, 216, 5, '#131519', '#afb0b4', 1.1);
  box(6, 8, 348, 197, 1, '#090a0d');
  c.save();
  c.clip();
  light(284, 93, 192, hue, 0.29);
  light(66, 175, 145, hue, 0.24);
  c.globalCompositeOperation = 'lighter';
  for (let i = 0; i < 330; i++) {
    let t = i / 330;
    c.beginPath();
    c.moveTo(-3, 105 + t * 130);
    c.bezierCurveTo(89, 182 - t * 113, 180, 240 - t * 138, 365, 6 + t * 95);
    c.strokeStyle = hue;
    c.lineWidth = 0.35 + rand() * 0.61;
    c.globalAlpha = 0.04 + 0.6 * Math.pow(sin(t * 10), 14);
    c.stroke();
  }
  c.restore();
  label('A S P I R E   7', 180, 104, 18, '#fff', 'center');
  label('acer', 180, 210, 7, '#cdd0d5', 'center', 'italic bold');
  circle(180, 4.5, 1.45, '#16181c', '#797c82');
}
