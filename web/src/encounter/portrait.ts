import * as T from 'three'
import type { StopData } from './assets.ts'
import type { Side, Pose } from '../game/track.ts'
import { rng, tau, type Point } from '../game/math.ts'
import { Shop, surface } from './workshop.ts'

// Head-local dimensions are in thousandths of the rest height. The rotated
// bezels follow separate least-squares fits to the two rims in the original mesh.
function goggles(head: T.Bone, height: number, data: StopData) {
  const shop = new Shop()
  const gold = surface(0xffe4ba, 0.28, 0.79, data.brass)
  const glass = surface(0x48536c, 0.141, 0.736)
  glass.envMapIntensity = 1.22
  const axis = new T.Vector3(0, 0, 1),
    u = height * 0.001
  for (const side of [-1, 1]) {
    const left = side === -1
    const eye = new T.Vector3(left ? -24.84 : 22.49, left ? 971.95 : 973.6, left ? 40.84 : 39.69)
    const normal = left ? new T.Vector3(-0.314, 0.776, 0.552) : new T.Vector3(0.294, 0.798, 0.529)
    eye.sub(new T.Vector3(1, 865, -11)).addScaledVector(normal, left ? 2.07 : 1.73)
    shop.frame
      .makeRotationFromQuaternion(new T.Quaternion().setFromUnitVectors(axis, normal.normalize()))
      .setPosition(eye.multiplyScalar(u))
    shop.wheel(gold, [0, 0, 0], 15.88 * u, 1.9 * u)
    shop.wheel(gold, [0, 0, 0.93 * u], 14.1 * u, 0.57 * u)
    shop.bead(glass, [0, 0, -0.09 * u], [14.43 * u, 14.43 * u, 2.76 * u], [0, 0, 0], 32)
    for (let i = 0; i < 16; i++) {
      const t = (tau * i) / 16
      shop.bead(
        gold,
        [16.2 * u * Math.cos(t), 16.2 * u * Math.sin(t), 1.7 * u],
        [0.47 * u, 0.47 * u, 0.51 * u],
        [0, 0, 0],
        6,
      )
    }
  }
  head.add(shop.finish('Two pieces of smoked glass', false))
}

// Loose locks have independent centerlines. Short comb lines over the crown
// are secured at both ends. A free strand drifts more at its tapered tip.
type Lock = { path: Point[]; free?: boolean; count?: number; spread?: number }
const venn: Lock[] = [
  {
    path: [
      [-5, 987, 43],
      [-16, 986, 55],
      [-27, 978, 65],
      [-36, 960, 64],
      [-48, 947, 39],
      [-55, 926, 12],
    ],
  },
  {
    path: [
      [-14, 987, 45],
      [-25, 977, 72],
      [-26, 955, 73],
      [-34, 940, 69],
      [-31, 918, 68],
      [-38, 905, 62],
      [-33, 889, 58],
    ],
    free: true,
    spread: 1.55,
  },
  {
    path: [
      [-21, 970, 63],
      [-35, 955, 71],
      [-46, 938, 48],
      [-39, 914, 31],
      [-40, 896, 35],
      [-36, 872, 32],
      [-42, 854, 25],
    ],
    free: true,
  },
  {
    path: [
      [7, 992, 44],
      [27, 985, 61],
      [36, 971, 65],
      [42, 946, 63],
      [50, 940, 41],
      [54, 913, 12],
    ],
  },
  {
    path: [
      [17, 978, 60],
      [35, 960, 73],
      [38, 936, 63],
      [43, 919, 55],
      [42, 898, 50],
      [48, 882, 41],
    ],
    free: true,
  },
  {
    path: [
      [14, 981, 54],
      [25, 969, 74],
      [29, 951, 72],
      [26, 938, 70],
    ],
    free: true,
    count: 3,
    spread: 1.21,
  },
]
const nella: Lock[] = [
  {
    path: [
      [-17, 969, 45],
      [-29, 953, 55],
      [-40, 935, 46],
      [-39, 914, 41],
      [-43, 891, 37],
      [-42, 872, 30],
      [-46, 858, 26],
    ],
    free: true,
  },
  {
    path: [
      [-28, 959, 39],
      [-38, 949, 46],
      [-48, 938, 35],
      [-47, 922, 33],
      [-48, 899, 33],
      [-58, 880, 23],
      [-49, 851, 22],
      [-56, 832, 16],
    ],
    free: true,
  },
  {
    path: [
      [-4, 972, 42],
      [-10, 951, 57],
      [-8, 930, 61],
      [-12, 912, 58],
    ],
    free: true,
    count: 3,
    spread: 1.23,
  },
  {
    path: [
      [18, 960, 44],
      [25, 944, 58],
      [37, 925, 49],
      [34, 905, 43],
      [42, 883, 32],
      [41, 868, 32],
    ],
    free: true,
  },
  {
    path: [
      [34, 960, 35],
      [44, 935, 47],
      [49, 917, 43],
      [46, 890, 35],
      [54, 872, 21],
      [55, 846, 13],
      [46, 830, 13],
    ],
    free: true,
  },
  {
    path: [
      [-41, 969, 2],
      [-27, 984, 17],
      [-9, 998, 8],
      [25, 993, 3],
      [51, 974, -12],
      [54, 951, -18],
    ],
  },
]

export function hair(head: T.Bone, side: Side, height: number, data: StopData) {
  const isV = side === -1
  if (!isV) goggles(head, height, data)
  const anchor = isV ? new T.Vector3(4, 871, 12) : new T.Vector3(1, 865, -11)
  const random = rng(isV ? 5528 : 3218)
  const locks: Lock[] = isV ? [...venn] : [...nella]
  for (const s of [-1, 1]) {
    const shift = isV ? 0 : -18
    locks.push({
      path: [
        [3 * s, 987, 29 + shift],
        [23 * s, isV ? 991 : 993, 24 + shift],
        [47 * s, 972, 22 + shift],
        [56 * s, 956, 8 + shift],
        [60 * s, 932, -12 + shift],
        [51 * s, 904, -18 + shift],
      ],
      spread: 2.43,
      count: 7,
    })
    locks.push({
      path: isV
        ? [
            [53 * s, 944, 6],
            [59 * s, 922, -11],
            [60 * s, 895, -23],
            [57 * s, 865, -28],
            [68 * s, 840, -27],
            [78 * s, 812, -47],
            [69 * s, 780, -68],
          ]
        : [
            [51 * s, 927, -14],
            [59 * s, 897, -17],
            [53 * s, 882, 2],
            [59 * s, 865, 8],
            [58 * s, 851, 13],
            [51 * s, 829, 11],
          ],
      free: true,
      count: 6,
      spread: 4,
    })
  }
  const positions: number[] = [],
    tangents: number[] = [],
    attrs: number[] = [],
    indices: number[] = []
  for (const { path, free, count = 5, spread = 2.58 } of locks) {
    for (let i = 0; i < count; i++) {
      const phase = random() * tau,
        width = 0.19 + 0.297 * random()
      const curve = new T.CatmullRomCurve3(
        path.map((p, j) => {
          const pt = new T.Vector3(...p).sub(anchor)
          const k = spread * (j === 0 ? 0.09 : 1)
          pt.x += k * (Math.sin(phase + j * 0.84) + random() - 0.5)
          pt.y += k * (Math.cos(phase + j * 0.66) + random() - 0.5)
          pt.z += k * (0.76 * Math.sin(phase + j * 0.71) + 1.39 * random() - 0.38)
          return pt.multiplyScalar(0.001 * height)
        }),
      )
      const n = path.length * 5
      for (let j = 0; j <= n; j++) {
        const t = j / n,
          a = positions.length / 3
        const p = curve.getPoint(t),
          v = curve.getTangent(t)
        const sweep = free ? t * t : 0.19 * Math.sin(t * Math.PI)
        const size = (1 - t * t * t) * 0.001 * height * width
        for (const s of [-1, 1]) {
          positions.push(...p.toArray())
          tangents.push(...v.toArray())
          attrs.push(t, s * size, sweep, phase)
        }
        if (j > 0) indices.push(a - 2, a - 1, a, a, a - 1, a + 1)
      }
    }
  }
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.Float32BufferAttribute(positions, 3))
  g.setAttribute('strand', new T.Float32BufferAttribute(tangents, 3))
  g.setAttribute('arc', new T.Float32BufferAttribute(attrs, 4))
  g.setIndex(indices)
  const u = { bufferHeight: { value: 1 }, time: { value: 0 }, swing: { value: 0 }, impact: { value: 0 } }
  const m = new T.ShaderMaterial({
    uniforms: u,
    side: T.DoubleSide,
    transparent: true,
    depthWrite: false,
    forceSinglePass: true,
    vertexShader: `
    uniform float time,swing,impact,bufferHeight;
    attribute vec3 strand;
    attribute vec4 arc;
    varying float glow,edge,radius;
    void main(){
       vec3 p=position;
       float w=time*1.53-3.17*arc.x+.263*arc.w;
       p.x+=arc.z*(.005*sin(w)+swing*.012);
       p.y+=arc.z*(impact*.003+.0018*cos(w));
       p.z+=arc.z*(.0047*cos(w)-.005*impact);
       vec4 pos=modelViewMatrix*vec4(p,1.);
       vec3 t=normalize(mat3(modelViewMatrix)*strand);
       vec3 bitangent=cross(t,normalize(-pos.xyz));
       // Integrate a subpixel lock over a one-pixel footprint. Broadening
       // just the raster footprint avoids a dotted outline on moving heads.
       float px=max(.000001,-2.*pos.z/(projectionMatrix[1][1]*bufferHeight));
       radius=abs(arc.y)/px;
       edge=sign(arc.y)*(radius+.59);
       pos.xyz+=px*edge*bitangent/max(.04,length(bitangent));
       vec3 halfVector=normalize(vec3(-.27,.84,.51)-normalize(pos.xyz));
       float h=dot(halfVector,t)+.096*sin(arc.w);
       glow=exp(-9.*h*h)*(.66+.34*cos(arc.w+4.*arc.x));
       gl_Position=projectionMatrix*pos;
    }`,
    fragmentShader: `
    varying float glow,edge,radius;
    void main(){
       float coverage=min(1.,min(2.*radius,radius+.55-abs(edge)));
       if(coverage<.058)discard;
       gl_FragColor=vec4(vec3(.047,.029,.043)+glow*vec3(.371,.195,.237),coverage*.973);
    }`,
  })
  const mesh = new T.Mesh(g, m)
  mesh.name = 'Loose strands'
  mesh.onBeforeRender = (renderer) => {
    u.bufferHeight.value = renderer.getRenderTarget()?.height ?? renderer.domElement.height
  }
  head.add(mesh)
  return (now: number, p: Pose) => {
    u.time.value = now
    u.swing.value = p.swing
    u.impact.value = p.heelBeat
  }
}
