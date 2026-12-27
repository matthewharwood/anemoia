import { clamp, ease, mix, smooth, tau, type Pair } from './math.ts'
import { beats, doorway, stairFloor, stairsEnd } from './site.ts'
import type { Land } from './land.ts'
import { stop } from './site.ts'

export type Side = -1 | 1
export const sides = [-1, 1] as const
type Foot = { x: number; y: number; z: number; yaw: number; pitch: number; lift: number }
export type Contact = Foot & { leg: Side; at: number }
function foot(x: number, y: number, z: number, yaw: number): Foot {
  return { x, y, z, yaw, pitch: 0, lift: 0 }
}
function blend(a: Foot, b: Foot, t: number, height: number) {
  const f = ease(t),
    lift = Math.sin(Math.PI * t) ** 1.35
  return {
    x: mix(a.x, b.x, f),
    y: mix(a.y, b.y, f) + lift * height,
    z: mix(a.z, b.z, f),
    yaw: mix(a.yaw, b.yaw, f),
    pitch: Math.sin(2 * Math.PI * t) * (0.15 + 0.14 * (1 - t)) - 0.065 * lift,
    lift,
  }
}
const halfTurn = 1.27
const seatZ = 0.965
const seatX = 0.797
const lane = 0.415
const { landingY, thresholdZ, tread } = doorway
const start = stairsEnd + 0.235
const mid = (a: Foot, b: Foot) => ({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, z: (a.z + b.z) / 2 })
type ArcMark = { x: number; z: number; heading: number; distance: number }
/** A single arc per visitor, with parallel lanes. Arc-length samples keep the
 * footfall spacing steady even through tight turns. Always leave the stairs
 * head-on. Turn toward a visitor coming across the glade on either side. */
function approach(observer: Pair, space: number) {
  const dx = observer[0],
    dz = observer[1] - start
  const bearing = clamp(Math.atan2(dx, Math.max(1.05, dz)), -1.276, 1.276)
  const stopShort = 1.4715 + space
  const x = clamp(dx - Math.sin(bearing) * stopShort, -2.457, 2.457)
  const z = clamp(dz - Math.cos(bearing) * stopShort, 1.17, 4.172)
  const len = Math.hypot(x, z)
  const px = 0,
    pz = Math.min(0.424 * len, 0.75 * z)
  const qx = x - Math.sin(bearing) * len * 0.268,
    qz = z - Math.cos(bearing) * len * 0.268
  const samples: ArcMark[] = []
  let distance = 0
  for (let k = 0; k <= 32; k++) {
    const u = k / 32,
      v = 1 - u
    const a = 3 * v * v * u * px + 3 * v * u * u * qx + u * u * u * x
    const b = start + 3 * v * v * u * pz + 3 * v * u * u * qz + u * u * u * z
    const heading = Math.atan2(
      v * v * px + 2 * v * u * (qx - px) + u * u * (x - qx),
      v * v * pz + 2 * v * u * (qz - pz) + u * u * (z - qz),
    )
    const prev = samples[k - 1]
    if (prev) distance += Math.hypot(prev.x - a, prev.z - b)
    samples.push({ x: a, z: b, heading, distance })
  }
  const at = (d: number) => {
    let i = 1
    while (i < 32 && samples[i].distance < d) i++
    const a = samples[i - 1],
      b = samples[i],
      u = clamp((d - a.distance) / (b.distance - a.distance))
    return { x: mix(a.x, b.x, u), z: mix(a.z, b.z, u), heading: mix(a.heading, b.heading, u) }
  }
  return { at, distance, count: Math.max(3, Math.round((distance + 0.3 * Math.abs(bearing)) / 0.555)) }
}

/** Plan a pair of foot tracks once, in the shell frame. Each target has
 * a real tread height, or the height of the turf. A visitor moving after
 * recognition does not drag the planted tracks across the floor. */
export class Passage {
  readonly side: Side
  readonly rise: number
  readonly depart: number
  readonly stopAt: number
  readonly contacts: Contact[] = []
  readonly final: Pair
  readonly heading: number
  private readonly midline: ReturnType<typeof mid>[] = []
  readonly duration: number
  private asideAt = Infinity
  readonly sidesteps: Contact[] = []
  private readonly ready: Foot[] = []
  private readonly seated: Foot[] = []
  constructor(side: Side, visitor: Pair, land: Pick<Land, 'height'>, space = 0) {
    this.side = side
    const venn = side < 0
    this.rise = beats.rise + (venn ? 0 : 0.235)
    this.depart = beats.stride + (venn ? 0 : 0.263)
    const arc = approach(visitor, space)
    this.heading = arc.at(arc.distance).heading
    const walking = venn ? 0.465 : 0.457
    this.duration = (arc.count + 4 + doorway.steps) * walking
    this.stopAt = this.depart + this.duration
    for (const leg of sides) {
      const outer = leg === side
      this.seated.push(
        foot(
          side * (venn ? 0.328 : 0.36) + leg * 0.045,
          landingY,
          seatZ + (outer ? 0.254 : 0.027),
          -side * halfTurn + 0.16 * leg,
        ),
      )
      this.ready.push(foot(side * lane + leg * 0.116, landingY, outer ? 1.586 : 1.169, 0.145 * leg))
    }
    // Two inside, one per tread, then the moss. End by bringing the trailing
    // foot in, keeping the two women in their own left/right lanes.
    const sequence = [
      thresholdZ - 0.57,
      thresholdZ - 0.216,
      ...Array.from({ length: doorway.steps }, (_, i) => thresholdZ + (i + 0.49) * tread),
      start,
    ].map((z) => ({ x: side * lane, z, heading: 0, settle: 0 }))
    for (let k = 1; k <= arc.count + 1; k++) {
      const t = Math.min(1, k / arc.count)
      const d = arc.distance * t
      const mark = arc.at(d),
        sin = Math.sin(mark.heading),
        cos = Math.cos(mark.heading)
      const blend = smooth(0, 1, t)
      // On a tight bend the trailing shoulder closes the gap. Keep the
      // extra space until the pair are facing the visitor.
      const room = Math.max(1 - smooth(1.35, 2.3, arc.distance), smooth(0.23, 1.19, Math.abs(this.heading)))
      const across =
        side *
        (mix(lane, venn ? 0.342 : 0.352, blend) -
          0.043 * smooth(0.59, 1, t) * (1 - room) +
          0.014 * room * blend)
      const ahead = (venn ? 0.0465 : -0.0465) * blend - (k > arc.count ? 0.106 : 0)
      sequence.push({
        x: mark.x + cos * across + sin * ahead,
        z: mark.z - sin * across + cos * ahead,
        heading: mark.heading,
        settle: smooth(arc.distance - 0.818, arc.distance, d),
      })
    }
    const end = sequence[sequence.length - 2]
    this.final = [end.x, end.z]
    sequence.forEach((mark, i) => {
      const leg = (i % 2 === 0 ? -side : side) as Side
      const halfWidth = mix(0.084, venn ? 0.131 : 0.117, mark.settle)
      const x = mark.x + leg * halfWidth * Math.cos(mark.heading)
      const z = mark.z - leg * halfWidth * Math.sin(mark.heading)
      const [wx, , wz] = stop.world(x, 0, z)
      const y = z < stairsEnd ? stairFloor(z) : land.height(wx, wz) - stop.origin[1] + 0.008
      const yaw = mark.heading + leg * (0.079 + 0.071 * mark.settle) - side * 0.441 * mark.settle
      this.contacts.push({ ...foot(x, y, z, yaw), leg, at: this.depart + (i + 1) * walking })
    })
    this.midline.push(mid(this.ready[0], this.ready[1]))
    let prev = this.ready[this.side === 1 ? 1 : 0]
    for (const contact of this.contacts) {
      this.midline.push(mid(prev, contact))
      prev = contact
    }
  }
  /** A closer step after the greeting is an invitation to pass. Each
   * passenger takes one outward step, then brings in the trailing foot. */
  makeRoom(t: number, land: Pick<Land, 'height'>) {
    if (this.sidesteps.length || t < this.stopAt) return
    this.asideAt = t + (this.side < 0 ? 0.04 : 0.15)
    const sin = Math.sin(this.heading),
      cos = Math.cos(this.heading)
    for (let i = 0; i < 2; i++) {
      const leg = i === 0 ? this.side : (-this.side as Side)
      const f = this.leg(leg, this.stopAt)
      const across = 0.324 * this.side
      const x = f.x + cos * across - sin * 0.068,
        z = f.z - sin * across - cos * 0.068
      const [wx, , wz] = stop.world(x, 0, z)
      const y = land.height(wx, wz) - stop.origin[1] + 0.008
      this.sidesteps.push({
        ...foot(x, y, z, f.yaw - this.side * 0.37),
        leg,
        at: this.asideAt + 0.348 * (i + 1),
      })
    }
  }
  private leg(s: Side, t: number): Foot {
    const idx = s === -1 ? 0 : 1
    let stance = this.ready[idx]
    const outer = this.side === s
    if (t < this.depart) {
      const a = outer ? 0.45 : 0.025
      return blend(this.seated[idx], stance, clamp((t - this.rise - a) / (outer ? 0.62 : 0.68)), 0.084)
    }
    let last = this.depart
    for (const next of this.contacts) {
      if (next.leg === s) {
        if (t < last) return stance
        if (t < next.at) {
          const u = clamp((t - last - 0.031) / (next.at - last - 0.031))
          return blend(stance, next, u, 0.105 + Math.abs(stance.y - next.y) * 0.48)
        }
        stance = next
      }
      last = next.at
    }
    if (t > this.asideAt) {
      const step = this.sidesteps[outer ? 0 : 1]
      if (t >= step.at) return step
      if (t > step.at - 0.33) return blend(stance, step, clamp(1 - (step.at - t) / 0.33), 0.079)
    }
    return stance
  }
  sample(t: number) {
    const left = this.leg(1, t),
      right = this.leg(-1, t)
    const standing = smooth(this.rise + 0.13, this.depart, t)
    const turn = smooth(this.rise - 0.21, this.depart - 0.04, t)
    const leaning = Math.sin(Math.PI * smooth(this.rise - 0.17, this.depart, t))
    const n = this.contacts.length
    const cycle = clamp((t - this.depart) / this.duration) * n
    const i = Math.floor(cycle),
      u = cycle - i
    const speed =
      smooth(this.depart - 0.18, this.depart + 0.315, t) * (1 - smooth(this.stopAt - 0.86, this.stopAt, t))
    const marks = this.midline
    const prev = marks[Math.max(0, i - 1)],
      a = marks[i],
      b = marks[Math.min(n, i + 1)],
      next = marks[Math.min(n, i + 2)]
    // Hermite interpolation keeps root position and velocity continuous
    // across foot plants. At rest both endpoint tangents are zero.
    const path = (k: 'x' | 'z') => {
      const m = i === 0 ? 0 : 0.5 * (b[k] - prev[k])
      const n1 = i >= n - 1 ? 0 : 0.5 * (next[k] - a[k])
      return mix(a[k], b[k], u * u * (3 - 2 * u)) + u * (1 - u) * (m * (1 - u) - n1 * u)
    }
    const direction = (j: number) => {
      const a = marks[Math.max(0, j - 1)],
        b = marks[Math.min(n, j + 1)]
      if (j >= n - 1) return this.heading
      return Math.atan2(b.x - a.x, b.z - a.z)
    }
    const angle = mix(direction(i), direction(i + 1), smooth(0, 1, u))
    const stridePhase = Math.PI * cycle
    const swing = -this.side * Math.cos(stridePhase) * speed
    const sway = this.side * Math.sin(stridePhase) * speed
    const lead = smooth(this.rise - 0.12, this.depart - 0.005, t)
    const seatXPos = this.side * (seatX - 0.048)
    const aside = smooth(0.057, 0.693, t - this.asideAt)
    const lateral = 0.038 * sway + this.side * 0.324 * aside
    const x = mix(seatXPos, path('x'), lead) + lateral * Math.cos(angle) - 0.068 * aside * Math.sin(angle)
    const z = mix(seatZ, path('z'), standing) - lateral * Math.sin(angle) - 0.068 * aside * Math.cos(angle)
    const ground = mix(a.y, b.y, smooth(0.04, 0.935, u))
    const stepLevel = aside
      ? mix(ground, (this.sidesteps[0].y + this.sidesteps[1].y) * 0.5, aside) -
        0.021 * Math.sin(Math.PI * 2 * aside) ** 2
      : ground
    const yaw =
      mix(-this.side * halfTurn, angle, turn) -
      this.side *
        ((this.side < 0 ? 0.773 : 0.682) * smooth(this.stopAt - 0.72, this.stopAt + 0.28, t) + 0.21 * aside)
    const settle = smooth(this.stopAt - 0.14, this.stopAt + 0.56, t)
    const heelBeat = Math.exp(-Math.pow(Math.sin((u - 0.13) * Math.PI) / 0.543, 2)) * speed
    const bounce = (1 - Math.cos(cycle * tau - 0.61)) * 0.014 * speed
    return {
      left,
      right,
      x,
      y: stepLevel,
      z,
      yaw,
      standing,
      turn,
      leaning,
      cycle,
      speed,
      swing,
      sway,
      settle,
      heelBeat,
      bounce,
    }
  }
}
export type Pose = ReturnType<Passage['sample']>
