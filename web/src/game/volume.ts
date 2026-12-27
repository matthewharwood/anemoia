import type { Point } from './math.ts'
export type Volume = {
  id: string
  center: Point
  margin: number
  policy: 'once' | 'repeat'
  cooldown?: number
} & (
  | { shape: 'cylinder'; radius: number; halfHeight: number }
  | { shape: 'sphere'; radius: number }
  | { shape: 'box'; half: Point; yawDegrees: number }
)
export type Sweep = (...args: number[]) => number
export type Edge = 'enter' | 'trigger' | 'exit'
export function validateVolume(v: Volume) {
  const dimensions =
    v.shape === 'box' ? v.half : v.shape === 'cylinder' ? [v.radius, v.halfHeight] : [v.radius]
  if (
    !v.id ||
    !['once', 'repeat'].includes(v.policy) ||
    !['sphere', 'box', 'cylinder'].includes(v.shape) ||
    v.center.length !== 3 ||
    !v.center.every(Number.isFinite) ||
    (v.shape === 'box' && (!Number.isFinite(v.yawDegrees) || v.half.length !== 3)) ||
    !dimensions.every((n) => Number.isFinite(n) && n > 0) ||
    ![v.margin, v.cooldown ?? 0].every((n) => Number.isFinite(n) && n >= 0)
  )
    throw Error('Invalid encounter volume ' + v.id)
}
export async function volumeKernel(url: string) {
  const res = await fetch(url)
  if (!res.ok) throw Error('Could not load volume kernel')
  const { instance } = await WebAssembly.instantiate(await res.arrayBuffer())
  return {
    sweep: instance.exports.sweep as Sweep,
    collect: instance.exports.collect as (stage: number, action: number) => number,
  }
}

/** Instance state belongs to the visitor. A level may reuse a shape definition
 * for several visitors or place several differently shaped gates along one path. */
export class SpatialGate {
  readonly volume: Volume
  private readonly kernel: Sweep
  private readonly args: number[]
  private flags = 0
  private next = -Infinity
  constructor(kernel: Sweep, v: Volume) {
    validateVolume(v)
    this.kernel = kernel
    this.volume = v
    const params =
      v.shape === 'sphere'
        ? [v.radius, 0, 0, 0]
        : v.shape === 'cylinder'
          ? [v.radius, v.halfHeight, 0, 0]
          : [...v.half, (v.yawDegrees * Math.PI) / 180]
    this.args = [v.shape === 'sphere' ? 0 : v.shape === 'cylinder' ? 1 : 2, ...v.center, ...params, v.margin]
  }
  get inside() {
    return (this.flags & 1) !== 0
  }
  get fired() {
    return (this.flags & 2) !== 0
  }
  reset() {
    this.flags = 0
    this.next = -Infinity
  }
  move(from: Point, to: Point, time: number, emit: (edge: Edge, id: string) => void) {
    const v = this.volume
    const bits = this.kernel(
      ...this.args,
      ...from,
      ...to,
      this.flags | (v.policy === 'once' ? 4 : 0) | (time >= this.next ? 8 : 0),
    )
    this.flags = bits & 3
    if (bits & 4) emit('enter', v.id)
    if (bits & 16) {
      this.next = time + (v.cooldown ?? 0)
      emit('trigger', v.id)
    }
    if (bits & 8) emit('exit', v.id)
  }
}
