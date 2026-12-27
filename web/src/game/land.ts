import { clamp, mix, smooth, type Point } from './math.ts'
import { site, stop } from './site.ts'

// First fork of the same two banks, just after the dew frond.
export function fork(x: number) {
  // Curl behind the existing tuft, out of sight from the entry path.
  const bend = -0.348 * (1 - smooth(0.95, 2.24, x))
  return -5.86 + 0.106 * (x - 2.11) + 0.045 * Math.sin(x * 4.3) - 0.42 * smooth(3, 8, x) + bend
}
export const edgeAt = (x: number, z: number) => Math.abs(z - fork(x))
function straight(z: number) {
  return (
    0.08 * Math.sin(z * 2.25 - 1.35) +
    0.115 * Math.sin(z * 0.86 + 2.4) -
    0.033 +
    0.25 * smooth(0, 1, (-z - 2.52) * 0.96) +
    0.061 * Math.sin(z * 5.1 + 1.16) +
    0.038 * Math.cos(z * 3.8 - 2.32)
  )
}
export function road(x: number, z: number) {
  const r =
    Math.abs(x - straight(z)) * (1 + 0.26 * smooth(0, 1, (-z - 1.9) * 1.35)) +
    0.4 * smooth(7, 11, Math.abs(z))
  const d = edgeAt(x, z)
  return Math.min(r, d * 0.69 + 3 * (1 - smooth(-0.09, 0.56, x)) + 2 * smooth(8.8, 11, x))
}
function grade(x: number, z: number, r: number) {
  return (
    0.075 * Math.sin(x * 1.42 + z * 0.48) * Math.cos(z * 0.54) +
    0.09 * Math.sin(x * 0.69 - z * 0.34) * smooth(0, 1, r) +
    0.88 * smooth(11, 19, Math.max(Math.abs(x), Math.abs(z)))
  )
}
// Normalized to the 21 samples per metre in src/grove/terrain.rs.
const res = 21,
  side = 925
export class Land {
  readonly rgba: Uint8Array
  readonly trunks: Point[]
  constructor(data: Uint8Array, trunks: Point[]) {
    this.rgba = data
    this.trunks = trunks.map(([x, z, r], i) => {
      const move = site.relocateTrees.find((m) => m[0] === i)
      return move ? [move[1], move[2], r] : [x, z, r]
    })
    this.softenPath()
    this.clearGlade()
  }
  // Keep the original banks and path height. Ease only the moss under
  // the two lines of footprints. A 13 cm ridge is a step for a bare foot.
  private softenPath() {
    const buf = this.rgba
    for (let j = 18 * res; j < 23 * res; j++) {
      const z = j / res - 22
      const center = 0.04 + 0.14 * smooth(-1.35, -1.94, z)
      const along = smooth(-2.86, -2.2, z) * (1 - smooth(0.19, 0.65, z))
      for (let i = 21 * res; i < 23 * res; i++) {
        const x = i / res - 22
        const n = (j * side + i) * 4
        const shape = along * (1 - smooth(0.181, 0.423, Math.abs(x - center)))
        if (!shape) continue
        const h = grade(x, z, 0.12) + 0.006 * Math.cos(13 * x + 4 * z)
        buf[n] = Math.round(mix(buf[n], (h + 0.25) * 127.5, 0.929 * shape))
        buf[n + 3] = Math.round(mix(buf[n + 3], 0.159 * 255, shape * 0.937))
      }
    }
    for (let j = 18 * res; j < 23 * res; j++)
      for (let i = 21 * res; i < 23 * res; i++) {
        const n = (j * side + i) * 4,
          dx = buf[n - 4] - buf[n + 4],
          dz = buf[n - side * 4] - buf[n + side * 4]
        const k = 127.5 / Math.hypot(dx, 255 / res, dz)
        buf[n + 1] = Math.round(127.5 + dx * k)
        buf[n + 2] = Math.round(127.5 + dz * k)
      }
  }
  /** Stamp the new branch into a private copy of the field. The turf shader,
   * collision, arrival tracks and terrain vertices all see the same samples. */
  private clearGlade() {
    const buf = this.rgba
    for (let j = 1; j < side - 1; j++) {
      const z = j / res - 22
      if (z < -13 || z > 2) continue
      for (let i = 22 * res; i < side - 1; i++) {
        const x = i / res - 22
        const n = (j * side + i) * 4,
          d = edgeAt(x, z)
        const edge = mix(0.53, 0.936, smooth(0.53, 2.13, x))
        const bed = smooth(0.18, 0.695, x) * (1 - smooth(0.163, edge, d)) * (1 - smooth(8, 10, x))
        const [u, , v] = stop.local(x, 0, z)
        const cabin = 1 - smooth(1, 1.33, Math.hypot(u / 3.67, v / 3.53))
        const lane = smooth(2.48, 4.73, x) * (1 - smooth(1.17, 2.03, Math.abs(u))) * (1 - smooth(12.6, 15, x))
        const clearing = Math.max(lane, cabin)
        if (!bed && !clearing) continue
        const original = (buf[n] * 2) / 255 - 0.25
        let h = mix(original, grade(x, z, 0.15) + 0.024 + 0.04 * smooth(0.05, 0.5, d), bed)
        h = mix(
          h,
          site.origin[1] - 0.002 + 0.009 * Math.sin(5 * x - 6 * z) * Math.cos(3 * z + 3 * x),
          clearing,
        )
        const turf = mix(
          mix(buf[n + 3] / 255, 0.14 + 0.28 * smooth(0.08, 0.62, d), bed),
          0.31 + 0.065 * Math.cos(3 * x - 4 * z) + 0.33 * smooth(0.32, 1.37, Math.abs(u)),
          clearing,
        )
        buf[n] = Math.round(clamp((h + 0.25) / 2) * 255)
        buf[n + 3] = Math.round(clamp(turf) * 255)
      }
    }
    for (let j = 9 * res; j < 24 * res; j++)
      for (let i = 22 * res; i < side - 1; i++) {
        const n = (j * side + i) * 4,
          dx = buf[n - 4] - buf[n + 4],
          dz = buf[n - side * 4] - buf[n + side * 4]
        const k = 127.5 / Math.hypot(dx, 255 / res, dz)
        buf[n + 1] = Math.round(127.5 + dx * k)
        buf[n + 2] = Math.round(127.5 + dz * k)
      }
  }
  height(x: number, z: number) {
    const sx = clamp((x + 22) * res, 0, side - 1.001),
      sz = clamp((z + 22) * res, 0, side - 1.001)
    const i = Math.floor(sx),
      j = Math.floor(sz),
      a = sx - i,
      b = sz - j
    const k = (j * side + i) * 4,
      m = k + side * 4,
      buf = this.rgba
    return (mix(mix(buf[k], buf[k + 4], a), mix(buf[m], buf[m + 4], a), b) * 2) / 255 - 0.25
  }
  floor(x: number, z: number) {
    const m =
      (this.height(x - 0.18, z) +
        this.height(x + 0.18, z) +
        this.height(x, z - 0.18) +
        this.height(x, z + 0.18)) *
      0.25
    const r = road(x, z)
    const h = mix(grade(x, z, r), m, 0.66 * smooth(0.16, 0.71, r))
    return mix(h, m, smooth(0.3, 3.3, x) * (1 - smooth(1.3, 3, edgeAt(x, z))))
  }
}
