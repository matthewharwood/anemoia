import * as T from 'three'
import type { StopData } from './assets.ts'
import { Shop, surface } from './workshop.ts'
import { teaService } from './tea.ts'
import { profile } from './shell.ts'
import { doorway, treadHeight } from '../game/site.ts'
import { mix, rng, smooth, tau, type Point } from '../game/math.ts'

const { thresholdZ, centerY, radius, landingY, tread, steps } = doorway
const start = Math.acos(0.905 / radius)
const angle = (u: number) => -start + u * (Math.PI + start * 2)
const path = (n: number, f: (t: number) => Point): Point[] =>
  Array.from({ length: n + 1 }, (_, i) => f(i / n))
function barrel(
  surfaceZ: (x: number, y: number) => number,
  shop: Shop,
  nacre: T.Material,
  brass: T.Material,
  oak: T.Material,
) {
  // Unroll cross sections of the real shell surface into a flared nacre lip.
  const ring = (u: number, r: number, z: number): Point => {
    const a = angle(u)
    return [Math.cos(a) * r, centerY + Math.sin(a) * r, z]
  }
  const edge = (u: number) => {
    const [x, y] = ring(u, radius, 0)
    return surfaceZ(x, y)
  }
  const sample = path(128, (u) => ring(u, radius, edge(u)))
  const rim = (u: number) => sample[Math.round(u * 128)][2]
  const strip = (
    mat: T.Material,
    a: number,
    b: number,
    depthA: number | ((x: number) => number),
    depthB: number | ((x: number) => number),
    t: number,
  ) => {
    const pos = [],
      uv = [],
      idx = []
    for (let i = 0; i <= 128; i++) {
      const u = i / 128
      pos.push(
        ...ring(u, a, typeof depthA === 'number' ? depthA : depthA(u)),
        ...ring(u, b, typeof depthB === 'number' ? depthB : depthB(u)),
      )
      uv.push(0, t * u, 1, t * u)
      const k = i * 2
      if (i < 128) idx.push(k, k + 1, k + 2, k + 2, k + 1, k + 3)
    }
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.Float32BufferAttribute(pos, 3))
    g.setAttribute('uv', new T.Float32BufferAttribute(uv, 2))
    g.setIndex(idx)
    g.computeVertexNormals()
    shop.add(g, mat)
  }
  strip(
    nacre,
    1.52,
    1.37,
    (u) => rim(u) - 0.07,
    (u) => rim(u) + 0.025,
    2,
  )
  strip(nacre, 1.37, 1.314, (u) => rim(u) + 0.025, 1.785, 2)
  strip(oak, 1.314, 1.314, 1.785, -0.86, 5)
  for (const [r, depth, size, mat] of [
    [1.475, 0.003, 0.065, nacre],
    [1.424, 0.031, 0.012, brass],
    [1.381, 0.039, 0.023, nacre],
    [1.322, 0, 0.025, brass],
  ] as const) {
    shop.curve(
      mat,
      path(128, (u) => ring(u, r, rim(u) + depth)),
      size,
      144,
      10,
    )
  }
  for (const z of [-0.76, 0.04, 0.84, 1.72]) {
    shop.curve(
      oak,
      path(64, (u) => ring(u, 1.304, z)),
      0.049,
      80,
    )
    shop.curve(
      brass,
      path(64, (u) => ring(u, 1.255, z)),
      0.009,
      80,
      6,
    )
  }
  for (let i = 1; i < 23; i++) {
    const u = i / 23
    shop.rod(oak, ring(u, 1.311, -0.84), ring(u, 1.311, 1.78), 0.012, 0.012, 6)
  }
  for (const s of [-1, 1]) {
    shop.curve(
      nacre,
      [
        [s * 0.906, 0.12, 2.76],
        [s * 0.906, 0.434, 2.16],
        [s * 0.906, 0.699, s < 0 ? rim(1) : rim(0)],
      ],
      0.043,
      30,
    )
  }
}

function furnishings(d: StopData) {
  const c = new Shop(),
    tongue = new Shop(),
    rnd = rng(7721)
  const oak = surface(0xf4d0bd, 0.56, 0, d.oak),
    dark = surface(0x874f46, 0.45, 0, d.oak)
  const gold = surface(0xffe5c0, 0.29, 0.71, d.brass),
    pearl = surface(0xe5b7a5, 0.39, 0.094)
  const plum = surface(0xffebe3, 0.83, 0, d.velvet),
    linen = surface(0xfff2eb, 0.85, 0, d.linen)
  const honey = surface(0xc98858, 0.73),
    sage = surface(0x404833, 0.6)
  const windowMat = new T.MeshBasicMaterial({
    map: d.linen,
    color: new T.Color(3.02, 1.91, 1.435),
    side: T.DoubleSide,
  })
  const lightMat = new T.MeshBasicMaterial({ color: new T.Color(7, 3.08, 0.85), side: T.DoubleSide })
  const contour = profile(d.snail.mesh.geometry)
  const rim = new Shop()
  barrel(contour, rim, pearl, gold, oak)
  const top = rim.finish('Growth rings')
  // Panel the back of the sleeping car. The lace is backlit beneath a round arch.
  c.rod(dark, [0, centerY, -0.925], [0, centerY, -0.82], 1.345, 1.345, 64)
  c.wheel(gold, [0, centerY, -0.793], 1.183, 0.017)
  c.wheel(oak, [0, centerY, -0.796], 1.261, 0.053)
  for (let i = -8; i <= 8; i++) {
    const x = i * 0.138,
      h = 2 * Math.sqrt(1.186 ** 2 - (Math.abs(x) + 0.068) ** 2)
    c.box(oak, [0.132, h, 0.033], [x, centerY, -0.79], 0.009)
  }
  for (let i = 0; i < 18; i++) {
    const x = (i - 8.5) * 0.043
    c.box(windowMat, [0.055, 1.122, 0.037], [x, 1.975, -0.731 - 0.023 * Math.sin(i * 2.2)], 0.016, [
      0,
      0.45 * Math.sin(i),
      0,
    ])
  }
  for (const s of [-1, 1]) {
    c.box(dark, [0.082, 1.29, 0.084], [s * 0.425, 1.992, -0.696], 0.019)
    c.box(plum, [0.21, 1.238, 0.18], [s * 0.51, 1.96, -0.636], 0.09, [0, 0, -0.041 * s])
    c.box(gold, [0.225, 0.045, 0.189], [s * 0.51, 1.95, -0.631], 0.014)
    c.box(oak, [1.026, 0.091, 0.126], [0, 1.979 + s * 0.6, -0.678], 0.015)
  }
  // Staggered oak flooring and brass threshold.
  for (let i = 0; i < 18; i++) {
    const z = -0.86 + (i + 0.5) * 0.186
    const w = z > 1.4 ? 1.878 : 2.406
    const boards = z > 1.28 ? tongue : c
    boards.box(i % 3 ? dark : oak, [w, 0.097, 0.185], [0, landingY - 0.05, z], 0.008)
  }
  // Close the plinth and both kickboards, including oblique views under
  // the seats. Do not let the forest show through the foot of the shell.
  tongue.box(dark, [1.828, 0.645, 2.15], [0, 0.306, 1.416], 0.018)
  tongue.box(oak, [1.83, 0.165, 0.105], [0, landingY - 0.083, thresholdZ - 0.05], 0.009)
  c.box(dark, [1.95, 0.556, 1.35], [0, 0.344, -0.252], 0.021)
  c.box(dark, [1.918, 0.385, 0.085], [0, 0.786, -0.775], 0.012)
  for (const side of [-1, 1]) {
    c.box(oak, [0.139, 0.338, 2.004], [side * 0.941, 0.729, 0.158], 0.015)
    c.box(dark, [0.206, 0.33, 1.997], [side * 0.952, 0.782, 0.144], 0.012)
    c.box(dark, [0.224, 0.262, 0.233], [side * 0.85, 0.742, -0.772], 0.024)
    c.box(gold, [0.03, 0.012, 1.968], [side * 0.866, 0.947, 0.175], 0.004)
    tongue.box(dark, [0.165, 0.258, 1.152], [side * 0.936, 0.742, 1.724], 0.012)
    tongue.box(oak, [0.103, 0.158, 0.532], [side * 0.939, 0.685, 2.204], 0.014)
    tongue.box(gold, [0.016, 0.012, 1.018], [side * 0.865, 0.869, 1.655], 0.004)
    tongue.curve(
      gold,
      [
        [side * 0.865, 0.869, 2.16],
        [side * 0.865, 0.849, 2.244],
        [side * 0.883, 0.722, 2.43],
      ],
      0.008,
      16,
      6,
    )
  }
  tongue.box(gold, [1.845, 0.019, 0.061], [0, landingY, thresholdZ - 0.04], 0.005)
  tongue.box(plum, [1.08, 0.009, 2.21], [0, landingY + 0.005, 0.95], 0.004)
  for (const s of [-1, 1]) tongue.box(honey, [0.019, 0.012, 2.09], [s * 0.503, landingY + 0.006, 0.95])
  // Facing seats, complete turned-stile backs and soft needlepoint.
  for (const side of [-1, 1]) {
    c.place([side * 0.797, landingY, 0.948], [0, -side * 1.27, 0])
    for (const x of [-0.216, 0.216])
      for (const z of [-0.194, 0.194]) {
        c.lathe(
          dark,
          [x, 0, z],
          [
            [0.029, 0],
            [0.033, 0.039],
            [0.025, 0.066],
            [0.016, 0.19],
            [0.038, 0.282],
            [0.021, 0.31],
            [0.036, 0.32],
            [0.035, 0.379],
          ],
          12,
        )
        c.rod(gold, [x, 0.021, z], [x, 0.043, z], 0.033, 0.033)
      }
    c.box(dark, [0.575, 0.08, 0.5], [0, 0.336, 0], 0.029)
    c.box(honey, [0.561, 0.079, 0.489], [0, 0.401, 0.024], 0.037)
    c.box(plum, [0.572, 0.087, 0.506], [0, 0.426, 0.028], 0.039)
    for (const x of [-0.133, 0.133])
      for (const z of [-0.053, 0.117]) {
        c.bead(gold, [x, 0.468, z], [0.009, 0.004, 0.009])
      }
    c.curve(
      honey,
      [
        [-0.275, 0.428, 0.249],
        [-0.239, 0.428, 0.277],
        [0, 0.428, 0.281],
        [0.24, 0.428, 0.278],
        [0.274, 0.428, 0.249],
      ],
      0.0029,
      32,
      6,
    )
    c.box(oak, [0.572, 0.63, 0.108], [0, 0.687, -0.247], 0.051, [-0.156, 0, 0])
    c.box(plum, [0.51, 0.456, 0.125], [0, 0.727, -0.187], 0.055, [-0.175, 0, 0])
    for (let i = -1; i <= 1; i++)
      for (let j = 0; j < 2; j++)
        c.bead(gold, [i * 0.142, 0.64 + j * 0.158, -0.111 - j * 0.023], [0.011, 0.011, 0.006])
    for (const s of [-1, 1]) {
      c.rod(dark, [s * 0.237, 0.35, -0.167], [s * 0.237, 1.012, -0.296], 0.027, 0.035)
      c.bead(gold, [s * 0.237, 1.027, -0.302], [0.035, 0.047, 0.035])
    }
    c.curve(
      oak,
      [
        [-0.261, 0.996, -0.293],
        [0, 1.064, -0.316],
        [0.261, 0.996, -0.293],
      ],
      0.038,
    )
    c.curve(
      gold,
      [
        [-0.26, 0.421, 0.271],
        [0, 0.418, 0.279],
        [0.26, 0.421, 0.271],
      ],
      0.006,
    )
  }
  // Two cups with the tea still in them.
  c.place([0, landingY, -0.264])
  c.lathe(
    dark,
    [0, 0, 0],
    [
      [0.24, 0],
      [0.26, 0.03],
      [0.145, 0.07],
      [0.061, 0.135],
      [0.049, 0.4],
      [0.093, 0.455],
      [0.061, 0.578],
      [0.31, 0.693],
      [0.445, 0.7],
      [0.452, 0.747],
      [0, 0.75],
    ],
  )
  c.lathe(
    linen,
    [0, 0, 0],
    [
      [0.466, 0.494],
      [0.458, 0.686],
      [0.455, 0.739],
      [0.44, 0.762],
      [0, 0.762],
    ],
    44,
  )
  c.wheel(gold, [0, 0.503, 0], 0.467, 0.004, [Math.PI / 2, 0, 0])
  for (let j = 0; j < 48; j++) {
    const a = (tau * j) / 48
    c.bead(
      linen,
      [Math.cos(a) * 0.463, 0.493, Math.sin(a) * 0.463],
      [0.034, 0.028, 0.01],
      [0, Math.PI * 0.5 - a, 0],
      8,
    )
  }
  const infusion = teaService(c, landingY, pearl, gold, honey, sage)
  // Opal glass pendant, scalloped bezel, brass wires, incandescent centre.
  c.place([0, 2.666, 0.68])
  c.rod(dark, [0, 0.22, 0], [0, 0.516, 0], 0.015)
  c.lathe(
    gold,
    [0, 0, 0],
    [
      [0.03, 0.133],
      [0.06, 0.168],
      [0.052, 0.213],
      [0.02, 0.23],
      [0.023, 0.254],
      [0, 0.255],
    ],
  )
  c.lathe(
    lightMat,
    [0, 0, 0],
    [
      [0.022, 0.193],
      [0.114, 0.166],
      [0.17, 0.123],
      [0.222, 0.046],
      [0.231, -0.017],
      [0.108, -0.01],
      [0, -0.027],
    ],
    48,
  )
  c.wheel(gold, [0, -0.017, 0], 0.232, 0.008, [Math.PI / 2, 0, 0])
  for (let i = 0; i < 14; i++) {
    const a = (i * tau) / 14
    c.curve(
      gold,
      path(6, (u) => [
        Math.sin(a) * 0.235 * Math.sin(1.59 * u),
        0.199 * Math.cos(u * 1.621) - 0.004,
        Math.cos(a) * 0.235 * Math.sin(1.59 * u),
      ]),
      0.006,
      10,
      5,
    )
    c.bead(pearl, [Math.sin(a) * 0.23, -0.049, Math.cos(a) * 0.23], [0.011, 0.031, 0.011], [0, a, 0], 8)
  }
  c.bead(lightMat, [0, -0.028, 0], [0.074, 0.081, 0.076])
  // Pages and spines on the narrow side shelf, and a clock without numbers.
  c.place([1.083, landingY, 0.027], [0, -Math.PI * 0.5, 0])
  for (let j = 0; j <= 2; j++) {
    const y = 0.515 + j * 0.36
    c.box(dark, [0.816, 0.039, 0.248], [0, y, 0], 0.012)
    c.rod(gold, [-0.39, y, 0.126], [0.39, y, 0.126], 0.005)
    if (j < 2)
      for (let i = 0; i < 9; i++) {
        const h = 0.184 + 0.109 * rnd(),
          x = (i - 4) * 0.075
        c.box([oak, plum, sage, dark][i % 4], [0.069, h, 0.163], [x, y + 0.02 + h / 2, 0.014], 0.008)
        c.box(linen, [0.054, h - 0.017, 0.151], [x, y + 0.024 + h / 2, 0.003], 0.002)
        c.box(gold, [0.058, 0.005, 0.006], [x, y + 0.001 + h, 0.096])
        if (i % 2 === 0) c.bead(gold, [x, y + 0.103, 0.098], [0.009, 0.014, 0.002])
        c.box(gold, [0.064, 0.009, 0.005], [x, y + 0.054, 0.096])
      }
  }
  c.place([-1.142, centerY, 0.19], [0, Math.PI / 2, 0])
  c.rod(dark, [0, 0, -0.1], [0, 0, 0.076], 0.245, 0.244, 40)
  c.rod(linen, [0, 0, 0.075], [0, 0, 0.079], 0.219, 0.218, 40)
  c.wheel(gold, [0, 0, 0.079], 0.228, 0.019)
  for (let j = 0; j < 12; j++)
    c.box(
      dark,
      [0.011, 0.028, 0.014],
      [Math.sin((tau * j) / 12) * 0.19, Math.cos((tau * j) / 12) * 0.19, 0.086],
      0,
      [0, 0, (-j * tau) / 12],
    )
  c.rod(dark, [0, 0, 0.098], [0.094, 0.057, 0.098], 0.01, 0.006)
  c.rod(dark, [0, 0, 0.099], [-0.156, 0.029, 0.099], 0.009, 0.004)
  c.bead(gold, [0, 0, 0.099], [0.019, 0.019, 0.011])
  const carriage = c.finish('The empty chairs')
  // The two still-warm cups disagree about which way time is going.
  // The hand and the right cup run backwards.
  const pointer = new Shop()
  const ruby = surface(0xb72733, 0.38, 0.15)
  pointer.rod(ruby, [0, -0.051, 0], [0, 0.188, 0], 0.0046, 0.0018)
  pointer.wheel(ruby, [0, -0.053, 0], 0.013, 0.0025)
  pointer.bead(gold, [0, 0, 0.003], [0.01, 0.01, 0.005])
  const hand = pointer.finish('Borrowed second', false)
  const dial = new T.Group()
  dial.position.set(-1.03, centerY, 0.19)
  dial.rotation.y = Math.PI / 2
  dial.add(hand)
  carriage.add(dial)
  const stairs = []
  for (let j = 0; j < steps; j++) {
    const t = new Shop()
    const w = 1.823 + j * 0.049
    t.box(
      dark,
      [w, (steps - j) * treadHeight + 0.05, tread + 0.011],
      [0, (-(steps - j) * treadHeight) / 2 - 0.025, tread / 2],
      0.013,
    )
    t.box(oak, [w + 0.035, 0.063, tread + 0.058], [0, -0.0315, tread / 2], 0.015)
    t.box(gold, [w + 0.028, 0.011, 0.012], [0, -0.026, tread + 0.03], 0.005)
    for (const s of [-1, 1]) {
      t.box(gold, [0.023, 0.004, tread + 0.014], [s * (w / 2 - 0.085), 0.002, tread / 2])
      t.bead(gold, [s * (w / 2 - 0.084), -0.113, tread + 0.011], [0.015, 0.015, 0.01])
    }
    const obj = t.finish('Tread ' + (j + 1))
    obj.position.set(0, (steps - j) * treadHeight, thresholdZ + j * tread)
    stairs.push(obj)
  }
  return { top, carriage, hand, stairs, infusion, sill: tongue.finish('Extending threshold') }
}
// A handful of depth-tested wisps confined to two volumes above the tea.
// Point size scales with projection, so they fall away from the clearing.
function tea() {
  const geometry = new T.BufferGeometry()
  const seeds = [],
    rnd = rng(315)
  for (const s of [-1, 1]) for (let i = 0; i < 84; i++) seeds.push(s, i / 84, rnd())
  geometry.setAttribute('position', new T.Float32BufferAttribute(seeds, 3))
  const m = new T.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    blending: T.AdditiveBlending,
    uniforms: { now: { value: 0 }, height: { value: 720 } },
    vertexShader: `
     varying float opacity;
     uniform float now,height;
     void main(){
       float s=position.x;
       float clock=-s*now*.294;
       float t=fract(position.y+clock),seed=position.z-.5;
       float theta=t*12.42-clock*7.+seed;
       vec3 p=vec3(.261*s,1.494,-.137);
       p+=vec3(.008*seed+.013*sin(theta)+.027*t*cos(theta*.391),
         t*(.173+.047*seed),.02*seed+.014*cos(theta));
       vec4 eye=modelViewMatrix*vec4(p,1.);
       gl_Position=projectionMatrix*eye;
       gl_PointSize=clamp(height*projectionMatrix[1][1]*(.011+t*.024)/max(.1,-eye.z),1.,86.);
       opacity=.016*smoothstep(.0,.097,t)*pow(1.-t,1.42)*(1.-smoothstep(2.,4.,-eye.z));
     }`,
    fragmentShader: `
     varying float opacity;
     void main(){
        vec2 q=gl_PointCoord*2.-1.;
        float a=1.-smoothstep(.01,1.,dot(q,q));
        gl_FragColor=vec4(1.75,1.15,1.,opacity*a*a);
     }`,
  })
  const object = new T.Points(geometry, m)
  object.frustumCulled = false
  object.renderOrder = 6
  return object
}

// Passenger and cabin geometry share the lamp shadow layer. The hull
// is outside that light, but it still casts a full exterior sun shadow.
export const lampLayer = 1
export class Cabin {
  readonly group = new T.Group()
  private readonly lamp = new T.PointLight(0xffb680, 1.68, 3.24, 1.85)
  private readonly pendant = new T.SpotLight(0xffc896, 9.31, 4.96, 1.352, 0.455, 1.76)
  private lastShadow = -1
  private readonly trim
  private readonly stairs
  private readonly frame = new T.Matrix4()
  private readonly steam = tea()
  private readonly infusion
  private readonly hand
  private readonly sill
  constructor(d: StopData) {
    const { top, carriage, hand, stairs, infusion, sill } = furnishings(d)
    this.infusion = infusion
    this.hand = hand
    this.sill = sill
    this.trim = top
    this.stairs = stairs
    this.lamp.position.set(0, 2.461, 0.68)
    const head = this.pendant
    head.position.set(0, 2.524, 0.682)
    head.target.position.set(0, 0.655, 0.922)
    head.castShadow = true
    head.shadow.camera.layers.set(lampLayer)
    head.shadow.mapSize.set(1024, 1024)
    head.shadow.camera.near = 0.055
    head.shadow.bias = -0.00052
    head.shadow.normalBias = 0.0045
    head.shadow.radius = 2.48
    head.shadow.autoUpdate = false
    this.group.name = 'The Last Stop · carriage'
    this.group.add(top, carriage, sill, this.steam, ...stairs)
    // The wood lies under a closed vault. Exterior fill reaches it through
    // the aperture. Keep the soft pendant and reflected warmth inside.
    const lights = T.ShaderChunk.lights_fragment_begin.replace(
      'getDirectionalLightInfo( directionalLight, directLight );',
      'getDirectionalLightInfo( directionalLight, directLight ); directLight.color*=mix(.12,.76,daylight);',
    )
    const finishes = new Set<T.MeshStandardMaterial>()
    this.group.traverse((obj) => {
      if (obj instanceof T.Mesh && obj.material instanceof T.MeshStandardMaterial) {
        obj.layers.enable(lampLayer)
        finishes.add(obj.material)
      }
    })
    // The steps share their wood and metal with the cabin. Evaluate
    // local lighting after the individual stair and sill transforms.

    for (const m of finishes) {
      m.onBeforeCompile = (shader) => {
        shader.uniforms.carriageFrame = { value: this.frame }
        shader.vertexShader =
          'uniform mat4 carriageFrame; varying highp vec3 carPos;\n' +
          shader.vertexShader.replace(
            '#include <begin_vertex>',
            `
           #include <begin_vertex>
           carPos=(carriageFrame*modelMatrix*vec4(position,1.)).xyz;
        `,
          )
        shader.fragmentShader =
          'varying highp vec3 carPos;\n' +
          shader.fragmentShader
            .replace(
              '#include <lights_fragment_begin>',
              `
           float daylight=smoothstep(.76,2.53,carPos.z);
           ${lights}
        `,
            )
            .replace(
              '#include <opaque_fragment>',
              `
           float trim=1.-.28*exp(-abs(carPos.y-.653)*12.);
           float window=exp(-2.65*dot(carPos-vec3(0.,1.79,-.7),carPos-vec3(0.,1.79,-.7)));
           vec3 indirect=(reflectedLight.indirectDiffuse+reflectedLight.indirectSpecular);
           outgoingLight-=indirect*(1.-daylight)*.59;
           outgoingLight=max(outgoingLight,vec3(.003))*trim;
           outgoingLight+=diffuseColor.rgb*(vec3(.068,.023,.01)+window*vec3(.924,.483,.183));
           outgoingLight+=daylight*diffuseColor.rgb*vec3(.134,.106,.19);
           #include <opaque_fragment>
        `,
            )
      }
      m.customProgramCacheKey = () => 'Vault'
    }
  }
  mount(parent: T.Group) {
    parent.add(this.group, this.lamp, this.pendant, this.pendant.target)
    parent.updateWorldMatrix(true, false)
    this.frame.copy(parent.matrixWorld).invert()
  }
  update(t: number, now: number, height: number) {
    this.infusion.uniforms.seconds.value = now
    this.hand.rotation.z = (tau * (Math.floor(now) + smooth(0.0, 0.139, now % 1))) / 60
    this.steam.material.uniforms.now.value = now
    this.steam.material.uniforms.height.value = height
    this.group.visible = t > 0.33
    const flame = smooth(0.2, 0.934, t) * (1 + 0.014 * Math.sin(now * 2.8) + 0.006 * Math.sin(now * 4.1))
    this.lamp.intensity = flame * 1.48
    this.pendant.intensity = flame * 11.31
    // Update the pool of light until both passengers have stepped clear.
    if (t < 0.33) this.lastShadow = -1
    else if ((this.lastShadow < 7.47 || t < this.lastShadow) && Math.abs(t - this.lastShadow) > 1 / 65) {
      this.pendant.shadow.needsUpdate = true
      this.lastShadow = t
    }
    // Grow the flared rim from within the cut. The motion at the horizon is tiny.
    const appear = smooth(1.6, 2.22, t)
    this.trim.visible = appear > 0
    this.trim.position.z = mix(-0.32, 0, appear)
    // Until the lower whorl retracts the sill is stowed behind the living foot.
    this.sill.position.z = mix(-1.075, 0, smooth(1.665, 2.214, t))
    this.stairs.forEach((s, i) => {
      const f = smooth(1.575 + 0.085 * i, 2.145 + 0.12 * i, t)
      s.visible = f > 0.001
      s.scale.z = Math.max(0.001, f)
      s.scale.x = 0.96 + 0.04 * f
      s.position.z = thresholdZ + (i * tread + 1.018) * f - 1.018
    })
  }
}
