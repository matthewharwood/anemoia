export type Point = [number, number, number]
export type Pair = [number, number]
export type Rotation = [number, number, number, number]
export const tau = Math.PI * 2
export const clamp = (x: number, min = 0, max = 1) => Math.min(max, Math.max(min, x))
export const mix = (a: number, b: number, t: number) => a + (b - a) * t
export function smooth(a: number, b: number, value: number) {
  const t = clamp((value - a) / (b - a))
  return t * t * (3 - 2 * t)
}
export function ease(t: number) {
  return t * t * t * (t * (6 * t - 15) + 10)
}
export const damp = (x: number, y: number, k: number, dt: number) => mix(x, y, 1 - Math.exp(-k * dt))
export function angle(a: number) {
  return Math.atan2(Math.sin(a), Math.cos(a))
}
export function rng(seed: number) {
  return () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
    return (seed >>> 8) / 16777216
  }
}
export function cell(i: number, j: number) {
  let v = Math.imul(i, 0x910daaad) ^ Math.imul(j, 0x718b2a33)
  v = Math.imul(v ^ (v >>> 16), 0x7feb352d)
  v = Math.imul(v ^ (v >>> 15), 0x846ca68b)
  return (v ^ (v >>> 16)) >>> 0
}

// A local frame keeps layout, volume, actor tracks, audio and collision together.
export class Frame {
  readonly origin: Point
  readonly yaw: number
  private readonly sine: number
  private readonly cosine: number
  constructor(origin: Point, yaw: number) {
    this.origin = origin
    this.yaw = yaw
    this.sine = Math.sin(yaw)
    this.cosine = Math.cos(yaw)
  }
  world(x: number, y: number, z: number): Point {
    return [
      this.origin[0] + this.cosine * x + this.sine * z,
      this.origin[1] + y,
      this.origin[2] + this.cosine * z - this.sine * x,
    ]
  }
  local(x: number, y: number, z: number): Point {
    x -= this.origin[0]
    z -= this.origin[2]
    return [this.cosine * x - this.sine * z, y - this.origin[1], this.cosine * z + this.sine * x]
  }
}
