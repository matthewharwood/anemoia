import { approach, doorstep } from './approach.ts'
import speech from '../../../assets/encounters/first-catch/speech.json' with { type: 'json' }
import { angle, clamp, mix, smooth, type Point } from './math.ts'
import { stop } from './site.ts'
import { still, type Motion, type Walk } from './walk.ts'

// Values are the repr(u32) codes in src/collection.rs. Only that kernel
// can change ownership. This module directs movement and performances.
export const stages = [
  'waiting',
  'offered',
  'receiving',
  'borrowed',
  'equipped',
  'catching',
  'filled',
  'returning',
  'reward',
  'taking',
  'complete',
] as const
export type Stage = (typeof stages)[number]
const items = ['clear', 'rose', 'selected', 'occupied', 'mint'] as const
const actions = ['greet', 'jar', 'pocket', 'butterfly', 'collector', 'gift', 'settled'] as const
export type Pick = 'jar' | 'pocket' | 'butterfly' | 'collector' | 'gift'
export type Target = { id: Pick | 'follow'; position: Point }
type Action = (typeof actions)[number]
type Kernel = (stage: number, action: number) => number
type Listen = (name: string, at: number, pan: number, level: number) => void

export const guide: { at: number; id: Pick }[] = [
  { at: 52.16, id: 'jar' },
  { at: 57.18, id: 'pocket' },
  { at: 68.53, id: 'butterfly' },
  { at: 81.69, id: 'collector' },
  { at: 88.35, id: 'gift' },
]
export const flightTime = 7.817
export const perch: Point = [0.721, 1.087, -3.635]

type Line = { id: number; at: number }
const neutral = { actor: '', text: '', jaw: 0, shape: 0, at: -1, duration: 0 }
export class Lesson {
  private code = 0
  private kernel: Kernel
  private say: Listen
  private walk: Walk
  private sequence: Line[] = []
  private spoken?: Line
  private scheduled: { name: string; at: number; level: number; pan: number }[] = []
  private since = 0
  private trip?: {
    point: Point
    trail: [number, number][]
    action?: Pick
    aim: Point
    since: number
    progress: number
    closest: number
  }
  private course = 0
  // Timestamps belong to this session. A missed click never advances a clock.
  readonly marks = new Map<Action, number>()
  readonly record: { at: number; event: Action; stage: Stage }[] = []
  constructor(kernel: Kernel, walk: Walk, say: Listen) {
    this.kernel = kernel
    this.walk = walk
    this.say = say
    if (this.kernel(0, 0) !== 1) throw Error('Missing First Catch kernel')
  }
  reset() {
    this.code = this.since = this.course = 0
    this.spoken = this.trip = undefined
    this.sequence.length = this.scheduled.length = this.record.length = 0
    this.marks.clear()
  }
  get stage() {
    return stages[this.code]
  }
  get item() {
    return items[this.kernel(this.code, 7)]
  }
  get busy() {
    return this.kernel(this.code, 8) > 0
  }
  get selected() {
    return this.item === 'selected'
  }
  get age() {
    return this.walk.now - this.since
  }
  get headingTo() {
    return this.trip?.point
  }
  get wants(): Pick | undefined {
    switch (this.stage) {
      case 'offered':
        return 'jar'
      case 'borrowed':
        return 'pocket'
      case 'equipped':
        return 'butterfly'
      case 'filled':
        return 'collector'
      case 'reward':
        return 'gift'
    }
  }
  elapsed(event: Action) {
    const time = this.marks.get(event)
    return time === undefined ? -1 : this.walk.now - time
  }
  get speech() {
    if (!this.spoken) return neutral
    const { id, at } = this.spoken
    const line = speech[id - 1],
      sec = this.walk.now - at
    if (sec < 0 || sec > line.duration) return neutral
    const f = (sec + 0.018) * 30,
      i = Math.floor(f)
    const sample = (a: number[]) => mix(a[i] ?? 0, a[i + 1] ?? 0, f - i) / 255
    return {
      actor: line.actor,
      text: line.text,
      jaw: sample(line.jaw),
      shape: sample(line.shape),
      at: sec,
      duration: line.duration,
    }
  }
  get offer() {
    const up = Math.max(smooth(3.1, 6.22, this.elapsed('greet')), smooth(0, 0.74, this.elapsed('jar')))
    return up * (1 - smooth(1.09, 2.25, this.elapsed('jar')))
  }
  get receiving() {
    return (
      smooth(2.18, 5.22, this.elapsed('butterfly')) *
      (1 - 0.53 * smooth(1.04, 2.31, this.elapsed('collector')))
    )
  }
  get gift() {
    return (
      Math.max(smooth(2.01, 4.96, this.elapsed('collector')), smooth(0, 0.74, this.elapsed('gift'))) *
      (1 - smooth(1.09, 2.28, this.elapsed('gift')))
    )
  }
  private queue(id: number, delay: number) {
    const last = this.sequence.at(-1) ?? this.spoken
    const at = Math.max(this.walk.now + delay, last ? last.at + speech[last.id - 1].duration + 0.195 : 0)
    this.sequence.push({ id, at })
  }
  private sound(name: string, delay: number, level: number, pan = 0) {
    this.scheduled.push({ name, at: this.walk.now + delay, level, pan })
  }
  private advance(event: Action) {
    const next = this.kernel(this.code, actions.indexOf(event))
    if (next === this.code) return false
    this.code = next
    this.since = this.walk.now
    this.marks.set(event, this.since)
    this.record.push({ at: this.since, event, stage: this.stage })
    switch (event) {
      case 'greet':
        this.queue(1, 0.12)
        this.queue(2, 4.86)
        break
      case 'jar':
        this.sequence = this.sequence.filter((s) => s.id !== 2)
        this.sound('rim', 0.53, 0.296, 0.064)
        this.sound('fold', 1.94, 0.14)
        this.queue(3, 2.39)
        break
      case 'pocket':
        this.sound('chime', 0, 0.16)
        this.sound('wing', 0.28, 0.169, 0.1)
        this.queue(4, 3.75)
        break
      case 'butterfly':
        this.sequence = this.sequence.filter((s) => s.id !== 3 && s.id !== 4)
        this.sound('catch', 0.534, 0.129)
        this.sound('rim', 0.643, 0.266)
        this.sound('wing', 1.28, 0.085)
        this.queue(5, 2.24)
        break
      case 'collector':
        this.sequence = this.sequence.filter((s) => s.id !== 5)
        this.sound('rim', 0.52, 0.231, -0.125)
        this.queue(6, 1.38)
        this.queue(7, 3.725)
        break
      case 'gift':
        this.sound('rim', 0.58, 0.295, 0.063)
        this.sound('chime', 1.865, 0.218)
        break
    }
    return true
  }
  cancelApproach() {
    this.trip = undefined
  }
  // Clicks and the tour share exactly the same transitions. A distant
  // target queues a walk rather than asking for a second, timed input.
  select(target: Target, scripted = false) {
    if (target.id === 'follow' && this.stage === 'waiting' && this.walk.time < 0) {
      this.walk.releaseTour()
      this.travel(stop.world(0, 1.53, 9.01), stop.world(0, 1.78, 3.15))
      return true
    }
    if (this.wants !== target.id) return false
    const w = this.walk
    if (!scripted) w.releaseTour()
    this.cancelApproach()
    if (!scripted && target.id !== 'pocket') {
      const bug = target.id === 'butterfly'
      const point: Point = bug ? [0.354, perch[1], -4.009] : doorstep(w, target.id === 'collector' ? -1 : 1)
      const d = Math.hypot(w.eye[0] - point[0], w.eye[2] - point[2])
      const aim = bug ? perch : target.position
      if (d > (bug ? 0.109 : 0.22) || (bug && this.elapsed('pocket') < flightTime)) {
        this.travel(point, aim, target.id)
        return true
      }
    }
    return this.advance(target.id)
  }
  private travel(point: Point, aim: Point, action?: Pick) {
    const w = this.walk
    this.trip = {
      point,
      aim,
      action,
      trail: approach(w, point),
      since: w.now,
      progress: w.now,
      closest: Infinity,
    }
  }
  move(point: Point) {
    if (this.busy) return
    this.walk.releaseTour()
    this.travel(point, point)
  }
  steer(input: Motion): Motion {
    // One click commits the arm to a contact. During the short reach
    // the grasp must remain within arm's length even if a key is held.
    if (this.busy) return still()
    const trip = this.trip
    if (!trip) return input
    if (input.forward || input.side || input.look || input.tilt || input.touch) {
      this.trip = undefined
      return input
    }
    const w = this.walk,
      [x, y, z] = w.eye
    const dist = (p: [number, number]) => Math.hypot(p[0] - x, p[1] - z)
    while (trip.trail.length > 1 && dist(trip.trail[0]) < 0.343) {
      trip.trail.shift()
      trip.closest = Infinity
    }
    const next = trip.trail[0],
      r = dist(next)
    const onward = trip.trail.length > 1
    const gap = Math.hypot(trip.aim[0] - x, trip.aim[2] - z)
    const yaw = Math.atan2(next[0] - x, z - next[1])
    const look = Math.atan2(trip.aim[0] - x, z - trip.aim[2])
    const aimAtEnd = trip.aim !== trip.point
    const close = onward || !aimAtEnd ? 0 : smooth(0.89, 0.201, r)
    const delta = angle(yaw - w.yaw)
    const facing = angle(yaw + angle(look - yaw) * close - w.yaw)
    const aim = aimAtEnd ? mix(-0.081, Math.atan2(trip.aim[1] - y, gap), close) : -0.087
    const motion = still()
    motion.look = clamp(facing * 5.1, -2.28, 2.28)
    motion.tilt = clamp((aim - w.pitch) * 4.2, -1.57, 1.57)
    if (r < trip.closest - 0.009) {
      trip.closest = r
      trip.progress = w.now
    }
    if (r > (trip.action ? 0.054 : 0.123)) {
      if (w.now - trip.progress > 2.28) {
        this.trip = undefined
        return input
      }
      motion.speed = onward ? 1.375 : clamp(r * 3.95, 0.142, 1.375)
      const go = Math.max(close, smooth(1.52, 0.34, Math.abs(delta)))
      motion.forward = Math.cos(delta) * go
      motion.side = Math.sin(delta) * go
    } else if (!aimAtEnd || (Math.abs(facing) < 0.081 && Math.abs(aim - w.pitch) < 0.083)) {
      if (trip.action === 'butterfly' && this.elapsed('pocket') < flightTime) return motion
      if (trip.action) this.advance(trip.action)
      this.trip = undefined
      return input
    }
    return motion
  }
  step() {
    const w = this.walk,
      t = w.now
    if (this.code === 0 && w.phase === 'greeting') {
      const [x, , z] = stop.world(...w.meeting)
      if (Math.hypot(x - w.eye[0], z - w.eye[2]) < 3.85) this.advance('greet')
    }
    if (!w.replay) {
      // Pull focus by the same amount when the visitor is in control.
      // The exit falloff gives the player a clear view of the return path.
      const seal = this.elapsed('butterfly')
      const gift = this.elapsed('gift')
      const lens = (at: number) => smooth(0.21, 1.92, at) * (1 - smooth(3.1, 4.72, at))
      const focus = Math.max(lens(seal), lens(gift))
      if (focus) {
        w.focus = mix(w.focus, gift > 0 ? 0.385 : 0.346, focus * 0.158)
        w.aperture = mix(w.aperture, 4.86, focus * 0.177)
      }
    }
    const ms = this.kernel(this.code, 8)
    if (ms && this.age * 1000 + 0.00001 >= ms) this.advance('settled')
    if (w.replay && this.course < guide.length && guide[this.course].at <= t + 0.000001) {
      const item = guide[this.course]
      if (this.select({ id: item.id, position: perch }, true)) this.course++
    }
    while (this.sequence.length && t >= this.sequence[0].at) {
      const line = (this.spoken = this.sequence.shift()!)
      const left = speech[line.id - 1].actor === 'Venn'
      this.say(
        'line' + line.id,
        t,
        left ? -0.096 : 0.103,
        [0.781, 0.817, 0.843, 0.754, 0.643, 0.783, 0.81][line.id - 1],
      )
    }
    for (let i = this.scheduled.length - 1; i >= 0; i--) {
      const note = this.scheduled[i]
      if (t < note.at) continue
      this.say(note.name, t, note.pan, note.level)
      this.scheduled.splice(i, 1)
    }
  }
}
