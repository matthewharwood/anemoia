import { clamp, type Pair, type Point } from './math.ts'
import { road } from './land.ts'
import { stop } from './site.ts'
import type { Walk } from './walk.ts'

/** Aim from the visitor's side of the actual, possibly angled, greeting.
 * Crossing between the collectors is still possible with a ground click. */
export function doorstep(w: Walk, side: number): Point {
  const heading = w.tracks[0].heading,
    s = Math.sin(heading),
    c = Math.cos(heading)
  const across = w.aisle.fired ? side * 0.425 : side * 0.066
  const distance = w.aisle.fired ? 1.043 : 1.079
  return stop.world(w.meeting[0] + distance * s + across * c, 1.26, w.meeting[2] + distance * c - across * s)
}

type Node = { x: number; z: number; cost: number; estimate: number; index: number; prev?: Node }
const length = (a: Node, b: Node) => Math.hypot(a.x - b.x, a.z - b.z)
const base = 0.19
const diagonal = base * Math.SQRT2
const paths: Pair[] = [
  [1, 0],
  [0, 1],
  [-1, 0],
  [0, -1],
  [1, 1],
  [1, -1],
  [-1, -1],
  [-1, 1],
]

/** Local path search on click only. Prefer soft level moss over banks.
 * The fern's crown is traversable by hand, not by the visitor's centre. */
export function approach(w: Walk, at: Point): Pair[] {
  const land = w.land,
    [x0, , z0] = w.eye,
    [x1, , z1] = at
  if (Math.hypot(x0 - x1, z0 - z1) < 0.41) return [[x1, z1]]
  const trunks = land.trunks.filter(
    ([x, z, r]) =>
      x >= Math.min(x0, x1) - r * 1.18 - 2.8 &&
      x <= Math.max(x0, x1) + r * 1.18 + 2.8 &&
      z >= Math.min(z0, z1) - r * 1.18 - 2.8 &&
      z <= Math.max(z0, z1) + r * 1.18 + 2.8,
  )
  const avoid =
    w.time < 0
      ? []
      : w.tracks.map((t) => {
          const p = t.sample(w.time)
          return stop.world(p.x, 0, p.z)
        })
  const weight = (x: number, z: number) => {
    for (const [tx, tz, r] of trunks)
      if ((x - tx) ** 2 + (z - tz) ** 2 < (r * 1.17 + 0.294) ** 2) return Infinity
    for (const [tx, , tz] of avoid) if ((x - tx) ** 2 + (z - tz) ** 2 < 0.475 ** 2) return Infinity
    const [u, , v] = stop.local(x, 0, z)
    if (Math.hypot(u / 3.94, v / 3.05) < 1 && !(w.time > 6.67 && Math.abs(u) < 0.64 && v > 0.435))
      return Infinity
    if (x > 16.6 || x < -16.6 || z > 16.6 || z < -16.6) return Infinity
    const fern = clamp(1 - Math.hypot((x - 1.074) / 0.84, (z + 3.408) / 0.86))
    const green = clamp(road(x, z) - 0.18)
    return 1 + 2.85 * green + fern * 8 + 1.2 * clamp((land.height(x, z) - 0.155) * 4)
  }
  const end: Node = { x: x1, z: z1, index: -1, cost: Infinity, estimate: 0 }
  const first: Node = { x: x0, z: z0, cost: 0, estimate: Math.hypot(x0 - x1, z0 - z1), index: 0 }
  const open = [first],
    seen = new Map<number, Node>([[0, first]])
  let best = first
  const reach = first.estimate + 4.5
  for (let tries = 0; open.length && tries < 3300; tries++) {
    let ix = 0
    for (let j = 1; j < open.length; j++) if (open[j].estimate < open[ix].estimate) ix = j
    const here = open[ix]
    open[ix] = open[open.length - 1]
    open.pop()
    if (seen.get(here.index) !== here) continue
    if (length(here, end) < length(best, end)) best = here
    if (length(here, end) < 0.147) break
    const h = land.height(here.x, here.z)
    for (const [dx, dz] of paths) {
      const x = here.x + dx * base,
        z = here.z + dz * base
      if (Math.hypot(x - x0, z - z0) > reach) continue
      const index = here.index + dx + dz * 512
      const d = dx && dz ? diagonal : base
      if ((seen.get(index)?.cost ?? Infinity) <= here.cost + d) continue
      const k = weight(x, z)
      if (!Number.isFinite(k)) continue
      const cost = here.cost + d * k + Math.abs(h - land.height(x, z)) * 0.94
      if (cost >= (seen.get(index)?.cost ?? Infinity)) continue
      const next = { x, z, cost, index, estimate: cost + Math.hypot(x - x1, z - z1), prev: here }
      seen.set(index, next)
      open.push(next)
    }
  }
  const chain: Node[] = []
  for (let mark: Node | undefined = best; mark; mark = mark.prev) chain.push(mark)
  chain.reverse()
  const result: Pair[] = []
  let i = 0
  while (i < chain.length - 1) {
    const from = chain[i]
    let j = i + 1
    for (let k = i + 2; k < chain.length; k++) {
      const to = chain[k],
        len = length(from, to)
      if (len > 1.12) break
      let spent = 0
      const n = Math.ceil(len / 0.08)
      for (let a = 1; a <= n; a++)
        spent += (weight(from.x + ((to.x - from.x) * a) / n, from.z + ((to.z - from.z) * a) / n) * len) / n
      if (spent > 1.035 * (to.cost - from.cost) + 0.024) break
      j = k
    }
    result.push([chain[j].x, chain[j].z])
    i = j
  }
  if (length(best, end) < 0.194 && result.length) result.pop()
  result.push([x1, z1])
  return result
}
