import type { Shot } from './models/scene';

/** Yaw and pitch, in radians. */
export type Angles = readonly [yaw: number, pitch: number];

/** How a 3D model is turned and zoomed. */
export class Pose {
  yaw = $state(0);
  pitch = $state(0);
  zoom = $state(1);
  width = $state(0);
  height = $state(0);
  /** A small extra turn towards the pointer. */
  lean = $state.raw<Angles>([0, 0]);
  #home: Angles;
  #maxYaw: number;

  constructor(home: Angles, maxYaw = Math.PI) {
    this.#home = home;
    this.#maxYaw = maxYaw;
    this.reset();
  }

  get shot(): Shot {
    return { width: this.width, height: this.height, yaw: this.yaw + this.lean[0], pitch: this.pitch + this.lean[1], zoom: this.zoom };
  }
  turn(yaw: number, pitch: number): void {
    this.yaw = Math.max(-this.#maxYaw, Math.min(this.#maxYaw, yaw));
    this.pitch = Math.max(0.22, Math.min(1.42, pitch));
  }
  /** Steps of 10%, from 60% to 200%. */
  zoomTo(zoom: number): void {
    this.zoom = Math.max(0.6, Math.min(2, Math.round(zoom * 10) / 10));
  }
  reset(home: Angles = this.#home): void {
    this.#home = home;
    [this.yaw, this.pitch] = home;
    this.zoom = 1;
  }
}
