import type { Land } from './land.ts'
import { angle, clamp, damp, mix, smooth, type Pair, type Point } from './math.ts'
import { site, stairFloor, stairsEnd, stop, beats, carriageSurface, frontMark } from './site.ts'
import { SpatialGate, type Sweep } from './volume.ts'
import { Passage } from './track.ts'

export type Motion = {
  forward: number
  side: number
  look: number
  tilt: number
  speed: number
  touch: boolean
}
export const still = (): Motion => ({ forward: 0, side: 0, look: 0, tilt: 0, speed: 1.45, touch: false })
export type Sound = 'spark' | 'release' | 'tinkle' | 'hinge' | 'wood' | 'moss' | 'brush' | 'player' | 'lure'
export type SoundCue = (sound: Sound, at: Point, gain?: number) => void

/** Native Path::at, time weighted Hermite. Only the optional walkthrough
 * reads the track. Walking, dragging or looking gives control straight back. */
export function cameraPath(csv: string) {
  const rows = csv
    .split('\n')
    .filter((l) => l.trim() && !l.startsWith('#'))
    .map((s) => s.split(',').map(Number))
  if (
    rows.length < 2 ||
    rows.some(
      (r, i) => r.length !== 8 || r.some((v) => !Number.isFinite(v)) || (i > 0 && rows[i - 1][0] >= r[0]),
    )
  )
    throw Error('Invalid camera track')
  return (t: number) => {
    let i = 1
    while (i < rows.length - 1 && rows[i][0] <= t) i++
    const a = rows[Math.max(0, i - 2)],
      b = rows[i - 1],
      c = rows[i],
      d = rows[Math.min(i + 1, rows.length - 1)]
    const span = c[0] - b[0],
      u = clamp((t - b[0]) / span)
    return b.map((v, j) => {
      const m = ((c[j] - a[j]) * span) / (c[0] - a[0]),
        n = ((d[j] - b[j]) * span) / (d[0] - b[0])
      return mix(v, c[j], u * u * (3 - 2 * u)) + u * (1 - u) * (m * (1 - u) - n * u)
    })
  }
}
function radial(x: number, z: number, cx: number, cz: number, r: number): Pair {
  const dx = x - cx,
    dz = z - cz,
    dist = Math.hypot(dx, dz)
  if (dist >= r) return [x, z]
  if (dist < 0.00001) return [cx + r, cz]
  return [cx + (dx * r) / dist, cz + (dz * r) / dist]
}

export class Walk {
  readonly land: Land
  readonly gate: SpatialGate
  readonly bell: SpatialGate
  readonly aisle: SpatialGate
  readonly meeting: Point = [0, 0, 0]
  readonly path: ReturnType<typeof cameraPath>
  private readonly entry: Point
  private readonly sound: SoundCue
  private readonly fern: Point
  private vx = 0
  private vz = 0
  // Match the native undergrowth spring. It trails the observer during a
  // stride, catches up on stopping and never sweeps across a reset.
  readonly groom: Point = [0, 0, 0]
  private readonly tug: Point = [0, 0, 0]
  private resetGrass() {
    for (let i = 0; i < 3; i++) {
      this.groom[i] = this.eye[i]
      this.tug[i] = 0
    }
  }
  private sweepGrass(dt: number) {
    if (Math.hypot(this.eye[0] - this.groom[0], this.eye[2] - this.groom[2]) > 1) this.resetGrass()
    for (let i = 0; i < 3; i++) {
      this.tug[i] += (225 * (this.eye[i] - this.groom[i]) - 20 * this.tug[i]) * dt
      this.groom[i] += this.tug[i] * dt
    }
  }
  get distance() {
    return this.stride
  }
  private stride = 0
  private lastStep = 0
  private flexV = 0
  private touched = false
  private sinceLook = 0
  private tilted = false
  private start: number | null = null
  private arrivedFrom: Pair | null = null
  private greetingAt = beats.settled
  private called: number | null = null
  private turned: number | null = null
  get hovering() {
    return this.called === null ? -1 : this.now - this.called
  }
  get leading() {
    return this.turned === null ? -1 : this.now - this.turned
  }
  // Leave room for both shoulders on a narrow screen. Sampled once when
  // the path is planned. Changing orientation never moves a planted foot.
  clearance = 0
  private _tracks: Passage[] = []
  get tracks() {
    return this._tracks
  }
  now = 0
  eye: Point = [0, 1.35, 0]
  yaw = 0
  pitch = -0.09
  focus = 3.4
  aperture = 1.5
  brush = 0
  tourLength = 45
  replay = false
  entries = 0
  get time() {
    return this.start === null ? -1 : this.now - this.start
  }
  get phase() {
    const t = this.time
    if (t < 0) return 'waiting'
    if (t < beats.spark) return 'listening'
    if (t < beats.open) return 'opening'
    if (t < beats.rise) return 'seated'
    if (t < beats.stride) return 'standing'
    if (t < Math.max(this._tracks[0].stopAt, this._tracks[1].stopAt)) return 'walking'
    return t < this.greetingAt ? 'arriving' : 'greeting'
  }
  constructor(
    land: Land,
    kernel: Sweep,
    path: ReturnType<typeof cameraPath>,
    entry: Point,
    fern: Point,
    sound: SoundCue = () => {},
  ) {
    this.land = land
    this.gate = new SpatialGate(kernel, site.approach)
    this.bell = new SpatialGate(kernel, site.wayfinder)
    this.aisle = new SpatialGate(kernel, site.aisle)
    this.entry = entry
    this.path = path
    this.sound = sound
    this.fern = fern
    this.reset()
  }
  private plan(x: number, z: number) {
    this._tracks = [
      new Passage(-1, [x, z], this.land, this.clearance),
      new Passage(1, [x, z], this.land, this.clearance),
    ]
    this.greetingAt = Math.max(beats.settled, ...this._tracks.map((track) => track.stopAt + 0.56))
    this.meeting[0] = (this.tracks[0].final[0] + this.tracks[1].final[0]) * 0.5
    this.meeting[2] = (this.tracks[0].final[1] + this.tracks[1].final[1]) * 0.5
    this.aisle.reset()
  }
  reset(replay = false) {
    this.vx =
      this.vz =
      this.stride =
      this.lastStep =
      this.brush =
      this.flexV =
      this.sinceLook =
      this.entries =
      this.now =
        0
    this.start = null
    this.tilted = false
    this.arrivedFrom = null
    this.called = this.turned = null
    this.touched = false
    this.gate.reset()
    this.bell.reset()
    this.plan(...frontMark(this.gate.volume))
    this.replay = replay
    this.eye = [...this.entry]
    this.resetGrass()
    this.yaw = 0
    this.pitch = -0.09
    this.focus = 3.4
    this.aperture = 1.5
  }
  /** Deterministic inspection of the same simulation by the production tests. */
  inspect(pose: number[], time: number, t: number) {
    this.reset()
    this.now = t
    const [x, y, z, yaw, pitch, focus = 3.4, aperture = 1.5] = pose
    this.eye = [x, y, z]
    this.resetGrass()
    this.yaw = yaw
    this.pitch = pitch
    this.focus = focus
    this.aperture = aperture
    this.tilted = true
    if (time >= 0) {
      this.start = t - time
      const center = site.approach.center
      this.gate.move(center, center, t, () => {})
    }
  }
  releaseTour() {
    this.tilted ||= this.replay
    this.replay = false
  }
  turn(dx: number, dy: number) {
    if (dx || dy) {
      this.tilted ||= this.replay
      this.replay = false
    }
    if (Math.abs(dy) > 0.0001) this.tilted = true
    this.yaw = angle(this.yaw + dx)
    this.pitch = clamp(this.pitch + dy, -1.55, 1.49)
  }
  ground(x: number, z: number) {
    return this.slide(x, z)[1]
  }
  private slide(x: number, z: number): Point {
    const land = this.land
    x = clamp(x, -16.6, 16.6)
    z = clamp(z, -16.6, 16.6)
    for (const [tx, tz, r] of land.trunks) {
      const min = r * 1.17 + 0.245
      if ((tx - x) ** 2 + (tz - z) ** 2 < min * min) [x, z] = radial(x, z, tx, tz, min)
    }
    let [u, , v] = stop.local(x, this.eye[1], z)
    const [prev, , pv] = stop.local(...this.eye)
    // A sealed hull has an elliptical footprint. Once both passengers clear
    // the lip, the central lane is a real staircase into the furnished cabin.
    const cleared = this.time > 6.67
    const inCabin = cleared && Math.abs(prev) < 0.72 && pv >= 0.31 && pv < 3.04
    if (cleared && (inCabin || (Math.abs(u) <= 0.695 && v > 1.7))) {
      const limit = mix(0.34, 0.69, smooth(0.7, 1.66, v))
      u = clamp(u, -limit, limit)
      v = Math.max(0.437, v)
    } else {
      const norm = Math.hypot(u / 3.886, v / 2.965)
      if (norm < 1) {
        u /= Math.max(0.0001, norm)
        v /= Math.max(0.0001, norm)
      }
      if (v > 2.12 && v < stairsEnd + 0.19 && Math.abs(u) < 1.17) {
        if (pv >= stairsEnd + 0.17 || Math.abs(prev) < 0.7) v = stairsEnd + 0.19
        else u = Math.sign(u || 1) * 1.17
      }
    }
    if (this.time >= beats.stride) {
      for (const track of this.tracks) {
        const pose = track.sample(this.time)
        if (pose.z > 2.85) [u, v] = radial(u, v, pose.x, pose.z, 0.399)
      }
    }
    const [sx, , sz] = stop.world(u, 0, v)
    let floor = land.floor(sx, sz)
    if (cleared && v > 0.35 && v < stairsEnd + 0.1 && Math.abs(u) < 0.73) {
      floor = stop.origin[1] + (stairFloor(v - 0.1) + stairFloor(v) + stairFloor(v + 0.1)) / 3
    }
    return [sx, floor, sz]
  }
  private sight() {
    const [x, y, z] = this.eye
    const alpha = Math.cos(this.pitch),
      dx = Math.sin(this.yaw) * alpha,
      dz = -Math.cos(this.yaw) * alpha,
      dy = Math.sin(this.pitch)
    const at = stop.local(x, y, z)
    if (at[2] < 12 && at[2] > 0 && Math.abs(at[0]) < 5 && this.time >= beats.stride) {
      let close = 10
      for (const track of this.tracks) {
        const p = track.sample(this.time)
        const [ax, ay, az] = stop.world(p.x, p.y + 1.44, p.z)
        const ahead = (ax - x) * dx + (az - z) * dz + (ay - y) * dy
        const offset = Math.hypot(ax - x - dx * ahead, az - z - dz * ahead)
        if (ahead > 0.2 && offset < clamp(0.58 * ahead, 0.345, 0.86)) close = Math.min(close, ahead)
      }
      if (close < 8) return Math.max(0.45, close - 0.112)
    }
    const consider = at[2] < 10.65 && at[2] > -9.61 && Math.abs(at[0]) < 10.3
    for (let d = 0.18; d < 6.8; d += 0.095) {
      const x1 = x + d * dx,
        y1 = y + d * dy,
        z1 = z + d * dz
      if (consider && carriageSurface(...stop.local(x1, y1, z1), this.time)) return d
      const fern = this.fern
      if ((x1 - fern[0]) ** 2 + (y1 - fern[1]) ** 2 + (z1 - fern[2]) ** 2 < 0.055)
        return Math.hypot(x - fern[0], y - fern[1], z - fern[2])
      if (
        y1 < this.land.height(x1, z1) + 0.06 ||
        this.land.trunks.some(([a, b, r]) => (x1 - a) ** 2 + (z1 - b) ** 2 < r * r)
      )
        return d
    }
    return 3.4
  }
  private fernMotion(dt: number, touch: boolean) {
    const [x, y, z] = this.eye,
      [fx, fy, fz] = this.fern
    const d = Math.hypot(fx - x, fz - z)
    const reach = clamp(1 - d / 0.54)
    const interact =
      touch &&
      d < 1.82 &&
      Math.abs(angle(Math.atan2(fx - x, z - fz) - this.yaw)) < 0.43 &&
      Math.abs(y - fy) < 1.12
    if (!this.touched && (interact || reach > 0.2)) {
      this.sound('brush', this.fern, 0.35)
      this.flexV += interact ? 19 : 6
    }
    this.touched = interact || reach > 0.2
    // src/grove/fern.rs, spring. Exact solution at any tick interval.
    const s = Math.sin(dt * 12),
      c = Math.cos(dt * 12),
      decay = Math.exp(-5.5 * dt)
    const a = this.brush - reach,
      b = (this.flexV + 5.5 * a) / 12
    const offset = decay * (a * c + b * s)
    this.brush = reach + offset
    this.flexV = decay * 12 * (b * c - a * s) - 5.5 * offset
  }
  private cue(previous: number, t: number) {
    if (t < 0) return
    const cue = (offset: number, name: Sound, gain: number, y: number, z: number) => {
      if (previous < offset && t >= offset) this.sound(name, stop.world(0, y, z), gain)
    }
    cue(0.01, 'hinge', 0.56, 1.88, 2.31)
    cue(0.38, 'spark', 0.94, 1.98, 2.5)
    cue(1.49, 'release', 0.38, 0.48, 3.06)
    cue(2.27, 'tinkle', 0.54, 2.57, 1.26)
    cue(2.83, 'wood', 0.28, 1.06, 1.13)
    cue(3.12, 'wood', 0.25, 1.15, 1.44)
    for (const track of this.tracks)
      for (const step of [track.contacts, track.sidesteps])
        for (const foot of step) {
          if (previous < foot.at && t >= foot.at)
            this.sound(
              foot.z < stairsEnd ? 'wood' : 'moss',
              stop.world(foot.x, foot.y, foot.z),
              track.side < 0 ? 0.55 : 0.41,
            )
        }
  }
  step(dt: number, input: Motion) {
    const before = this.time
    this.now += dt
    const old = this.eye,
      from = stop.local(...old)
    const length = Math.hypot(input.forward, input.side)
    if (length > 0.01 || input.touch) {
      this.tilted ||= this.replay
      this.replay = false
    }
    this.turn(input.look * dt, input.tilt * dt)
    let dir: Pair = [0, 0]
    if (this.replay) {
      const [, x, y, z, yaw, pitch, focus, aperture] = this.path(this.now)
      this.eye = [x, y, z]
      this.resetGrass()
      this.yaw = yaw
      this.pitch = pitch
      this.focus = focus
      this.aperture = aperture
      // Portrait composition puts the two tracks a little farther away.
      // Focus on the approaching faces, including across the end of replay.
      if (this.time > 7.12) {
        const mark = this.tracks[0].sample(this.time)
        const target = stop.local(...this.eye)[2] - mark.z - 0.112
        const follow = smooth(7.12, 9.33, this.time) * (1 - smooth(45, 47.8, this.now))
        this.focus = mix(focus, Math.max(0.63, target), follow)
        this.aperture = mix(aperture, 2.18, follow)
      }
      const t = this.now
      this.brush =
        t < 7.75
          ? 0
          : t < 11.9
            ? (1 - Math.exp(-5 * (t - 7.75))) * (0.55 + 0.15 * Math.cos(t * 3.4))
            : 0.416 * Math.exp(-4 * (t - 11.9)) * Math.cos(12 * (t - 11.9))
      if (t >= 7.75 && t - dt < 7.75) this.sound('brush', this.fern, 0.34)
      if (t >= this.tourLength) {
        this.replay = false
        this.tilted = true
      }
    } else {
      const sin = Math.sin(this.yaw),
        cos = Math.cos(this.yaw),
        k = 1 / Math.max(1, length)
      dir = [(sin * input.forward + cos * input.side) * k, (sin * input.side - cos * input.forward) * k]
      // Briefly settle a held approach at recognition. Any change of direction,
      // key release, or second step immediately cancels this easing.
      let speed = input.speed
      if (this.arrivedFrom) {
        // A half-tilted thumbstick still expresses the same bearing.
        const alignment = dir[0] * this.arrivedFrom[0] + dir[1] * this.arrivedFrom[1]
        if (length <= 0.01 || alignment < 0.915 * Math.min(1, length)) this.arrivedFrom = null
        else speed *= 1 - smooth(0, 0.16, this.time)
      }
      this.vx = damp(this.vx, dir[0] * speed, 14, dt)
      this.vz = damp(this.vz, dir[1] * speed, 14, dt)
      const [x, floor, z] = this.slide(old[0] + this.vx * dt, old[2] + this.vz * dt)
      const walked = Math.hypot(x - old[0], z - old[2])
      // Match the slight uphill approach in the shot. At hand-off the
      // viewer is standing on exactly the same ground as in free walk.
      const upright =
        (0.078 + 0.125 * (1 - smooth(4.06, 7.8, x))) *
        smooth(0.52, 3.41, x) *
        (1 - smooth(1.4, 3.32, Math.abs(z - stop.origin[2])))
      const eyeHeight =
        1.32 +
        upright +
        floor +
        Math.min(1, Math.hypot(this.vx, this.vz)) * 0.009 * Math.sin(this.stride * 9.52)
      if (this.stride > 0 || walked > 0.00001) this.eye = [x, damp(old[1], eyeHeight, 9, dt), z]
      // The keyboard-only centre line rises gently to follow the clearing.
      // Looking up or down even once gives the player the pitch for the run.
      if (!this.tilted) {
        const clearing = smooth(0.52, 0.963, sin) * smooth(-2.8, -4.77, z) * (1 - smooth(4.42, 8.26, x))
        this.pitch = damp(
          this.pitch,
          -0.09 + clearing * (0.211 - 0.044 * smooth(4.57, 9.6, this.time)),
          3.85,
          dt,
        )
      }
      this.fernMotion(dt, input.touch)
      this.sinceLook += dt
      if (this.sinceLook > 0.082) {
        this.sinceLook = 0
        this.focus = mix(this.focus, clamp(this.sight(), 0.36, 5.8), 0.37)
        this.aperture = mix(
          this.aperture,
          mix(
            this.focus < 1.2 ? 2.5 : this.time > beats.stride && this.focus < 2.18 ? 2.18 : 1.5,
            6.62,
            smooth(0.76, 1.34, -this.pitch),
          ),
          0.3,
        )
      }
    }
    this.sweepGrass(dt)
    this.stride += Math.hypot(this.eye[0] - old[0], this.eye[2] - old[2])
    const local = stop.local(...this.eye)
    if (this.stride - this.lastStep > 0.649) {
      this.lastStep = this.stride
      const boarding =
        this.time > 6.67 && Math.abs(local[0]) < 0.76 && local[2] > 0.35 && local[2] < stairsEnd
      this.sound(boarding ? 'wood' : 'player', this.eye, 0.24)
    }
    this.bell.move(from, local, this.now, (edge) => {
      if (edge === 'trigger' && this.start === null) {
        this.sound('lure', stop.world(0, 2.5, 2.7), 0.43)
        this.called = this.now
      }
    })
    if (this.hovering > 0.44 && this.turned === null && (Math.sin(this.yaw) > 0.519 || local[2] < 11.27)) {
      this.turned = this.now
    }
    this.gate.move(from, local, this.now, (edge) => {
      if (edge === 'trigger') {
        this.start = this.now
        this.entries++
        if (!this.replay && length > 0.01) {
          const magnitude = Math.min(1, length)
          this.arrivedFrom = [dir[0] / magnitude, dir[1] / magnitude]
        }
        this.plan(local[0], local[2])
      }
    })
    // A third volume is relative to the encounter marks, independent of
    // the position and bearing from which the first one was entered.
    if (this.time >= this.greetingAt) {
      const rel = (q: Point): Point => [q[0] - this.meeting[0], q[1], q[2] - this.meeting[2]]
      this.aisle.move(rel(from), rel(local), this.now, (edge) => {
        if (edge === 'trigger') for (const track of this.tracks) track.makeRoom(this.time, this.land)
      })
    }
    this.cue(before, this.time)
  }
}
