import type { Lesson } from '../game/lesson.ts'
import { hair } from './portrait.ts'
import * as T from 'three'
import { angle, clamp, mix, smooth, tau } from '../game/math.ts'
import { sides, type Pose, type Side } from '../game/track.ts'
import type { Scan, StopData } from './assets.ts'
import { dress, skin } from './wardrobe.ts'

const up = new T.Vector3(0, 1, 0)
const turn = (yaw: number) => new T.Quaternion().setFromAxisAngle(up, yaw)
const relative = (a: T.Quaternion, b: T.Quaternion) => a.clone().invert().multiply(b)
const rotation = (x: number, y: number, z: number) =>
  new T.Quaternion().setFromEuler(new T.Euler(x, y, z, 'YXZ'))
function aim(bind: T.Vector3, direction: T.Vector3, base = new T.Quaternion()) {
  const rest = bind.clone().normalize().applyQuaternion(base)
  return new T.Quaternion().setFromUnitVectors(rest, direction.normalize()).multiply(base)
}
type LegPose = {
  anchor: T.Vector3
  ankle: T.Vector3
  foot: T.Quaternion
  s: Side
  twist: number
  reach: number
}
export class Performer {
  readonly root: T.Group
  readonly side: Side
  readonly bones: Record<string, T.Bone> = {}
  private readonly restHeight: number
  private readonly clothes
  private readonly strands
  private readonly complexion
  private readonly legs: Record<string, { ankleHeight: number; upper: number; lower: number }> = {}
  private readonly length: number
  constructor(scan: Scan, face: T.Texture, side: Side, data: StopData, sky: T.Texture) {
    this.root = scan.scene
    this.side = side
    this.length = side < 0 ? 1.885 : 1.718
    this.root.name = side < 0 ? 'Venn' : 'Nella'
    const skinMesh = scan.mesh as T.SkinnedMesh<T.BufferGeometry, T.MeshStandardMaterial>
    if (!skinMesh.isSkinnedMesh) throw Error('Missing passenger skeleton')
    skinMesh.castShadow = true
    skinMesh.receiveShadow = true
    skinMesh.frustumCulled = false
    this.complexion = skin(skinMesh, face, side, this.length, data)
    for (const b of skinMesh.skeleton.bones) this.bones[b.name] = b
    const bones = this.bones
    this.restHeight = bones.Hips.position.y
    this.root.updateMatrixWorld(true)
    for (const suffix of ['R', 'L']) {
      this.legs[suffix] = {
        ankleHeight: bones['Foot' + suffix].getWorldPosition(new T.Vector3()).y,
        upper: bones['Shin' + suffix].position.length(),
        lower: bones['Foot' + suffix].position.length(),
      }
    }
    this.clothes = dress(bones, side, this.length, data, sky)
    this.strands = hair(bones.Head, side, this.length, data)
  }
  private target(s: Side, pose: Pose, yaw: number): LegPose {
    const suffix = s === -1 ? 'R' : 'L',
      leg = this.legs[suffix]
    const foot = s === -1 ? pose.right : pose.left
    const ankle = new T.Vector3(foot.x - pose.x, foot.y, foot.z - pose.z).applyAxisAngle(up, -yaw)
    const roll = foot.pitch
    ankle.y += leg.ankleHeight + Math.abs(Math.sin(roll)) * (roll > 0 ? 0.11 : 0.046) - 0.00065
    const anchor = this.bones['Thigh' + suffix].position.clone().applyQuaternion(this.bones.Hips.quaternion)
    const reach =
      ankle.y -
      anchor.y +
      Math.sqrt(
        Math.max(
          0,
          (leg.upper + leg.lower - 0.002) ** 2 - (ankle.x - anchor.x) ** 2 - (ankle.z - anchor.z) ** 2,
        ),
      )
    const twist = foot.yaw - yaw
    return { anchor, ankle, foot: rotation(roll, twist, 0), s, twist, reach }
  }
  /** Solve a triangle in the hip/ankle/pole plane. The pole stays forward
   * through the seated turn and when one leg is a stair below the other. */
  private solve(leg: LegPose, height: number, standing: number) {
    const { s, ankle, anchor, foot, twist } = leg
    const suffix = s === -1 ? 'R' : 'L',
      b = this.bones
    const { upper, lower } = this.legs[suffix]
    anchor.y += height
    const axis = ankle.clone().sub(anchor)
    const d = clamp(axis.length(), Math.abs(upper - lower) + 0.001, upper + lower - 0.0001)
    axis.normalize()
    const line = (upper * upper - lower * lower + d * d) / (2 * d)
    const bend = Math.sqrt(Math.max(0, upper * upper - line * line))
    const pole = new T.Vector3(s * mix(0.24, 0.07, standing), 0.03, 1).applyAxisAngle(up, twist * 0.54)
    pole.addScaledVector(axis, -axis.dot(pole)).normalize()
    const thigh = axis.clone().multiplyScalar(line).addScaledVector(pole, bend)
    const shin = axis.multiplyScalar(d).sub(thigh)
    const proximal = aim(b['Shin' + suffix].position, thigh, turn(twist * 0.5))
    const distal = aim(b['Foot' + suffix].position, shin, turn(twist * 0.8))
    b['Thigh' + suffix].quaternion.copy(relative(b.Hips.quaternion, proximal))
    b['Shin' + suffix].quaternion.copy(relative(proximal, distal))
    b['Foot' + suffix].quaternion.copy(relative(distal, foot))
  }
  private arm(s: Side, p: Pose, t: number) {
    const b = this.bones,
      suffix = s === 1 ? 'L' : 'R'
    const sway = p.swing * s
    const a = p.standing,
      c = Math.sin(t * 1.31 + s)
    const shoulder = b['Clavicle' + suffix]
    shoulder.rotation.set(
      0,
      -0.038 * sway,
      s * (0.017 + 0.015 * c - 0.052 * p.leaning - (this.side === s ? 0.052 : -0.007) * p.settle),
    )
    // Open the elbow as the palm passes the belt, then let the arm swing in
    // beside the thigh. Venn carries a satchel on her right hip.
    const bag = s < 0 && this.side < 0
    const moving = p.speed * (1 - sway * sway)
    const lifting = smooth(0.05, 0.56, p.turn) * (1 - smooth(0.92, 1, p.standing))
    const carry = lifting * Math.sin(Math.PI * p.turn) * (s === this.side ? 0.2 : 1)
    const guard =
      mix(
        s === this.side ? (bag ? 0.207 : 0.176) : 0,
        (bag ? 0.044 : this.side > 0 ? 0.056 : 0.012) +
          0.086 * moving +
          (s === 1 && this.side === 1 ? 0.02 : 0),
        a,
      ) +
      lifting * (this.side === s ? 0.018 : 0.098) +
      0.192 * carry
    const easeIn = (this.side === s ? (bag ? 0.031 : 0.024) : 0.02) * p.settle
    const armDirection = new T.Vector3(
      s * (mix(0.205 + guard, 0.264 + guard, a) - easeIn),
      mix(-0.845, -1, a) + 0.222 * carry,
      mix(
        0.48,
        -0.101 + 0.326 * sway + 0.024 * c - (s === this.side ? (bag ? 0.227 : 0.121) : -0.013) * p.settle,
        a,
      ),
    )
    const handDirection = new T.Vector3(
      s *
        (mix(
          -0.164 - 0.052 * (s === this.side ? 0 : 1),
          0.041 +
            0.032 * moving +
            0.04 * (1 - a) +
            (0.034 + (s === this.side ? (bag ? -0.003 : 0.038) : 0.002)) * p.settle,
          a,
        ) +
          lifting * (s === this.side ? 0.041 : 0.109)),
      mix(-0.31, -0.959, a) + 0.123 * p.leaning + 0.419 * carry,
      mix(
        0.918,
        0.236 + 0.306 * sway + 0.028 * c + (s === this.side ? (bag ? 0.044 : -0.024) : -0.042) * p.settle,
        a,
      ),
    )
    const upper = aim(b['Forearm' + suffix].position, armDirection)
    const ref = b['Twist' + suffix].position.clone().add(b['Hand' + suffix].position)
    const lower = aim(ref, handDirection)
    const roll = (q: number) =>
      new T.Quaternion().setFromAxisAngle(handDirection.normalize(), q * s).multiply(lower)
    const early = roll(0.493),
      late = roll(1.103),
      palm = roll(mix(1.28, 1.689, a) + 0.128 * sway + 0.062 * c)
    b['Arm' + suffix].quaternion.copy(relative(shoulder.quaternion, upper))
    b['Forearm' + suffix].quaternion.copy(relative(upper, early))
    b['Twist' + suffix].quaternion.copy(relative(early, late))
    b['Hand' + suffix].quaternion
      .copy(relative(late, palm))
      .multiply(rotation(-0.044 + 0.02 * c, 0, s * (0.042 + 0.028 * c)))
    for (let i = 0; i < 5; i++) {
      const flex = 0.157 + 0.051 * i + p.leaning * 0.078 + p.speed * 0.048 + 0.059 * p.settle * (1 + c)
      if (i === 4) {
        b['Finger4' + suffix].rotation.set(0.143, s * 0.27, -s * 0.46)
        b['Tip4' + suffix].rotation.set(0.089, -s * 0.079, -s * 0.128)
      } else {
        b['Finger' + i + suffix].rotation.set(-flex, -s * 0.036, s * (i - 1.5) * 0.04)
        b['Tip' + i + suffix].rotation.set(-0.097 - 0.904 * flex, -s * 0.088, s * (i - 1.5) * 0.016)
      }
    }
  }
  /** Finger-side contact, with the base left clear for the visitor.
   * Offsets are in the skinned hand's frame, including wrist pronation. */
  palm(s: Side) {
    const suffix = s > 0 ? 'L' : 'R',
      b = this.bones
    const p = b['Hand' + suffix]
    p.updateWorldMatrix(true, false)
    const knuckle = b['Finger1' + suffix].position.clone().lerp(b['Finger2' + suffix].position, 0.5)
    knuckle.multiplyScalar(0.872)
    knuckle.z += 0.071
    return knuckle.applyMatrix4(p.matrixWorld).add(new T.Vector3(0, -0.023, 0))
  }
  private present(s: Side, reach: number, load: number, time: number) {
    const weight = Math.max(reach, load)
    if (weight <= 0) return
    const b = this.bones,
      suffix = s > 0 ? 'L' : 'R'
    const outer = s === this.side,
      receive = this.side < 0
    const shoulder = b['Clavicle' + suffix]
    const sway = 0.019 * Math.sin(time * 1.85 + this.side)
    const arm = b['Arm' + suffix],
      elbow = b['Forearm' + suffix],
      fore = b['Twist' + suffix],
      hand = b['Hand' + suffix]
    const upper = new T.Vector3(
      s * mix(receive ? -0.264 : 0.419, outer ? 0.112 : receive ? -0.236 : 0.153, reach),
      mix(-0.942, receive ? -0.762 : -0.649, reach),
      mix(-0.153, 0.86, reach),
    )
    const lower = new T.Vector3(
      mix(receive ? -0.55 : s * 0.21, outer ? -0.252 : receive ? -0.423 : this.side * 0.621, reach),
      mix(-0.82, (receive ? 0.063 : 0.16) + sway, reach),
      mix(0.497, 0.965, reach),
    )
    const bind = fore.position.clone().add(hand.position)
    const q1 = aim(elbow.position, upper)
    const q2 = aim(bind, lower)
    const fingers = lower.clone()
    fingers.y = 0.046 + 0.049 * reach
    const axis = new T.Vector3(0, 0, 1)
    const flip = new T.Quaternion().setFromAxisAngle(axis, Math.atan2(-bind.x, -bind.y))
    const orient = rotation(-Math.PI * 0.5, 0, 0).multiply(flip)
    const palm = aim(bind, fingers, orient)
    palm.premultiply(new T.Quaternion().setFromAxisAngle(fingers.normalize(), s * 1.53))
    const q3 = q2.clone().slerp(palm, 0.472)
    arm.quaternion.slerp(relative(shoulder.quaternion, q1), weight)
    elbow.quaternion.slerp(relative(q1, q2), weight)
    fore.quaternion.slerp(relative(q2, q3), weight)
    hand.quaternion.slerp(relative(q3, palm), weight)
    for (let i = 0; i < 5; i++) {
      const flex = 0.102 + (0.08 * i) / 4 + 0.065 * load
      const knuckle =
        i === 4 ? rotation(0.061, s * 0.24, -s * 0.294) : rotation(-flex, 0, s * (i - 1.5) * 0.038)
      const tip = i === 4 ? rotation(-0.112, s * 0.095, -s * 0.113) : rotation(-0.365 - 0.143 * load, 0.01, 0)
      b['Finger' + i + suffix].quaternion.slerp(knuckle, weight)
      b['Tip' + i + suffix].quaternion.slerp(tip, weight)
    }
  }

  update(p: Pose, t: number, now: number, eye: T.Vector3, lesson?: Lesson) {
    const b = this.bones,
      side = this.side
    const offset = side < 0 ? 0.72 : 3.6
    const breath = Math.sin(now * (side < 0 ? 1.62 : 1.81) + offset)
    const looking = smooth(1.12, 3.41, t)
    const heading = angle(Math.atan2(eye.x - p.x, eye.z - p.z) - p.yaw)
    // Break eye contact if the visitor walks behind, with no wrap at ±pi.
    const lookAt = heading * (1 - smooth(1.54, 2.96, Math.abs(heading)))
    const torsoTurn = p.settle * clamp(lookAt, -1.14, 1.14) * 0.158
    this.root.position.set(p.x, 0, p.z)
    this.root.rotation.y = p.yaw + torsoTurn
    b.Hips.rotation.set(0.043 * p.leaning, 0.091 * p.swing, 0.041 * p.sway + 0.046 * side * p.settle, 'YXZ')
    const r = this.target(-1, p, this.root.rotation.y),
      l = this.target(1, p, this.root.rotation.y)
    const nominal = mix(
      side < 0 ? 0.571 : 0.555,
      this.restHeight - 0.046 + p.bounce + 0.018 * p.settle,
      p.standing,
    )
    const h = Math.min(nominal + p.y, r.reach, l.reach)
    b.Hips.position.set(0, h, 0)
    this.solve(r, h, p.standing)
    this.solve(l, h, p.standing)
    b.ToeR.rotation.x = -Math.max(0, p.right.pitch) * 0.5
    b.ToeL.rotation.x = -Math.max(0, p.left.pitch) * 0.5
    const turnTo = clamp(lookAt - torsoTurn, -1.03, 1.03) * looking
    b.Spine.rotation.set(
      0.072 * (1 - p.standing) + 0.325 * p.leaning + 0.008 * breath,
      -0.103 * p.swing + 0.092 * turnTo,
      -0.03 * p.sway - 0.063 * p.settle * side,
    )
    b.Chest.rotation.set(
      0.022 - 0.045 * p.settle + 0.098 * p.leaning + 0.012 * breath + 0.013 * p.heelBeat,
      -0.072 * p.swing + 0.123 * turnTo - 0.109 * side * p.settle,
      -0.024 * p.sway + 0.017 * side * p.settle,
    )
    b.Chest.scale.set(1 + breath * 0.002, 1 + breath * 0.0035, 1 + breath * 0.011)
    const headHeight = h + 0.407 * this.length
    const pitch = clamp(Math.atan2(headHeight - eye.y, Math.hypot(eye.x - p.x, eye.z - p.z)), -0.38, 0.315)
    const watchStep = smooth(4.03, 4.93, t) * (1 - smooth(5.55, 6.7, t))
    const tilt = (side > 0 ? 0.159 : -0.063) * p.settle + 0.018 * Math.sin(now * 0.939 + offset)
    const nod = 0.009 * breath + 0.014 * p.heelBeat
    b.Neck.rotation.set(-0.146 * p.leaning + 0.057 * watchStep, 0.287 * turnTo + 0.049 * p.swing, tilt * 0.33)
    b.Head.rotation.set(
      mix(0.048, pitch, looking) +
        0.012 -
        (side < 0 ? 0.078 : 0.019) * p.settle -
        0.175 * p.leaning +
        0.112 * watchStep +
        nod,
      0.44 * turnTo + 0.031 * side * p.settle + 0.036 * Math.sin(now * 0.768 + offset) + 0.041 * p.swing,
      tilt * 0.67,
    )
    b.Hair.rotation.set(
      -0.074 * p.leaning + 0.029 * p.heelBeat + 0.027 * Math.sin(now * 1.44),
      -0.063 * turnTo,
      0.05 * p.sway,
    )
    if (b.Satchel) b.Satchel.rotation.set(-0.095 * p.swing, -0.075 * p.heelBeat, 0.046 * p.sway)
    for (const s of sides) this.arm(s, p, now + offset)
    this.complexion.speech.value.set(0, 0)
    if (lesson) {
      const cue = lesson.speech,
        speaking = cue.actor === this.root.name
      if (speaking) this.complexion.speech.value.set(cue.jaw, cue.shape)
      const done = smooth(0.87, 1.96, lesson.elapsed('jar'))
      const taken = smooth(0.85, 1.91, lesson.elapsed('gift'))
      if (side > 0) {
        this.present(-1, lesson.offer, p.settle * (1 - done), now)
        this.present(1, lesson.gift, p.settle * (1 - taken), now)
      } else this.present(1, lesson.receiving, smooth(0.83, 1.3, lesson.elapsed('collector')), now)
      const attention = side > 0 ? Math.max(lesson.offer, lesson.gift) : lesson.receiving
      b.Head.rotation.x += 0.051 * attention + (speaking ? 0.014 * Math.sin(4.3 * cue.at) : 0)
    }
    const blink = (now + offset) % (side < 0 ? 4.62 : 3.95)
    this.complexion.blink.value = 1 - smooth(0.015, 0.106, Math.abs(blink - 0.117))
    this.complexion.gaze.value.set(
      clamp(0.41 * turnTo, -0.128, 0.128),
      0.079 * p.settle + 0.02 * Math.sin(now * 0.86) + p.speed * 0.03 * Math.sin(tau * p.cycle),
    )
    this.clothes(now, p)
    this.strands(now, p)
  }
}
