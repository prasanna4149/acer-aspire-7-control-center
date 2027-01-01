/** Small drawing helpers shared by the 3D models. They draw with the canvas given to `usePen`. */
export let c: CanvasRenderingContext2D;
export const usePen = (ctx: CanvasRenderingContext2D) => (c = ctx);

/** Texture pixels for each unit. */
export const RATIO = 4;
export const MONO = '"DM Mono", Consolas, monospace';

let seed = 1;
export const setSeed = (n: number) => (seed = n);
/** Repeatable, so a model looks the same every time it is drawn. */
export function rand(): number {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return seed / 4294967296;
}

type Ink = string | CanvasGradient | null;

export function texture(width: number, height: number, draw: () => void): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(width * RATIO);
  canvas.height = Math.round(height * RATIO);
  usePen(canvas.getContext('2d')!);
  c.scale(RATIO, RATIO);
  c.lineJoin = c.lineCap = 'round';
  draw();
  return canvas;
}

/** Evenly spaced colours from one point to another. */
export function grad(x: number, y: number, x1: number, y1: number, ...colours: string[]): CanvasGradient {
  const g = c.createLinearGradient(x, y, x1, y1);
  colours.forEach((colour, i) => g.addColorStop(i / (colours.length - 1), colour));
  return g;
}

export function paint(fill: Ink, edge?: Ink, line = 0.45): void {
  if (fill) {
    c.fillStyle = fill;
    c.fill();
  }
  if (edge) {
    c.strokeStyle = edge;
    c.lineWidth = line;
    c.stroke();
  }
}

export function box(x: number, y: number, w: number, h: number, r: number, fill: Ink, edge?: Ink, line?: number): void {
  c.beginPath();
  c.roundRect(x, y, w, h, r);
  paint(fill, edge, line);
}

export function circle(x: number, y: number, r: number, fill: Ink, edge?: Ink, line?: number): void {
  c.beginPath();
  c.arc(x, y, r, 0, Math.PI * 2);
  paint(fill, edge, line);
}

/** An open line through x, y pairs. */
export function path(points: number[], ink: Ink, line?: number): void {
  c.beginPath();
  for (let i = 0; i < points.length; i += 2) c.lineTo(points[i]!, points[i + 1]!);
  paint(null, ink, line);
}

export function label(
  text: string,
  x: number,
  y: number,
  size: number,
  ink: string,
  align: CanvasTextAlign = 'left',
  face = 'bold',
  font = 'Arial',
): void {
  c.fillStyle = ink;
  c.font = `${face} ${size}px ${font}`;
  c.textAlign = align;
  c.textBaseline = 'middle';
  c.fillText(text, x, y);
}

/** A soft round glow. `colour` is #rrggbb. */
export function light(x: number, y: number, r: number, colour: string, alpha = 1): void {
  const g = c.createRadialGradient(x, y, 0, x, y, r);
  g.addColorStop(0, colour);
  g.addColorStop(1, `${colour.slice(0, 7)}00`);
  c.save();
  c.globalAlpha *= alpha;
  circle(x, y, r, g);
  c.restore();
}

export function screw(x: number, y: number, r = 1.6): void {
  circle(x, y, r + 0.6, '#090a0d', '#767e88', 0.32);
  circle(x, y, r, grad(x - r, y - r, x + r, y + r, '#fcfcfc', '#626773', '#b6b9c3', '#343740'));
  path([x - r * 0.55, y, x + r * 0.55, y], '#06060b', 0.63);
  path([x, y - r * 0.55, x, y + r * 0.55], '#06060b', 0.6);
}

/** Fine brushed-metal lines. */
export function grain(x: number, y: number, w: number, h: number): void {
  for (let i = 0; i < h * 5; i++) {
    const row = y + rand() * h;
    path([x + rand() * w * 0.5, row, x + w * (0.55 + 0.45 * rand()), row], rand() > 0.5 ? '#ffffff0b' : '#0000000a', 0.16);
  }
}
