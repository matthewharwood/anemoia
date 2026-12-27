import * as T from 'three'
import { rng, tau, type Point } from '../game/math.ts'
import { Shop, surface } from './workshop.ts'

// A falling drop for one guest, the same capillary wave running inward for
// the other. Both see the pendant overhead split into twelve panes of light.
function infusion() {
  return new T.ShaderMaterial({
    side: T.DoubleSide,
    uniforms: { seconds: { value: 0 } },
    vertexShader: `
       varying vec3 q,viewRay;
       void main(){
          q=position;
          vec3 p=(modelViewMatrix*vec4(q,1.)).xyz;
          viewRay=normalize(p)*mat3(modelViewMatrix);
          gl_Position=projectionMatrix*vec4(p,1.);
       }`,
    fragmentShader: `
       varying vec3 q,viewRay;
       uniform float seconds;
       void main(){
          float s=sign(q.x);
          vec2 p=(q.xz-vec2(.261*s,-.137))/.052;
          float r=length(p),angle=atan(p.y,p.x);
          float t=fract(seconds*.294+.42)*1.8;
          float wave=(s>0.?1.-r:r)-t+.18;
          float h=exp(-17.*wave*wave);
          float slope=.078*h*cos(wave*42.)+.009*sin(12.*r+seconds);
          vec3 n=normalize(vec3(p.x*slope,1.,p.y*slope));
          vec3 re=reflect(normalize(viewRay),n);
          vec3 light=normalize(vec3(-q.x,1.142,.68-q.z));
          float d=length(re-light);
          float bulb=(1.-smoothstep(.1,.18,d))*(.82+.18*sin(12.*atan(re.x-light.x,re.z-light.z)));
          float rim=smoothstep(.85,.98,r);
          vec3 amber=mix(vec3(.089,.02,.01),vec3(.293,.092,.01),.48+.35*sin(p.y*3.+.38));
          vec3 sheen=.55+.45*cos(vec3(0.,2.08,4.16)+s*angle+11.*r);
          vec3 tea=amber+.115*sheen*(.33+.67*h)*(.5+.5*sin(wave*42.));
          tea+=vec3(.55,.26,.082)*(rim*(.5+.45*sin(angle*3.1))+.32*h*cos(wave*42.));
          tea+=vec3(1.66,.97,.47)*bulb;
          gl_FragColor=vec4(max(vec3(.012,.004,.001),tea),1.);
       }`,
  })
}

// Translucent edges, a folded midrib and some curl at the ends. Tiny mesh
// petals still have real silhouettes from the sides and from above.
function floret(length: number, width: number, curl: number, leaf = false) {
  const g = new T.PlaneGeometry(1, 1, 5, 6),
    a = g.attributes.position
  for (let i = 0; i < a.count; i++) {
    const u = a.getX(i) * 2,
      t = a.getY(i) + 0.5
    const profile = (leaf ? 0.029 : 0.118) + Math.sin(Math.PI * Math.pow(t, leaf ? 1 : 1.38)) ** 0.72
    const x = u * width * profile
    const y =
      curl * (leaf ? Math.sin(t * 3.1) : t * (1.53 - 0.53 * t)) +
      width * (0.32 * u * u * profile + 0.075 * Math.cos(7 * u) * t * t)
    a.setXYZ(i, x, y, t * length)
  }
  g.computeVertexNormals()
  return g
}

export function teaService(
  shop: Shop,
  base: number,
  pearl: T.Material,
  gold: T.Material,
  honey: T.Material,
  sage: T.Material,
) {
  const tea = infusion()
  const glaze = surface(0x36443d, 0.36, 0.085)
  for (const s of [-1, 1]) {
    shop.place([s * 0.261, base + 0.764, -0.137], [0, -s * 0.47, 0])
    shop.lathe(
      pearl,
      [0, 0, 0],
      [
        [0, 0],
        [0.048, 0],
        [0.105, 0.017],
        [0.091, 0.019],
        [0, 0.009],
      ],
      48,
    )
    shop.lathe(
      pearl,
      [0, 0.012, 0],
      [
        [0.031, 0],
        [0.039, 0.01],
        [0.054, 0.057],
        [0.058, 0.081],
        [0.053, 0.083],
        [0.05, 0.049],
        [0.032, 0.012],
        [0, 0.007],
      ],
      48,
    )
    const flat: Point = [Math.PI / 2, 0, 0]
    shop.wheel(gold, [0, 0.093, 0], 0.057, 0.0018, flat)
    shop.wheel(glaze, [0, 0.084, 0], 0.0566, 0.0016, flat)
    shop.wheel(gold, [0, 0.027, 0], 0.041, 0.001, flat)
    shop.wheel(gold, [0, 0.018, 0], 0.094, 0.0013, flat)
    shop.wheel(glaze, [0, 0.017, 0], 0.087, 0.0011, flat)
    shop.wheel(gold, [0, 0.017, 0], 0.083, 0.0007, flat)
    shop.curve(
      pearl,
      [
        [0.055 * s, 0.078, 0],
        [0.079 * s, 0.086, 0],
        [0.087 * s, 0.071, 0],
        [0.073 * s, 0.048, 0],
        [0.046 * s, 0.035, 0],
      ],
      0.005,
      24,
    )
    shop.bead(gold, [0.073 * s, 0.085, 0], [0.009, 0.006, 0.004])
    // A small spoon tucked into each saucer.
    shop.rod(gold, [-0.06 * s, 0.019, 0.042], [-0.072 * s, 0.025, -0.055], 0.002, 0.003)
    shop.bead(gold, [-0.072 * s, 0.025, -0.055], [0.004, 0.0028, 0.013])
    shop.bead(gold, [-0.059 * s, 0.019, 0.051], [0.011, 0.0026, 0.016])
    shop.lathe(
      tea,
      [0, 0.075, 0],
      [
        [0, 0],
        [0.049, 0],
        [0.052, 0.0015],
      ],
      52,
    )
  }
  shop.place([0, base + 0.757, -0.242])
  shop.lathe(
    gold,
    [0, 0, 0],
    [
      [0.071, 0],
      [0.083, 0.043],
      [0.086, 0.098],
      [0.044, 0.146],
      [0.032, 0.2],
      [0.049, 0.211],
      [0.033, 0.215],
    ],
    40,
  )
  for (const [r, y] of [
    [0.08, 0.026],
    [0.048, 0.143],
    [0.035, 0.183],
  ])
    shop.wheel(glaze, [0, y, 0], r, 0.002, [Math.PI / 2, 0, 0])
  const blush = surface(0xf89a98, 0.57),
    red = surface(0xa53044, 0.55),
    ivory = surface(0xffe7c2, 0.67)
  const random = rng(77)
  for (let i = 0; i < 9; i++) {
    const a = i * 2.4,
      f = i / 9
    const y = 0.433 - 0.12 * f + 0.068 * random(),
      x = 0.142 * f * Math.cos(a),
      z = 0.144 * f * Math.sin(a)
    shop.curve(
      sage,
      [
        [0, 0.148, 0],
        [0.009 * x, 0.209, 0],
        [x * 0.51, y * 0.84, z * 0.57],
        [x, y, z],
      ],
      0.0023,
      9,
      5,
    )
    shop.add(floret(0.085, 0.017, 0.014, true), sage, [x * 0.32, 0.238, z * 0.32], [-0.69, 1.65 - a, 0.27])
    shop.add(
      floret(0.068, 0.014, 0.012, true),
      sage,
      [x * 0.54, y * 0.84, z * 0.57],
      [-0.29, 2.71 - a, -0.38],
    )
    shop.bead(sage, [x, y - 0.004, z], [0.011, 0.017, 0.011], [0, 0, 0], 8)
    for (let j = 0; j < 12; j++) {
      const outer = j < 7
      const az = a + (j * tau) / (outer ? 7 : 5)
      const scale = 1 - 0.21 * f
      const fold = (outer ? 0.012 : 0.024) + 0.006 * random()
      const petal = floret((outer ? 0.042 : 0.027) * scale, outer ? 0.018 : 0.014, fold)
      const mat = i % 4 === 0 ? ivory : outer ? blush : red
      const tilt = 0.58 + 0.14 * Math.sin(a)
      petal
        .rotateY(az)
        .rotateX(tilt)
        .rotateZ(0.28 * Math.cos(a))
      shop.add(petal, mat, [x, y, z])
    }
    for (let j = 0; j < 8; j++) {
      const az = j * 2.4,
        r = Math.sqrt(j) * 0.0031
      shop.bead(
        honey,
        [x + Math.cos(az) * r, y + 0.013 + 0.004 * random(), z + 0.008 + Math.sin(az) * r],
        [0.0038, 0.004, 0.0038],
        [0, 0, 0],
        5,
      )
    }
  }
  return tea
}
