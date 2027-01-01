/** Draws the laptop, its cooling or its keyboard as a turnable 3D model on a 2D canvas. */
import { c, circle, grad, light, paint, path, usePen } from './pen';
import { DEPTH as D, SCREEN, WIDTH as W, surfaces, type Look } from './textures';

export type Kind = 'laptop' | 'cooling' | 'keyboard';
/** Parts of the picture, from back to front. Only `moving` has to be drawn again while the fans turn. */
export type Layer = 'still' | 'moving' | 'over';
export type Point = readonly [x: number, y: number];

export interface Shot {
  width: number;
  height: number;
  yaw: number;
  pitch: number;
  zoom: number;
}

export interface Scene {
  kind: Kind;
  look: Look;
  /** 0 is closed up, 1 is pulled apart. Only for the laptop. */
  spread: number;
  /** Heat view: chips glow with their temperature. `null` means no reading, or asleep. */
  heat: { cpu: number | null; gpu: number | null } | null;
  /** Turn of each fan, in radians. */
  spin: { cpu: number; gpu: number };
  /** Milliseconds, moves the air in the heat view. */
  time: number;
  lightTheme: boolean;
}

export const FANS = { cpu: 56, gpu: 304, y: 91 } as const;
const clamp = (n: number, low: number, high: number) => Math.max(low, Math.min(high, n));

/** Heights of the keyboard and the cooling above the board, and how to place a point on the canvas. */
export function camera(shot: Shot, { kind, spread, heat }: Pick<Scene, 'kind' | 'spread' | 'heat'>, room = 0.96) {
  const { width: w, height: h, yaw, pitch, zoom } = shot;
  const [u, v, sn, cs] = [Math.cos(yaw), Math.sin(yaw), Math.sin(pitch), Math.cos(pitch)];
  const laptop = kind === 'laptop';
  const cooling = kind === 'cooling';
  const top = 8 + (heat ? 136 : 207) * (laptop ? spread : 0);
  const middle = 2 + (heat ? 111 : 77) * (laptop ? spread : 0);
  const centre = cooling ? 85 : 116;
  const project = (x: number, y: number, z: number) =>
    [u * (x - 180) - v * (y - centre), (v * (x - 180) + u * (y - centre)) * sn - z * cs] as const;

  const corners: Point[] = [];
  for (const x of [0, W]) {
    for (const y of cooling ? [31, 140] : [0, D]) for (const z of cooling ? [0, 9] : [-16, top]) corners.push(project(x, y, z));
    if (laptop && spread < 1) corners.push(project(x, -74 * (1 - spread), top + (212 - top) * (1 - spread)));
  }
  const [xs, ys] = [corners.map((p) => p[0]), corners.map((p) => p[1])];
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const scale = Math.min((w * room) / (x1 - x0), (h * 0.92) / (y1 - y0)) * zoom;
  const left = w / 2 - (scale * (x0 + x1)) / 2;
  const upper = h * 0.49 - (scale * (y0 + y1)) / 2;
  const point = (x: number, y: number, z: number): Point => {
    const p = project(x, y, z);
    return [left + p[0] * scale, upper + p[1] * scale];
  };
  return { u, v, sn, scale, top, middle, point };
}
export type Camera = ReturnType<typeof camera>;

/** The place on the canvas that holds everything in the `moving` layer, in whole pixels. */
export function movingArea({ point, middle }: Camera, heat: boolean) {
  const corners = [-4, W + 4].flatMap((x) => [heat ? -32 : 24, 146].flatMap((y) => [middle, middle + 4].map((z) => point(x, y, z))));
  const [xs, ys] = [corners.map((p) => p[0]), corners.map((p) => p[1])];
  const [x, y] = [Math.floor(Math.min(...xs)), Math.floor(Math.min(...ys))];
  return { x, y, width: Math.ceil(Math.max(...xs)) - x, height: Math.ceil(Math.max(...ys)) - y };
}
export type Area = ReturnType<typeof movingArea>;

/** Draws one layer, or the whole picture. */
export function drawScene(ctx: CanvasRenderingContext2D, view: Camera, scene: Scene, only?: Layer): void {
  const { u, v, sn, scale, top, middle, point } = view;
  const { kind, spread, heat, spin, time, lightTheme } = scene;
  const art = surfaces(scene.look);
  const laptop = kind === 'laptop';
  const cooling = kind === 'cooling';

  /** Draws flat on the plane at height z, in laptop units. */
  const flat = (z: number, draw: () => void) => {
    ctx.save();
    ctx.translate(...point(0, 0, z));
    ctx.transform(u * scale, v * sn * scale, -v * scale, u * sn * scale, 0, 0);
    usePen(ctx);
    draw();
    ctx.restore();
  };
  const layer = (surface: HTMLCanvasElement, z: number) => flat(z, () => ctx.drawImage(surface, 0, 0, W, D));
  /** Stretches a surface between three corners. */
  const pin = (surface: HTMLCanvasElement, [x, y]: Point, right: Point, down: Point, wide: number, tall: number) => {
    ctx.save();
    ctx.transform((right[0] - x) / wide, (right[1] - y) / wide, (down[0] - x) / tall, (down[1] - y) / tall, x, y);
    ctx.drawImage(surface, 0, 0, wide, tall);
    ctx.restore();
  };
  const outline = (points: Point[]) => {
    usePen(ctx);
    c.beginPath();
    for (const p of points) c.lineTo(...p);
    c.closePath();
  };
  const shadow = (z: number, wide: number, deep: number, centre: number, alpha: number) =>
    flat(z, () => {
      ctx.translate(180, centre);
      ctx.scale(wide, deep);
      const g = ctx.createRadialGradient(0, 0, 0.08, 0, 0, 1);
      g.addColorStop(0, `rgba(0,0,0,${alpha})`);
      g.addColorStop(0.66, `rgba(0,0,0,${alpha * 0.62})`);
      g.addColorStop(1, 'rgba(0,0,0,0)');
      circle(0, 0, 1, g);
    });
  /** The metal edges of a slab, only the sides that face the viewer. */
  const edges = (z: number, thick: number, ports: boolean) => {
    const sides = [
      [0, D, W, D, u],
      [W, D, W, 0, v],
      [W, 0, 0, 0, -u],
      [0, 0, 0, D, -v],
    ] as const;
    sides.forEach(([ax, ay, bx, by, facing], i) => {
      if (facing <= 0) return;
      const [a, b, d, e] = [point(ax, ay, z), point(bx, by, z), point(ax, ay, z - thick), point(bx, by, z - thick)];
      outline([a, b, e, d]);
      paint(grad(...a, ...b, '#686d76', '#272931', '#494e56', '#16171b', '#686d77'), '#08090b', 0.65);
      if (i % 2 && ports) pin(art.side, point(ax, 0, z), point(ax, D, z), point(ax, 0, z - thick), D, thick);
      path([...a, ...b], '#b7bac3', 0.9);
      path([...d, ...e], '#15171d', 1.7);
    });
  };

  if (!only || only === 'still') {
    if (cooling) shadow(-19, 208, 68, 94, 0.56);
    else shadow(-29, 244, 142, 115, lightTheme ? 0.43 : 0.94);

    const screen = laptop ? clamp(1 - spread * 2.1, 0, 1) : 0;
    if (screen > 0) {
      ctx.save();
      ctx.globalAlpha = screen;
      const [a, b, d] = [point(0, -73, 209), point(W, -73, 209), point(0, 3, 7)];
      if (u > 0) pin(art.screen, a, b, d, W, SCREEN);
      else {
        outline([a, b, point(W, 3, 7), d]);
        paint(grad(...a, ...b, '#191c20', '#51565e', '#1b1d22'), '#7a7e86', 1);
      }
      ctx.restore();
    }

    if (laptop) {
      edges(0, 14, true);
      layer(art.board, 0);
      if (heat) {
        flat(1, () => {
          glow(126, 79, heat.cpu, ['#fffe89dc', '#ff942dc5', '#fa422894', '#c025843e', '#69057400']);
          glow(225, 63, heat.gpu, ['#9de7ffdc', '#3bbdffb7', '#1159de88', '#4c1b9833', '#15000000']);
        });
      }
      if (spread > 0) {
        ctx.save();
        ctx.globalAlpha = spread;
        ctx.setLineDash([3, 5]);
        for (const x of [8, 352]) {
          for (const y of [8, 222]) {
            const start = point(x, y, 1);
            usePen(ctx);
            path([...start, ...point(x, y, top)], lightTheme ? '#171a2052' : '#bbc6d854', 0.95);
            circle(...start, 2.1, '#8d96a3');
          }
        }
        ctx.restore();
      }
    }

    if (laptop || cooling) {
      if (laptop) shadow(2, 184, 86, 78, 1 - spread * 0.57);
      for (let i = 8; i > 0; i -= 2) layer(art.shadow, middle - i);
      layer(art.cool, middle);
    }
  }

  if ((!only || only === 'moving') && (laptop || cooling)) {
    flat(middle + 0.6, () => {
      for (const [x, turn] of [
        [FANS.cpu, spin.cpu],
        [FANS.gpu, -spin.gpu],
      ] as const) {
        ctx.save();
        ctx.translate(x, FANS.y);
        ctx.rotate(turn);
        ctx.drawImage(art.fan, -42, -42, 84, 84);
        ctx.restore();
      }
    });
    layer(art.pipes, middle + 3);
    if (heat && laptop) flat(middle + 4, () => air(time));
  }

  if ((!only || only === 'over') && !cooling && !(laptop && heat)) {
    const z = laptop ? top : 7;
    edges(z, 6, false);
    layer(art.deck, z);
  }
}

/** Heat over a chip. It is stronger and wider when the chip is hotter. */
function glow(x: number, radius: number, temp: number | null, colours: string[]): void {
  if (temp === null) return;
  const share = clamp((temp - 35) / 55, 0, 1);
  const r = radius * (0.72 + 0.5 * share);
  const g = c.createRadialGradient(x, 71, 0, x, 71, r);
  colours.forEach((colour, i) => g.addColorStop(i / 4, colour));
  c.save();
  c.globalAlpha = 0.45 + 0.55 * share;
  circle(x, 71, r, g);
  for (let i = 0; i < 4; i++) circle(x, 71, 24 + 10 * i, null, '#ffffff4a', 0.5);
  c.restore();
}

/** Warm air leaving the vents behind each fan. */
function air(time: number): void {
  for (const x of [FANS.cpu, FANS.gpu]) {
    light(x, 83, 55, '#34d2ff', 0.3);
    circle(x, FANS.y, 40, null, '#6beaff', 1.65);
    for (let i = 0; i < 7; i++) {
      const from = x - 29 + i * 9.5;
      const lift = (time * 0.031 + i * 4) % 40;
      path(
        [from, 37 - lift, from + (from - x) * 0.49, 13 - lift],
        grad(from, 37 - lift, from, 13 - lift, '#44d7ff00', '#7ffbffcb', '#46d2ff00'),
        1.65,
      );
    }
  }
}
