import * as T from 'three'
import surface from '../../../assets/encounters/first-catch/visitor.wesl?raw'
import { clone } from 'three/addons/utils/SkeletonUtils.js'
import type { StopData } from './assets.ts'
import { clamp, mix, angle, ease, damp } from '../game/math.ts'
import { stop, stairsEnd } from '../game/site.ts'
import type { Walk } from '../game/walk.ts'
import type { Grove } from '../grove/grove.ts'

// The native surface owns the measured joint centres. Keep these short
// math functions in sync with the hand and foot meshes in both builds.
const skinFunctions = surface
  .slice(surface.indexOf('fn fingertip('), surface.indexOf('@fragment'))
  .replaceAll(/vec([234])<f32>/g, 'vec$1')
  .replaceAll(/\bf32\b/g, 'float')
  .replaceAll(/fn (\w+)\((.+?)\) -> (\w+)/g, '$3 $1($2)')
  .replaceAll(/(?:let |var )?(\w+):(\w+)/g, '$2 $1')
if (
  !skinFunctions.startsWith('vec4 fingertip(') ||
  !['cuticle', 'dermal_tint', 'skin_light'].every((name) => skinFunctions.includes('vec3 ' + name + '('))
)
  throw new Error('First Catch surface signature changed')

// Thin gold stitch and laurel worked into the surface in bind space.
// The pattern rides the sleeve or hem without swimming during a step.
const gilt = `
float wire(float d,float thickness){return 1.-smoothstep(thickness,thickness+max(.00045,fwidth(d)*.71),abs(d));}
float sprig(vec2 p){
  float m=wire(p.y-.043*sin(80.*p.x)*p.x,.00053);
  vec2 stem=p;
  stem.x=mod(stem.x+.016,.032)-.016;
  stem.y=abs(stem.y);
  float off=stem.x*.63+.0043;
  float leaf=length(vec2(stem.x*.215,stem.y-off));
  float petals=(1.-smoothstep(.00108,.0026,leaf))*smoothstep(-.006,0.,stem.x);
  return max(m,max(wire(stem.y-off,.00024)*smoothstep(-.008,-.004,stem.x)*(1.-smoothstep(.002,.007,stem.x)),petals));
}
`
const vector = (x = 0, y = 0, z = 0) => new T.Vector3(x, y, z)
const up = vector(0, 1, 0)
const yawQ = (yaw: number) => new T.Quaternion().setFromAxisAngle(up, -yaw)
const between = (a: T.Vector3, b: T.Vector3) =>
  new T.Quaternion().setFromUnitVectors(a.clone().normalize(), b.clone().normalize())
const yawDelta = (a: number, b: number) => angle(b - a)

function skin(o: T.Mesh, data: StopData, linen = false, base = vector(0, -20, 0)) {
  const m = (o.material as T.MeshStandardMaterial).clone()
  o.material = m
  const hand = /Gilded/.test(o.name)
  const complexion = linen
    ? ''
    : `
       vec3 eyeWorld=inverseTransformDirection(normalize(vViewPosition),viewMatrix);
       vec4 nailBed=fingertip(seated,${hand},1000.*length(fwidth(seated)));
       outgoingLight=skin_light(outgoingLight,nWorld,eyeWorld,sunFleck,fibre)*dermal_tint(seated,${hand});
       outgoingLight=cuticle(outgoingLight,nailBed,rim,capLight*(.51+.49*sunFleck));
       `
  const ornament = linen
    ? `
       float dist=seated.y-.638;
       float thread=max(wire(dist-.0075,.00127),wire(dist-.0115,.00048));
       float laurel=sprig(vec2(seated.x,dist-.026-.005*cos(64.*seated.x)));
       float gold=max(thread,laurel);
       `
    : hand
      ? `
       float longStem=seated.x+.014*cos(17.*seated.y)+.002*sin(37.*seated.y);
       float gold=sprig(vec2(.79*seated.y,longStem))*smoothstep(-.227,-.169,seated.y)*(1.-smoothstep(-.037,.021,seated.y));
       `
      : 'float gold=0.;'
  m.envMapIntensity = 0.29
  m.roughness = linen ? 0.86 : 0.767
  // Tripo bakes a studio sheen into the roughness map. Use the grove sky instead.
  if (!linen) m.roughnessMap = null
  m.metalness = 0.018
  m.normalScale.setScalar(linen ? 0.92 : hand ? 0.251 : 0.182)
  if (linen) m.color.setRGB(0.89, 0.865, 0.786)
  else m.color.setRGB(0.895, 0.854, 0.877)
  m.onBeforeCompile = (shader) => {
    shader.uniforms.vesselBase = { value: base }
    shader.uniforms.dermis = { value: linen ? data.linen : data.pores }
    shader.uniforms.lightLeaks = { value: data.grain }
    shader.vertexShader =
      'varying vec3 seated,fieldPoint,restN;\n' +
      shader.vertexShader
        .replace('#include <begin_vertex>', '#include <begin_vertex>\nseated=position;restN=normal;')
        .replace(
          '#include <project_vertex>',
          '#include <project_vertex>\nfieldPoint=(modelMatrix*vec4(transformed,1.)).xyz;',
        )
    shader.fragmentShader =
      'varying vec3 seated,fieldPoint,restN; uniform sampler2D dermis,lightLeaks;uniform vec3 vesselBase;\n' +
      gilt +
      (linen ? '' : skinFunctions) +
      shader.fragmentShader
        .replace(
          '#include <map_fragment>',
          `#include <map_fragment>
       // Bind-space fibres stay on the hand through the entire wrist roll.
       vec3 area=pow(abs(restN),vec3(4.));
       area/=max(.001,dot(area,vec3(1.)));
       vec3 uv3=seated*${linen ? '6.2' : '8.11'};
       float pores=dot(area,vec3(texture2D(dermis,uv3.yz).g,texture2D(dermis,uv3.xz).g,texture2D(dermis,uv3.xy).g));
       float fibre=pores-${linen ? '.30' : '.434'};
       float pressure=1.-smoothstep(.034,.082,distance(vesselBase,fieldPoint));
       float coloration=texture2D(lightLeaks,2.8*seated.xy+seated.z*vec2(1.11,.71)).r-.265;
       float crease=0.;
       float knuckles=0.;
       ${
         hand
           ? `
       vec2 p=seated.xy;
       float palmSide=(1.-smoothstep(-.27,.64,restN.z))*(1.-smoothstep(.036,.043,abs(p.x)));
       float pad=p.y-.032-.27*p.x-8.3*p.x*p.x+.0011*(pores-.43);
       float fold=p.y-.055+.42*p.x-6.4*p.x*p.x-.00097*(pores-.43);
       float pulse=p.y-.11*p.x+2.44*p.x*p.x+(pores-.43)*.0014;
       crease=.69*palmSide*(1.-smoothstep(.016,.034,abs(p.x)))*(.175*wire(fold,.00012)+.102*wire(pad,.000095)+.122*wire(pulse,.00013)+.081*wire(pulse+.003,.00008));
       knuckles=clamp(smoothstep(.127,.16,p.y)+.71*exp(-8600.*(p.y-.091)*(p.y-.091))+.64*exp(-5100.*(p.y-.13)*(p.y-.13)),0.,1.);
       `
           : linen
             ? ''
             : `knuckles=.89*smoothstep(.095,.19,-seated.z)*(1.-smoothstep(.049,.084,seated.y))+.52*exp(-728.*(seated.y-.445)*(seated.y-.445));`
       }
       float emboss=fibre*${linen ? '.88' : '.51'}-crease*.24;
       diffuseColor.rgb*=1.+clamp(fibre*${linen ? '.58' : '.88'}+.31*coloration,-.33,.41);
       diffuseColor.rgb*=mix(vec3(1.),vec3(1.16,.865,.826),knuckles);
       diffuseColor.rgb*=1.-.89*crease;`,
        )
        .replace(
          '#include <normal_fragment_maps>',
          `#include <normal_fragment_maps>
       vec3 lineX=dFdx(-vViewPosition),lineY=dFdy(-vViewPosition);
       vec3 rollX=cross(lineY,normal),rollY=cross(normal,lineX);
       float baseArea=dot(lineX,rollX);
       vec3 ridge=sign(baseArea)*(dFdx(emboss)*rollX+dFdy(emboss)*rollY);
       normal=normalize(normal-${linen ? '.00034' : '.00022'}*ridge/max(abs(baseArea),1e-8));`,
        )
        .replace(
          '#include <opaque_fragment>',
          `
       vec3 nWorld=inverseTransformDirection(normal,viewMatrix);
       vec2 sunFleckUV=fieldPoint.xz+vec2(-.56,.431)*fieldPoint.y;
       float sieve=texture2D(lightLeaks,sunFleckUV*.34).r;
       float fleck=texture2D(lightLeaks,sunFleckUV*1.84).r;
       vec2 bend=sunFleckUV+vec2(.021*sin(23.*sunFleckUV.y),.018*cos(29.*sunFleckUV.x));
       float dapples=.19*cos(bend.x*26.+bend.y*17.)+.17*sin(bend.y*33.-bend.x*17.)
        +.14*cos(bend.x*63.-bend.y*33.);
       float sunFleck=.198+.71*smoothstep(.105,.438,dapples+.089*fleck);
       float rim=pow(1.-clamp(dot(normal,normalize(vViewPosition)),0.,1.),2.67);
       float capLight=clamp(dot(nWorld,normalize(vec3(.59,.83,-.53))),0.,1.);
       float sky=clamp(.13+.87*nWorld.y,0.,1.);
       vec3 warm=vec3(1.,.917,.821);
       float glint=pow(max(0.,dot(normal,normalize(vViewPosition+vec3(.06,.26,.23)))),12.);
       outgoingLight*=vec3(.934,.781,1.084)*(.743+.167*sunFleck);
       outgoingLight+=diffuseColor.rgb*vec3(.096,.078,.142)*(.56+.61*sky);
       outgoingLight+=warm*capLight*(.012+.241*sunFleck*sunFleck)*(.41+diffuseColor.r);
       outgoingLight+=vec3(.243,.126,.105)*rim*(.298+capLight)+warm*glint*(.01+.091*sunFleck*capLight);
       // A little amber bounce, broken leaf light and contact on the palm.
       float broken=.13*cos(bend.x*96.+bend.y*61.)+.12*sin(bend.y*138.-bend.x*64.);
       float sunspot=smoothstep(.18,.427,dapples+broken+.15*(fleck-.27));
       outgoingLight*=vec3(1.066,1.027,.983)*(.979+.066*(sieve-.27));
       outgoingLight+=vec3(.63,.477,.31)*sunspot*pow(capLight,1.31)*(.42+diffuseColor.rgb);
       outgoingLight+=vec3(.139,.043,.031)*rim*(.13+.52*knuckles);
       outgoingLight*=1.+.32*(1.-smoothstep(.055,.59,fieldPoint.y));
       outgoingLight*=mix(vec3(1.),vec3(.67,.49,.46),pressure);
       outgoingLight*=1.-.29*crease;
       ${complexion}
       ${ornament}
       outgoingLight=mix(outgoingLight,vec3(1.412,.666,.126)*(.295+.13*pores+.53*sunFleck+.44*rim+.46*glint),.89*gold);
       #include <opaque_fragment>
       gl_FragColor.a=.37;`,
        )
  }
  m.customProgramCacheKey = () => (linen ? 'linen-hem' : hand ? 'leaf-work' : 'elf-skin')
}

type Step = {
  x: number
  y: number
  z: number
  yaw: number
  tilt: number
  bank: number
  lift: number
  flex: number
}
function sole(): Step {
  return { x: 0, y: 0, z: 0, yaw: 0, tilt: 0, bank: 0, lift: 0, flex: 0 }
}
type Swing = { index: number; source: Step; land: Step; age: number; span: number }
// Leave a small stagger at rest. A large stagger folds the rear knee
// into the eye line, hiding the instep even when both feet are planted.
const leadAtRest = (side: number) => 0.161 + side * 0.009
const placement = (x: number, z: number, yaw: number, side: number, lead: number) => {
  const sin = Math.sin(yaw),
    cos = Math.cos(yaw)
  return { x: x + side * 0.103 * cos + lead * sin, z: z + side * 0.103 * sin - lead * cos }
}
function plant(w: Walk, x: number, z: number, yaw: number): Step {
  const [u, , v] = stop.local(x, 0, z),
    stairs = w.time > 6.67 && v < stairsEnd + 0.13 && v > 0.35 && Math.abs(u) < 0.73
  const ground = (x: number, z: number) => (stairs ? w.ground(x, z) : w.land.height(x, z))
  const sin = Math.sin(yaw),
    cos = Math.cos(yaw)
  const heel = ground(x - sin * 0.033, z + cos * 0.033)
  const ball = ground(x + sin * 0.132, z - cos * 0.132)
  const center = ground(x, z)
  const bank = clamp(
    (ground(x + 0.037 * cos, z + 0.037 * sin) - ground(x - 0.037 * cos, z - 0.037 * sin)) / 0.074,
    -0.15,
    0.15,
  )
  const tilt = clamp(Math.atan2(ball - heel, 0.165), -0.223, 0.223)
  const y = Math.max(center, heel + 0.03 * tilt, ball - 0.136 * tilt) + 0.007
  return { x, y, z, yaw, tilt, bank, lift: 0, flex: 0 }
}

/** Feet live in world space. A step is one toe-off, lift, roll, plant.
 * The pelvis and knees solve against the two fixed contacts every frame. */
export class Walker {
  readonly root: T.Group
  private b: Record<string, T.Bone> = {}
  private steps: Step[] = [sole(), sole()]
  private moving?: Swing
  private prevX = 0
  private prevZ = 0
  private vx = 0
  private vz = 0
  private heading = 0
  private lastLeg = 1
  private ground = 0
  private grove: Grove
  speed = 0
  swing = 0
  constructor(scene: T.Scene, data: StopData, grove: Grove) {
    this.grove = grove
    this.root = data.walker.scene
    this.root.name = 'Traveller'
    this.root.traverse((o) => {
      if (o instanceof T.Bone) this.b[o.name] = o
      if (o instanceof T.Mesh) skin(o, data, /Ivory/.test(o.name))
    })
    if (!this.b.ShinR) throw Error('Missing the walker rig')
    scene.add(this.root)
  }
  reset(w: Walk) {
    this.prevX = w.eye[0]
    this.prevZ = w.eye[2]
    this.heading = w.yaw
    this.moving = undefined
    this.speed = this.vx = this.vz = this.swing = 0
    this.lastLeg = 1
    this.steps = [-1, 1].map((s) => {
      const p = placement(w.eye[0], w.eye[2], w.yaw, s, leadAtRest(s))
      return plant(w, p.x, p.z, w.yaw + s * 0.081)
    })
    this.ground = (this.steps[0].y + this.steps[1].y) * 0.5
  }
  step(w: Walk, dt: number) {
    const [x, , z] = w.eye
    if (Math.hypot(x - this.prevX, z - this.prevZ) > 1.25) return this.reset(w)
    this.vx = damp(this.vx, (x - this.prevX) / dt, 18, dt)
    this.vz = damp(this.vz, (z - this.prevZ) / dt, 18, dt)
    this.speed = Math.hypot(this.vx, this.vz)
    this.prevX = x
    this.prevZ = z
    this.heading += clamp(yawDelta(this.heading, w.yaw), -4.2 * dt, 4.2 * dt)
    const speed = this.speed
    const span = clamp(0.565 - speed * 0.179, 0.194, 0.492)
    const desired = [-1, 1].map((s) => placement(x, z, this.heading, s, leadAtRest(s)))
    if (!this.moving) {
      const need = this.steps.map(
        (p, i) =>
          Math.hypot(p.x - desired[i].x, p.z - desired[i].z) +
          0.128 * Math.abs(yawDelta(p.yaw, this.heading + (i ? 1 : -1) * 0.087)),
      )
      const i = need[1] > need[0] ? 1 : 0
      if (need[i] > 0.028 + 0.121 * clamp(speed, 0.0, 1.15)) {
        const a = desired[i],
          sign = i ? 1 : -1
        const dist = Math.min(span * 0.897, 0.254 / Math.max(0.01, speed))
        const foot = plant(w, a.x + dist * this.vx, a.z + dist * this.vz, this.heading + sign * 0.081)
        this.moving = {
          index: i,
          source: { ...this.steps[i] },
          land: foot,
          age: 0,
          span: speed < 0.1 ? 0.372 : span,
        }
        this.lastLeg = sign
      }
    }
    const swing = this.moving
    if (swing) {
      const { index, source: a, land: b } = swing
      const p = this.steps[index]
      swing.age += dt
      const u = clamp(swing.age / swing.span)
      const v = ease(u),
        arch = Math.sin(Math.PI * u)
      p.x = mix(a.x, b.x, v)
      p.z = mix(a.z, b.z, v)
      p.yaw = a.yaw + yawDelta(a.yaw, b.yaw) * v
      p.lift = arch ** 1.52 * (0.03 + 0.039 * clamp(speed) + Math.abs(a.y - b.y) * 0.31)
      p.y = mix(a.y, b.y, v) + p.lift
      p.tilt = mix(a.tilt, b.tilt, v) - 0.224 * Math.sin(u * 2 * Math.PI) * arch
      p.bank = mix(a.bank, b.bank, v) + this.lastLeg * 0.062 * arch
      p.flex = 0.231 * arch * (1 - v)
      if (u >= 1) this.moving = undefined
    }
    // Catch up softly on sprints and direction reversals.
    for (let i = 0; i < 2; i++) {
      const p = this.steps[i],
        a = desired[i]
      const d = Math.hypot(p.x - a.x, p.z - a.z)
      if (d > 0.379) {
        const f = 1 - 0.379 / d
        p.x += f * (a.x - p.x)
        p.z += f * (a.z - p.z)
      }
    }
    this.ground = damp(
      this.ground,
      (this.steps[0].y + this.steps[1].y - this.steps[0].lift - this.steps[1].lift) * 0.5,
      13,
      dt,
    )
    const forward =
      (this.steps[0].x - this.steps[1].x) * Math.sin(this.heading) -
      (this.steps[0].z - this.steps[1].z) * Math.cos(this.heading)
    this.swing = damp(this.swing, clamp(forward * 2.42, -1, 1), 13, dt)
  }
  draw(w: Walk) {
    const root = this.root,
      b = this.b
    const [x, , z] = w.eye
    if (Math.hypot(x - this.prevX, z - this.prevZ) > 0.8) this.reset(w)
    root.position.set(x, this.ground, z)
    root.rotation.y = -this.heading
    root.visible = w.pitch < -0.306
    const q = yawQ(this.heading).invert()
    const sides = ['L', 'R']
    let waist = 0.883 + 0.004 * Math.cos(w.now * 1.71)
    const anchors = this.steps.map((p, i) => {
      this.grove.uniforms.soles.value[i].set(p.x, p.y, p.z, p.yaw)
      const suffix = sides[i],
        upper = b['Shin' + suffix].position,
        lower = b['Foot' + suffix].position
      const target = vector(p.x - x, p.y - this.ground + 0.074, p.z - z).applyQuaternion(q)
      const r = upper.length() + lower.length() - 0.002
      const hip = vector(i ? 0.102 : -0.102, -0.015, 0.21)
      waist = Math.min(
        waist,
        target.y -
          hip.y +
          Math.sqrt(Math.max(0.1, r * r - (hip.x - target.x) ** 2 - (hip.z - target.z) ** 2)),
      )
      return { p, suffix, upper, lower, hip, target }
    })
    if (!root.visible) return
    b.Waist.position.y = waist
    for (const { p, suffix, upper, lower, hip, target } of anchors) {
      hip.y += waist
      const delta = target.clone().sub(hip)
      const d = Math.min(delta.length(), upper.length() + lower.length() - 0.0001)
      const axis = delta.normalize()
      const pole = vector(suffix === 'L' ? -0.084 : 0.084, 0, -1)
      pole.addScaledVector(axis, -axis.dot(pole)).normalize()
      const dist = (upper.lengthSq() - lower.lengthSq() + d * d) / (2 * d)
      const high = axis
        .clone()
        .multiplyScalar(dist)
        .addScaledVector(pole, Math.sqrt(Math.max(0, upper.lengthSq() - dist * dist)))
      const low = axis.multiplyScalar(d).sub(high)
      const a = between(upper, high),
        c = between(lower, low)
      b['Thigh' + suffix].quaternion.copy(a)
      b['Shin' + suffix].quaternion.copy(a).invert().multiply(c)
      const foot = new T.Quaternion().setFromEuler(new T.Euler(p.tilt, this.heading - p.yaw, p.bank, 'YXZ'))
      b['Foot' + suffix].quaternion.copy(c).invert().multiply(foot)
      b['Toe' + suffix].rotation.x = p.flex
      const hem = b['Hem' + suffix]
      const sway = this.swing * (suffix === 'R' ? 1 : -1)
      hem.position.y = -0.254 + 0.14 * p.lift + 0.015 * Math.max(0, sway) + 0.003 * Math.sin(2.17 * w.now)
      const knee = hip.clone().add(high)
      hem.position.z = -0.007 + Math.min(0.057, (knee.z + 0.035) * 0.223) + 0.005 * Math.sin(2.42 * w.now)
      hem.rotation.z = 0.028 * sway
      hem.rotation.x = -0.045 * sway
    }
  }
}

export type HandPose = { position: T.Vector3; rotation: T.Quaternion; grip: number; relax: number }
export class Hand {
  readonly root = new T.Group()
  private model: T.Object3D
  private bones: Record<string, T.Bone> = {}
  private loose: Record<string, T.Quaternion> = {}
  private closed: Record<string, T.Quaternion> = {}
  readonly vesselBase = vector(0, -20, 0)
  private sign: number
  constructor(scene: T.Scene, data: StopData, sign: number) {
    this.sign = sign
    const h = clone(data.hand.scene)
    this.model = h
    h.traverse((o) => {
      if (o instanceof T.Bone) this.bones[o.name] = o
      if (o instanceof T.Mesh) skin(o, data, false, this.vesselBase)
    })
    const mixer = new T.AnimationMixer(h)
    const action = mixer.clipAction(data.hand.animations[0]).play()
    for (const [at, set] of [
      [9, this.loose],
      [25, this.closed],
    ] as const) {
      mixer.setTime(at / 30)
      for (const [name, bone] of Object.entries(this.bones)) set[name] = bone.quaternion.clone()
    }
    action.stop()
    mixer.uncacheRoot(h)
    h.scale.x = sign
    this.root.name = sign < 0 ? 'Left hand' : 'Right hand'
    this.root.add(h)
    scene.add(this.root)
  }
  draw(pose: HandPose, elbow: T.Vector3) {
    this.root.position.copy(pose.position)
    this.root.quaternion.copy(pose.rotation)
    const { grip, relax } = pose
    for (const [name, b] of Object.entries(this.bones)) {
      b.quaternion.identity().slerp(this.loose[name], relax).slerp(this.closed[name], grip)
    }
    const goal = elbow.clone().sub(pose.position).applyQuaternion(pose.rotation.clone().invert())
    goal.x *= this.sign
    const bend = between(vector(0, -1, 0), goal)
    this.bones.Radius.quaternion.identity().slerp(bend, 0.76)
    this.bones.Sleeve.quaternion.identity().slerp(bend, 0.24)
    // Only the forearm changes length. Fingertips and ring stay registered.
    this.bones.Radius.scale.y = clamp(goal.length() / 0.331, 0.91, 1.87)
    this.model.visible = true
  }
}
