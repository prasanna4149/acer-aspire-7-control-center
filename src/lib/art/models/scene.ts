/** Draws the laptop, its cooling or its keyboard as a turnable 3D model on a 2D canvas. */
import { RATIO, c, circle, grad, light, paint, path, usePen } from './pen';
import { DEPTH as D, RIM, WIDTH as W, surfaces, type Look } from './textures';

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
  /** The chips glow with their temperature. `null` means no reading, or asleep. */
  heat: { cpu: number | null; gpu: number | null };
  /** Turn of each fan, in radians. */
  spin: { cpu: number; gpu: number };
  /** Milliseconds, moves the warm air. */
  time: number;
  /** How hard each fan blows, 0 to 1. */
  blow: { cpu: number; gpu: number };
  lightTheme: boolean;
}
export const COLD = { heat: { cpu: null, gpu: null }, spin: { cpu: 0, gpu: 0 }, blow: { cpu: 0, gpu: 0 }, time: 0 } as const;

export const FANS = { cpu: 56, gpu: 304, y: 91 } as const;
/** Thickness of the base and of the keyboard part, and how deep the board lies in the base. */
const BASE = 16;
const DECK = 6.5;
const DEEP = 7;
/** Heights of the keyboard and of the cooling above the base, closed and pulled apart. */
const HEIGHTS = { top: [DECK, 205], middle: [0, 78] } as const;
const clamp = (n: number, low: number, high: number) => Math.max(low, Math.min(high, n));
const between = ([from, to]: readonly [number, number], share: number) => from + (to - from) * share;

/** Rounded outline of the laptop: points, each with the direction its side looks to. */
const OUTLINE = (() => {
  const r = 7;
  const points: { x: number; y: number }[] = [];
  for (const [cx, cy, from] of [[W - r, D - r, 0], [r, D - r, 1], [r, r, 2], [W - r, r, 3]] as const)
    for (let i = 0; i <= 4; i++) {
      const a = ((from + i / 4) * Math.PI) / 2;
      points.push({ x: cx + r * Math.cos(a), y: cy + r * Math.sin(a) });
    }
  return points.map((p, i) => {
    const q = points[(i + 1) % points.length]!;
    const long = Math.hypot(q.x - p.x, q.y - p.y);
    return { a: p, b: q, nx: (q.y - p.y) / long, ny: (p.x - q.x) / long, long };
  });
})();

/** Places a point of the laptop on the canvas. The size does not change while the laptop opens up. */
export function camera(shot: Shot, { kind, spread }: Pick<Scene, 'kind' | 'spread'>, room = 0.96) {
  const { width: w, height: h, yaw, pitch, zoom } = shot;
  const [u, v, sn, cs] = [Math.cos(yaw), Math.sin(yaw), Math.sin(pitch), Math.cos(pitch)];
  const cooling = kind === 'cooling';
  const top = kind === 'laptop' ? between(HEIGHTS.top, spread) : DECK;
  const middle = kind === 'laptop' ? between(HEIGHTS.middle, spread) : 2;
  const centre = cooling ? 85 : D / 2;
  const project = (x: number, y: number, z: number) =>
    [u * (x - 180) - v * (y - centre), (v * (x - 180) + u * (y - centre)) * sn - z * cs] as const;

  const highest = cooling ? 9 : kind === 'laptop' ? HEIGHTS.top[1] : DECK;
  const corners = [0, W].flatMap((x) => (cooling ? [31, 140] : [0, D]).flatMap((y) => [cooling ? 0 : -BASE, highest].map((z) => project(x, y, z))));
  const [xs, ys] = [corners.map((p) => p[0]), corners.map((p) => p[1])];
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const scale = Math.min((w * room) / (x1 - x0), (h * 0.92) / (y1 - y0)) * zoom;
  const left = w / 2 - (scale * (x0 + x1)) / 2;
  const upper = h * 0.49 - (scale * (y0 + y1)) / 2;
  const point = (x: number, y: number, z: number): Point => {
    const p = project(x, y, z);
    return [left + p[0] * scale, upper + p[1] * scale];
  };
  return { u, v, sn, scale, top, middle, point, floor: point(180, centre, -BASE) };
}
export type Camera = ReturnType<typeof camera>;

/** The place on the canvas that holds everything in the `moving` layer, in whole pixels. */
export function movingArea({ point, middle }: Camera) {
  const corners = [-4, W + 4].flatMap((x) => [-14, 146].flatMap((y) => [middle, middle + 4].map((z) => point(x, y, z))));
  const [xs, ys] = [corners.map((p) => p[0]), corners.map((p) => p[1])];
  const [x, y] = [Math.floor(Math.min(...xs)), Math.floor(Math.min(...ys))];
  return { x, y, width: Math.ceil(Math.max(...xs)) - x, height: Math.ceil(Math.max(...ys)) - y };
}
export type Area = ReturnType<typeof movingArea>;

/** Draws one layer, or the whole picture. */
export function drawScene(ctx: CanvasRenderingContext2D, view: Camera, scene: Scene, only?: Layer): void {
  const { u, v, sn, scale, top, middle, point } = view;
  const { kind, spread, heat, spin, time, blow, look, lightTheme } = scene;
  const art = surfaces(look);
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
  /** `from` and `to` leave out the empty part of a surface, which costs as much to draw as the rest. */
  const layer = (surface: HTMLCanvasElement, z: number, from = 0, to: number = D) =>
    flat(z, () => ctx.drawImage(surface, 0, from * RATIO, surface.width, (to - from) * RATIO, 0, from, W, to - from));
  /** Stretches a surface between three corners. */
  const pin = (surface: HTMLCanvasElement, [x, y]: Point, right: Point, down: Point, wide: number, tall: number) => {
    ctx.save();
    ctx.transform((right[0] - x) / wide, (right[1] - y) / wide, (down[0] - x) / tall, (down[1] - y) / tall, x, y);
    ctx.drawImage(surface, 0, 0, wide, tall);
    ctx.restore();
  };
  const shape = (points: Point[]) => {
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
  const facing = OUTLINE.filter(({ nx, ny }) => v * nx + u * ny > 0.02);

  /** The metal sides of a slab, as far as they face the viewer. `glow` is light from below. */
  const sides = (z: number, thick: number, glow: number) => {
    for (const { a, b, nx, ny } of facing) {
      const [p, q, r, s] = [point(a.x, a.y, z), point(b.x, b.y, z), point(a.x, a.y, z - thick), point(b.x, b.y, z - thick)];
      const turn = clamp(v * nx + u * ny, 0, 1);
      shape([p, q, s, r]);
      const bright = lightTheme ? 58 : 34;
      const tone = (n: number) => `hsl(222 9% ${Math.round(n)}%)`;
      const face = grad(...p, ...r, tone(bright + 30 * (1 - turn)), tone(bright * 0.55 + 12 * (1 - turn)), tone(bright * 0.34), tone(bright * 0.24));
      paint(face, face, 0.7);
      if (glow) {
        ctx.globalAlpha = glow;
        paint(grad(...p, ...r, `${look.accent}00`, `${look.accent}00`, `${look.accent}8c`));
        ctx.globalAlpha = 1;
      }
    }
  };
  /** Bright line where the top of a slab meets its sides, and the lit line below. */
  const lines = (z: number, thick: number, glow: number) => {
    const run = (at: number, ink: string, line: number) => {
      for (const { a, b } of facing) path([...point(a.x, a.y, at), ...point(b.x, b.y, at)], ink, line);
    };
    usePen(ctx);
    run(z, lightTheme ? '#ffffffc0' : '#c9ceda', 0.9);
    if (glow) {
      ctx.globalAlpha = glow;
      run(z - thick, look.accent, 1.3);
      ctx.globalAlpha = 1;
    }
  };
  /** The sides seen again in the shiny floor. */
  const mirror = () => {
    for (const { a, b } of facing) {
      const [p, q, r, s] = [point(a.x, a.y, -BASE), point(b.x, b.y, -BASE), point(a.x, a.y, -BASE * 2.1), point(b.x, b.y, -BASE * 2.1)];
      shape([p, q, s, r]);
      paint(grad(...p, ...r, lightTheme ? '#3a405030' : `${look.accent}1f`, `${look.accent}00`));
    }
  };
  const ports = (z: number, thick: number) => {
    for (const [x, seen] of [[W, v], [0, -v]] as const) if (seen > 0.05) pin(art.side, point(x, 15, z), point(x, D - 15, z), point(x, 15, z - thick), D - 30, 12);
  };
  /** The inside of the far walls of the open base. */
  const walls = () => {
    const [x0, x1, y0, y1] = [RIM, W - RIM, RIM, D - RIM];
    for (const [ax, ay, bx, by, seen] of [[x0, y0, x1, y0, u], [x0, y1, x1, y1, -u], [x0, y0, x0, y1, v], [x1, y0, x1, y1, -v]] as const) {
      if (seen <= 0) continue;
      const [p, q, r, s] = [point(ax, ay, 0), point(bx, by, 0), point(ax, ay, -DEEP), point(bx, by, -DEEP)];
      shape([p, q, s, r]);
      paint(grad(...p, ...r, '#3a3e47', '#131519'));
    }
  };

  if (!only || only === 'still') {
    if (cooling) shadow(-19, 208, 68, 94, 0.56);
    else shadow(-BASE, 232, 156, D / 2 + 6, lightTheme ? 0.36 : 0.9);

    if (laptop) {
      mirror();
      sides(0, BASE, 1);
      ports(0, BASE);
      layer(art.board, -DEEP);
      walls();
      for (const z of [-DEEP + 1, -DEEP + 2.2]) layer(art.moduleSide, z, 36, 228);
      layer(art.modules, -DEEP + 3.4, 36, 228);
      flat(-DEEP + 3.6, () => {
        glow(127, 74, heat.cpu, ['#fff3c9', '#ff9a3c', '#fa4a28', '#c02a84']);
        glow(225, 64, heat.gpu, ['#d9f4ff', '#45bfff', '#1d62de', '#4c1b98']);
      });
      layer(art.rim, 0);
      lines(0, BASE, 1);
      if (spread > 0.02) {
        ctx.save();
        ctx.globalAlpha = spread;
        ctx.setLineDash([2, 5]);
        for (const x of [11, 349])
          for (const y of [11, 227]) {
            const start = point(x, y, -DEEP);
            usePen(ctx);
            path([...start, ...point(x, y, top - DECK)], lightTheme ? '#171a2052' : '#bbc6d854', 0.95);
          }
        ctx.restore();
      }
      shadow(-DEEP + 4, 184, 86, 78, 0.9 - spread * 0.55);
    }

    if (laptop || cooling) {
      for (let i = 7; i > 0; i -= 2.5) layer(art.coolSide, middle - i * (laptop ? spread : 1), 33, 136);
      layer(art.cool, middle, 33, 136);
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
    layer(art.pipes, middle + 3, 30, 114);
    if (laptop && spread > 0.9)
      flat(middle + 4, () => {
        air(FANS.cpu, time, blow.cpu, heat.cpu);
        air(FANS.gpu, time, blow.gpu, heat.gpu);
      });
  }

  if ((!only || only === 'over') && !cooling) {
    sides(top, DECK, laptop ? 0.5 : 0.8);
    lines(top, DECK, laptop ? 0.6 * spread : 0.8);
    layer(art.deck, top);
    layer(art.keySide, top + 0.7, 28, 142);
    layer(art.keys, top + 1.5, 28, 142);
  }
}

/** Heat over a chip. It is stronger and wider when the chip is hotter. */
function glow(x: number, radius: number, temp: number | null, [core, near, mid, far]: [string, string, string, string]): void {
  if (temp === null) return;
  const share = clamp((temp - 35) / 55, 0, 1);
  const r = radius * (0.6 + 0.5 * share);
  const g = c.createRadialGradient(x, 71, 0, x, 71, r);
  for (const [at, colour] of [[0, `${core}d0`], [0.22, `${near}b4`], [0.52, `${mid}70`], [0.78, `${far}30`], [1, `${far}00`]] as const) g.addColorStop(at, colour);
  c.save();
  c.globalAlpha = 0.3 + 0.7 * share;
  c.globalCompositeOperation = 'lighter';
  circle(x, 71, r, g);
  c.restore();
}

/** Warm air leaving the vent behind a fan: faster air is stronger, hotter air is redder. */
function air(x: number, time: number, blow: number, temp: number | null): void {
  if (blow <= 0) return;
  const colour = temp === null ? '#8fd8ff' : temp >= 75 ? '#ff7a4a' : temp >= 55 ? '#ffb27a' : '#ffd9b8';
  c.save();
  c.globalAlpha = 0.25 + 0.75 * blow;
  light(x, 34, 46, colour, 0.35);
  for (let i = 0; i < 9; i++) {
    const from = x - 34 + i * 8.5;
    const lift = (time * (0.012 + 0.03 * blow) + i * 11) % 30;
    path([from, 34 - lift, from + (from - x) * 0.3, 16 - lift], grad(from, 34 - lift, from, 16 - lift, `${colour}00`, `${colour}d0`, `${colour}00`), 1.5);
  }
  c.restore();
}
