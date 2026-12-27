import fitted from '../../../assets/encounters/first-catch/grip.json' with { type: 'json' }
import * as T from 'three'
import { angle, clamp, ease, mix, smooth, type Point } from '../game/math.ts'
import { stop } from '../game/site.ts'
import { perch, type Lesson, type Pick, type Target } from '../game/lesson.ts'
import type { Walk } from '../game/walk.ts'
import type { Grove } from '../grove/grove.ts'
import type { StopData } from './assets.ts'
import type { LastStop } from './last-stop.ts'
import { Walker, Hand, type HandPose } from './traveller.ts'
import { Flint, vessel } from './vessel.ts'

const v = (x = 0, y = 0, z = 0) => new T.Vector3(x, y, z)
const frame = (forward: T.Vector3, back: T.Vector3) => {
  const y = forward.clone().normalize()
  const x = y.clone().cross(back).normalize()
  return new T.Quaternion().setFromRotationMatrix(new T.Matrix4().makeBasis(x, y, x.clone().cross(y)))
}
const up = v(0, 1, 0)
// Palm down at rest, palm up below the jar. The two poses are nearly
// 180° apart, so a shortest-arc slerp can change direction mid-reach as
// the player breathes. Use the same thumb-up waypoint in both directions.
const sideOn = frame(v(-0.426, 0.198, -0.882), v(0.887, -0.104, -0.45))
function bend(p: HandPose, q: HandPose, t: number, yaw: number): HandPose {
  const rotation = p.rotation.clone()
  if (t >= 1) rotation.copy(q.rotation)
  else if (t > 0) {
    const mid = new T.Quaternion().setFromAxisAngle(up, -yaw).multiply(sideOn)
    rotation.slerp(mid, t).slerp(mid.slerp(q.rotation, t), t)
  }
  return {
    position: p.position.clone().lerp(q.position, t),
    rotation,
    grip: mix(p.grip, q.grip, t),
    relax: mix(p.relax, q.relax, t),
  }
}
const span = (a: number, b: number, x: number) => ease(clamp((x - a) / (b - a)))
const mark = v(...perch)
// The same copper eyespots pass low over the path, brush the dew fern,
// go around the trunk and enter the seal. No replacement insect at capture.
const prologue = new T.CatmullRomCurve3([
  v(-0.86, 1.07, -1.32),
  v(-0.514, 0.77, -1.74),
  v(-0.106, 0.179, -1.569),
  v(0.08, 0.164, -1.871),
  v(0.187, 0.235, -2.148),
  v(0.43, 0.642, -2.661),
  v(0.537, 1.083, -3.16),
  mark,
])
// Position marks in world space, one every half second starting just
// after selection. The butterfly circles clear of the player before
// tracking back along the other side of the bend.
const flight = new T.CatmullRomCurve3([
  v(4.58, 1.62, -5.43),
  v(4.323, 1.621, -5.48),
  v(4.15, 1.56, -5.31),
  v(3.77, 1.469, -4.98),
  v(3.29, 1.467, -4.895),
  v(2.56, 1.491, -4.92),
  v(1.94, 1.394, -5.25),
  v(1.23, 1.261, -5.48),
  v(0.86, 1.259, -5.72),
  v(0.39, 1.319, -5.739),
  v(0.25, 1.35, -5.511),
  v(0.197, 1.29, -5.24),
  v(0.33, 1.317, -4.94),
  v(0.46, 1.23, -4.6),
  v(0.58, 1.16, -4.08),
  mark,
])
const point = (p: T.Vector3) => p.toArray() as Point
const world = (c: T.Camera, x: number, y: number, z: number) =>
  v(x, y, z).applyQuaternion(c.quaternion).add(c.position)
function restHand(c: T.PerspectiveCamera, w: Walk, legs: Walker, s: number): HandPose {
  const now = w.now
  const breath = Math.sin(now * 2.87 + 0.553 * s),
    motion = legs.swing * s
  const tilt = smooth(0.434, 1.35, -w.pitch)
  const size = Math.tan((0.5 * c.fov * Math.PI) / 180) / c.zoom
  const width = size * c.aspect
  const reach = mix(0.399, 0.551, tilt) + motion * 0.032
  const ax = clamp(reach * width * mix(0.811, 0.884, tilt), 0.121, 0.347)
  const ay = -reach * size * mix(1.126, 0.506, tilt) + 0.006 * breath + 0.011 * motion
  const pos = world(c, (ax + 0.016 + 0.016 * motion) * s, ay, -reach)
  const forward = v(
    -s * mix(0.314, 0.202, tilt),
    mix(0.293, 0.8761, tilt) + 0.031 * breath,
    mix(-0.922, -0.35, tilt),
  )
  const back = v(s * mix(0.24, 0.89, tilt), 0.75 - 0.659 * tilt, 0.443 + 0.077 * tilt)
  return {
    position: pos,
    rotation: c.quaternion.clone().multiply(frame(forward, back)),
    grip: 0,
    relax: 0.87 + 0.104 * breath + 0.064 * motion,
  }
}
// Keep the palm and five contact points fixed in jar space as the rim
// pitches. On the near side of the exchange the forearm can roll outwards,
// leaving a window between the fingers and the butterfly.
const tiltGrip = 0.361
const clearBow = 0.218
function grip(item: T.Group, roll: number, factor = 1): HandPose {
  const orient = item.quaternion.clone().multiply(new T.Quaternion().setFromAxisAngle(up, roll))
  const rotation = orient.clone().multiply(new T.Quaternion().fromArray(fitted.rotation))
  const offset = v().fromArray(fitted.translation).applyQuaternion(orient)
  return { position: item.position.clone().add(offset), rotation, grip: factor, relax: 0 }
}

export class Collection {
  readonly glass = new Flint()
  readonly legs: Walker
  readonly left: Hand
  readonly right: Hand
  readonly rose: T.Group
  readonly mint: T.Group
  readonly targets: Target[] = []
  private readonly cast: LastStop
  private readonly grove: Grove
  readonly insect = v()
  readonly leftPalm = v()
  readonly rightPalm = v()
  readonly giftPalm = v()
  constructor(scene: T.Scene, data: StopData, cast: LastStop, grove: Grove) {
    this.legs = new Walker(scene, data, grove)
    this.left = new Hand(scene, data, -1)
    this.right = new Hand(scene, data, 1)
    this.rose = vessel(data, scene, false, this.glass)
    this.mint = vessel(data, scene, true, this.glass)
    this.cast = cast
    this.grove = grove
  }
  reset(w: Walk) {
    this.legs.reset(w)
    this.targets.length = 0
  }
  step(w: Walk, dt: number) {
    this.legs.step(w, dt)
  }
  private first(w: Walk, h: number) {
    const m = this.cast.moth
    if (w.time >= 0 || w.hovering >= 1.06) return
    const at = -w.eye[2]
    const travel = clamp(at / 3.131 + 0.11 * smooth(1.58, 2.21, at) * (1 - smooth(2.21, 3.131, at)))
    const depart = smooth(3.177, 3.927, at)
    const early = prologue.getPoint(travel)
    const air = 1 - smooth(0.883, 1, travel) + depart
    early.x += 0.025 * Math.sin(4.76 * w.now) * air
    early.y += 0.024 * Math.cos(6.31 * w.now) * air + 0.006 * Math.sin(2.135 * w.now)
    const peeking = v(0.45, 1.41, -5.26)
    early.lerp(peeking, depart)
    if (w.hovering >= 0) early.lerp(m.point(), smooth(0, 1.06, w.hovering))
    const align = m.root.quaternion.clone()
    m.follow(early, mix(0.12, 0.28, travel), w.now, air, 0.093 + 0.099 * air, h)
    m.root.rotateX(-smooth(0.42, 1.26, -w.pitch) * 1.233)
    m.root.quaternion.slerp(align, smooth(0.22, 1.06, w.hovering))
  }
  private away(w: Walk, l: Lesson, height: number) {
    const m = this.cast.moth
    const select = l.elapsed('pocket')
    if (select < 0.09) return
    const leaving = smooth(0.09, 0.838, select)
    const returning = clamp((select - 0.317) / 7.5)
    const through = 1 - smooth(0.81, 1, returning)
    const fly = leaving * through
    const aim = flight.getPoint(returning)
    aim.y += 0.036 * fly * Math.sin(w.now * 7.61) + 0.008 * Math.sin(w.now * 2.233)
    aim.x += 0.049 * fly * Math.sin(w.now * 6.37) + 0.01 * Math.cos(w.now * 1.56)
    aim.z += 0.015 * Math.sin(w.now * 1.41)
    const here = m.point().lerp(aim, leaving)
    const align = m.root.quaternion.clone()
    m.follow(here, 1.12 + angle(w.yaw - 1.12) * leaving, w.now, fly, 0.155 * leaving + 0.182 * fly, height)
    m.root.quaternion.slerp(align, 1 - leaving)
  }
  draw(w: Walk, c: T.PerspectiveCamera, l: Lesson, height: number) {
    this.legs.draw(w)
    this.targets.length = 0
    const now = w.now,
      actors = this.cast.cast,
      m = this.cast.moth
    this.first(w, height)
    this.away(w, l, height)
    this.insect.copy(m.point())
    const left = restHand(c, w, this.legs, -1)
    let right = restHand(c, w, this.legs, 1)
    const tilt = smooth(0.28, 1.49, -w.pitch)
    const edge = clamp(c.aspect * 0.347, 0.265, 0.512)
    const elbow = (s: number, extending = 0) =>
      world(
        c,
        s * mix(edge, 0.262, extending),
        -0.592 - tilt * 0.078 + 0.175 * extending,
        -0.139 - 0.369 * tilt - 0.244 * extending,
      )
    this.left.draw(left, elbow(-1))
    const ready = w.time > 0.4
    const rose = this.rose,
      mint = this.mint
    rose.visible = mint.visible = ready
    this.rightPalm.copy(actors[1].palm(-1))
    this.giftPalm.copy(actors[1].palm(1))
    this.leftPalm.copy(actors[0].palm(1))
    rose.position.copy(this.rightPalm)
    mint.position.copy(this.giftPalm)
    rose.rotation.set(0, stop.yaw, 0)
    mint.rotation.set(0, stop.yaw + 0.052, 0)
    const toPlayer = (item: T.Group, from: T.Vector3, at: number, end: T.Vector3, gift = false) => {
      const grasp = span(0.53, 0.98, at)
      const transfer = span(0.863, gift ? 1.911 : 2.14, at)
      const reach = span(0.01, 0.754, at)
      item.position.copy(from).lerp(end, transfer)
      item.position.y += 0.069 * Math.sin(transfer * Math.PI)
      item.rotation.y = stop.yaw + angle(-w.yaw - stop.yaw) * transfer + (gift ? 0.052 * (1 - transfer) : 0)
      item.rotation.z = -0.119 * Math.sin(transfer * Math.PI)
      right = bend(right, grip(item, mix(0.086, tiltGrip, transfer), grasp), reach, w.yaw)
      right.position.x += 0.035 * Math.cos(w.yaw) * Math.sin(reach * Math.PI)
      right.position.z += 0.035 * Math.sin(w.yaw) * Math.sin(reach * Math.PI)
    }
    const loan = l.elapsed('jar')
    const caught = l.elapsed('butterfly')
    const returnTime = l.elapsed('collector'),
      award = l.elapsed('gift')
    if (loan >= 0 && caught < 0) {
      const pocket = world(c, 0.119, -0.568, -0.245)
      toPlayer(rose, this.rightPalm, loan, pocket)
      // The item really travels past the bottom of the lens before being
      // pocketed. The selected tool has no persistent first-person model.
      right = bend(right, restHand(c, w, this.legs, 1), span(2.12, 2.94, loan), w.yaw)
      if (loan >= 2.14) rose.visible = false
    }
    if (caught >= 0) {
      const lift = span(0.26, 0.91, caught)
      const wing = this.insect.clone().lerp(mark, lift)
      wing.y += 0.089 * lift
      wing.x -= 0.032 * lift
      const start = world(c, 0.145, -0.591, -0.286)
      const rise = span(0.338, 1.343, caught)
      const trapped = span(1.213, 1.449, caught)
      const display = span(1.321, 2.372, caught)
      const stow = span(3.15, 5.34, caught)
      const depth = mix(0.351, 0.434, stow)
      const side = clamp(
        ((depth * Math.tan((c.fov * Math.PI) / 360) * c.aspect) / c.zoom) * 0.49,
        0.073,
        0.196,
      )
      const idle = world(
        c,
        mix(0.018, side, stow) + 0.007 * Math.sin(now * 2.6),
        mix(0.016, -0.121, stow) + 0.007 * Math.sin(now * 2.3) + this.legs.swing * 0.014,
        -depth,
      )
      // Align in the horizontal plane before the upper bevel reaches the
      // lowest hind wing. The last twelve centimetres of travel are vertical.
      const align = span(0.346, 1.022, caught)
      const takeoff = start.y
      const center = start.lerp(wing, align)
      center.y = mix(takeoff, wing.y, rise) - 0.061 * Math.sin(Math.PI * rise)
      center.lerp(idle, display)
      const offer = span(0.04, 1.03, returnTime)
      center.lerp(this.leftPalm, offer)
      center.y += 0.066 * Math.sin(offer * Math.PI)
      rose.position.copy(center)
      rose.rotation.set(
        -0.122 * Math.sin(align * Math.PI) + 0.113 * display * (1 - offer),
        -w.yaw + angle(stop.yaw + 0.138 + w.yaw) * offer - clearBow * display * (1 - offer),
        0.104 * Math.sin(display * Math.PI) + 0.014 * stow * Math.sin(now * 2.21) * (1 - offer),
        'YXZ',
      )
      const release = span(0.931, 1.37, returnTime)
      const withdraw = span(1.102, 1.973, returnTime)
      const hold = grip(rose, mix(tiltGrip + clearBow * display, 0.084, offer), 1 - release)
      // The wrist must first reach below the lens for the selected
      // tool. Instantly switching to the grip here would jump a frame.
      const fetch = span(0, 0.414, caught)
      right = bend(right, hold, fetch * (1 - withdraw), w.yaw)
      right.position.x += 0.039 * Math.sin(Math.PI * withdraw) * Math.cos(w.yaw)
      // The butterfly crosses the open lip from above. Only then does
      // its local flight volume become the interior of the travelling glass.
      const inside = vectorAround(center, now)
      this.insect.copy(wing).lerp(inside, trapped)
      m.follow(
        this.insect,
        w.yaw,
        now,
        Math.max(lift * (1 - trapped), 0.086 * trapped),
        0.167 - 0.123 * trapped,
        height,
        smooth(0.785, 1.032, caught) * (1 - smooth(1.211, 1.615, caught)),
      )
    }
    if (award >= 0) {
      const end = span(2.1, 3.589, award)
      const prize = world(
        c,
        0.035 + 0.032 * end + 0.004 * Math.sin(now * 2.19),
        -0.017 - 0.055 * end + 0.006 * Math.sin(now * 2.143),
        -0.373 - 0.046 * end,
      )
      toPlayer(mint, this.giftPalm, award, prize, true)
      const keep = span(5.64, 6.84, award)
      mint.position.y -= 0.611 * keep
      if (keep > 0)
        right = bend(grip(mint, tiltGrip), restHand(c, w, this.legs, 1), span(6.61, 7.61, award), w.yaw)
      if (keep >= 1) mint.visible = false
    }
    const contact = award >= 0 ? mint : rose
    if (contact.visible && right.grip > 0.01) {
      this.right.vesselBase.set(0, -0.076, 0).applyQuaternion(contact.quaternion).add(contact.position)
    } else {
      this.right.vesselBase.set(0, -20, 0)
    }
    this.right.draw(right, elbow(1, smooth(0.58, 0.805, right.position.distanceTo(c.position)) * (1 - tilt)))
    this.grove.uniforms.brush.value += 0.094 * Math.sin(Math.PI * clamp(caught / 0.824))
    const target = (id: Pick, p: T.Vector3) => this.targets.push({ id, position: point(p) })
    if (w.time < 0 && l.stage === 'waiting' && m.root.visible) {
      this.targets.push({ id: 'follow', position: point(this.insect) })
    }
    if (l.wants === 'jar') target('jar', rose.position)
    if (l.wants === 'gift') target('gift', mint.position)
    if (l.wants === 'butterfly') target('butterfly', this.insect)
    if (l.wants === 'collector') {
      target('collector', this.leftPalm)
      for (const actor of actors)
        target('collector', actor.bones.Chest.getWorldPosition(v()).add(v(0, 0.114, 0)))
    }
  }
}

function vectorAround(center: T.Vector3, t: number) {
  return center
    .clone()
    .add(v(0.0024 * Math.sin(t * 4.11), 0.004 + 0.011 * Math.cos(t * 3.81), 0.0023 * Math.sin(t * 3.84)))
}
