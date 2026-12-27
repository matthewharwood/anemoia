import * as T from 'three'
import { beats, doorway, site } from '../game/site.ts'
import { clamp, rng, smooth, tau } from '../game/math.ts'
import type { StopData } from './assets.ts'
import sealFragment from './water.frag.glsl?raw'

const { centerY, radius } = doorway
const width = site.width
const vertex = /*glsl*/ `
 varying vec3 vShell;
 uniform float clock;
 uniform float wake;
 uniform vec2 watch;
 vec3 feelers(vec3 p){
   // Each stalk keeps its own pivot and inertia above the living neck.
   float head=smoothstep(.288,.373,p.x)*smoothstep(.14,.52,p.y);
   float stalk=smoothstep(.612,.793,p.y)*smoothstep(.203,.25,p.x);
   float side=sign(p.x-.399);
   float phase=clock*.81+side*.78;
   float looking=sin(clock*.59)*.0065-.011*wake+.009*watch.x;
   float breath=.002*sin(clock*1.48);
   p.x+=head*looking+stalk*(side*(.006+.006*sin(phase))+.013*watch.x+.004*sin(clock*1.2));
   p.y+=head*(breath+.006*wake)+stalk*(.006*cos(phase)-wake*.009+.009*watch.y);
   p.z+=head*(.003*sin(clock*.71)+.01*wake)+stalk*(.011*sin(phase)+.02*wake);
   return p;
 }
`
const cut = /*glsl*/ `
 varying vec3 vShell;
 uniform sampler2D nacre;
 uniform float opening;
 uniform float clock;
 uniform float pulse;
 uniform float retract;
 float aperture(vec3 p){
   vec2 q=p.xy-vec2(0.,${centerY.toFixed(5)});
   float a=atan(q.y,q.x);
   float organic=sin(9.*a+clock*2.3)*.032+.023*sin(a*17.-clock*2.5)+.012*sin(35.*a+clock*3.9);
   float iris=length(q)-${radius.toFixed(5)}*opening-organic*4.*opening*(1.-opening);
   // Roll the lip from the centre down into a shallow threshold. This
   // keeps the tread box inside the foot while the membrane is still small.
   float hem=.744-retract*.86+.033*sin(p.x*21.+clock*4.)*(1.-retract);
   float threshold=max(max(abs(p.x)-.922*sqrt(retract),p.y-.749),hem-p.y);
   return min(iris,threshold+.18*(1.-retract));
 }
`
export function shellMaterial(scan: StopData['snail'], nacre: T.Texture) {
  const u = {
    nacre: { value: nacre },
    clock: { value: 0 },
    wake: { value: 0 },
    watch: { value: new T.Vector2() },
    opening: { value: 0 },
    pulse: { value: 0 },
    retract: { value: 0 },
  }
  const mesh = scan.mesh
  // Seat the curled edge and tail in the live moss. The source sculpt
  // was rounded underneath for display on a plinth. Warp only the soft foot
  // and do it before fitting the threshold so both depth passes agree.
  const pos = mesh.geometry.getAttribute('position')
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i),
      y = pos.getY(i)
    const weight = 1 - smooth(0.022, 0.095, y)
    const compress = (0.099 + 0.083 * smooth(0.209, 0.389, Math.abs(x))) * weight
    pos.setY(i, y - compress / width)
  }
  pos.needsUpdate = true
  mesh.geometry.computeBoundingSphere()
  mesh.scale.setScalar(width)
  mesh.position.y = -0.06
  const m = mesh.material
  mesh.castShadow = true
  mesh.receiveShadow = true
  m.color.setRGB(1.064, 0.854, 1.42)
  m.roughness = 0.653
  m.metalness = 0.32
  m.normalScale.setScalar(0.884)
  m.envMapIntensity = 0.299
  const shader = (material: T.MeshStandardMaterial | T.MeshDepthMaterial, depth: boolean) => {
    material.onBeforeCompile = (s) => {
      Object.assign(s.uniforms, u)
      s.vertexShader =
        vertex +
        s.vertexShader.replace(
          '#include <begin_vertex>',
          `
        vec3 transformed=feelers(position);
        vShell=transformed*${width.toFixed(5)}-vec3(0.,.06,0.);
      `,
        )
      s.fragmentShader =
        cut +
        s.fragmentShader.replace(
          '#include <clipping_planes_fragment>',
          `
         #include <clipping_planes_fragment>
         float lip=aperture(vShell);
         bool frontLayer=vShell.z>.86;
         if(opening>0.&&frontLayer&&lip<0.)discard;
      `,
        )
      if (!depth)
        s.fragmentShader = s.fragmentShader.replace(
          '#include <opaque_fragment>',
          `
       // Pearly diffuse wrap on the neck. Keep the antennae out of the cut.
       float skin=max(smoothstep(2.,2.47,vShell.x),1.-smoothstep(.45,.91,vShell.y));
       float rimLight=pow(1.-max(0.,dot(normal,normalize(vViewPosition))),2.);
       // Fine transverse striations follow the whorl instead of world space.
       vec3 radial=vShell-vec3(-.67,2.73,-.02);
       vec2 surfacePath=vec2(atan(radial.x,radial.z)*1.59,vShell.y*.78+.016*vShell.x*vShell.x);
       vec3 nacreLight=texture2D(nacre,surfacePath).rgb;
       float flake=pow(smoothstep(.46,.97,nacreLight.b),2.);
       float top=smoothstep(1.,4.26,vShell.y);
       vec3 specBand=vec3(.92,.57,.84)*(.32+.65*top)*(1.-skin);
       float gloss=pow(max(0.,dot(normal,normalize(vViewPosition)+vec3(.14,.67,0.))/1.255),15.);
       outgoingLight*=mix(vec3(.774,.698,1.02)+.57*(nacreLight-vec3(.499,.365,.278)),vec3(.815,.752,.929),skin);
       outgoingLight+=specBand*(.16*rimLight+flake*(.64+1.6*top)+gloss*.401);
       outgoingLight+=diffuseColor.rgb*vec3(.36,.25,.54)*(.3+.72*skin);
       outgoingLight+=vec3(.21,.095,.18)*rimLight*(.6+skin);
       float nearGround=smoothstep(.02,.29,vShell.y);
       outgoingLight*=mix(vec3(.268,.292,.229),vec3(1.),nearGround);
       if(frontLayer){
          float gold=exp(-abs(lip)*41.)+.17*exp(-abs(lip)*6.);
          float glint=.8+.2*sin(vShell.y*74.+vShell.x*58.+clock*9.);
          outgoingLight+=pulse*vec3(7.8,3.45,1.18)*gold*glint;
          outgoingLight+=vec3(.19,.06,.04)*retract*exp(-abs(lip)*7.);
       }
       #include <opaque_fragment>
      `,
        )
    }
    material.customProgramCacheKey = () => (depth ? 'foot-depth' : 'shell-wet')
  }
  shader(m, false)
  mesh.customDepthMaterial = new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking })
  shader(mesh.customDepthMaterial as T.MeshDepthMaterial, true)
  return u
}

// Front z at points along a circular aperture. Build once from the reduced GLB
// using triangle barycentrics instead of approximating the whorl with a sphere.
export function profile(g: T.BufferGeometry) {
  const count = 240,
    span = 3.5,
    step = span / count
  const values = new Float32Array(count * count)
  const attr = g.getAttribute('position'),
    index = g.index!.array
  const xyz = Array.from({ length: attr.count }, (_, i) => [
    (attr.getX(i) * width + span / 2) / step,
    (attr.getY(i) * width - 0.06 - centerY + span / 2) / step,
    attr.getZ(i) * width,
  ])
  for (let i = 0; i < index.length; i += 3) {
    const [ax, ay, az] = xyz[index[i]],
      [bx, by, bz] = xyz[index[i + 1]],
      [cx, cy, cz] = xyz[index[i + 2]]
    if (Math.max(az, bz, cz) < 0.86) continue
    const det = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
    if (Math.abs(det) < 1e-7) continue
    const x0 = Math.max(0, Math.ceil(Math.min(ax, bx, cx))),
      x1 = Math.min(count - 1, Math.floor(Math.max(ax, bx, cx)))
    const y0 = Math.max(0, Math.ceil(Math.min(ay, by, cy))),
      y1 = Math.min(count - 1, Math.floor(Math.max(ay, by, cy)))
    for (let j = y0; j <= y1; j++)
      for (let k = x0; k <= x1; k++) {
        const a = ((by - cy) * (k - cx) + (cx - bx) * (j - cy)) / det,
          b = ((cy - ay) * (k - cx) + (ax - cx) * (j - cy)) / det
        if (a >= 0 && b >= 0 && a + b <= 1)
          values[j * count + k] = Math.max(values[j * count + k], az * a + bz * b + cz * (1 - a - b))
      }
  }
  return (x: number, y: number) => {
    const sx = clamp(Math.round((x + span / 2) / step), 1, count - 2),
      sy = clamp(Math.round((y - centerY + span / 2) / step), 1, count - 2)
    let z = 0,
      n = 0
    for (let i = -1; i <= 1; i++)
      for (let j = -1; j <= 1; j++) {
        const v = values[(sy + j) * count + sx + i]
        if (v > 0.85) {
          z += v
          n++
        }
      }
    return n ? z / n : 1.51
  }
}

const sealVertex = /*glsl*/ `
 uniform float extent;
 uniform float time;
 varying vec2 disc;
 varying vec3 ray;
 varying vec2 scaleUV;
 void main(){
    disc=position.xy;
    float r=length(disc);
    vec3 local=vec3(disc*extent,(1.-r*r)*extent*.33+sin(25.*r-6.*time)*.012);
    vec4 p=modelMatrix*vec4(local,1.);
    ray=transpose(mat3(modelMatrix))*(cameraPosition-p.xyz);
    gl_Position=projectionMatrix*viewMatrix*p;
    scaleUV=.5*extent*vec2(projectionMatrix[0].x,projectionMatrix[1].y)/max(gl_Position.w,.25);
 }
`

function mistDrops() {
  const g = new T.BufferGeometry(),
    n = 430,
    attrs = new Float32Array(n * 3),
    rnd = rng(47)
  for (let i = 0; i < n; i++) {
    attrs.set([rnd() * tau, rnd(), rnd()], i * 3)
  }
  g.setAttribute('position', new T.BufferAttribute(attrs, 3))
  const u = { time: { value: 0 }, radius: { value: 0 }, height: { value: 0 } }
  const m = new T.ShaderMaterial({
    uniforms: u,
    transparent: true,
    blending: T.AdditiveBlending,
    depthWrite: false,
    vertexShader: `
    uniform float time,radius,height;
    varying float gain;
    void main(){
      float life=fract(time*(.71+.5*position.z)+position.y);
      float a=position.x+.056*sin(5.*life+position.x*87.);
      float r=radius*(.82+.21*life)+life*position.z*.44;
      vec3 v=vec3(vec2(cos(a),sin(a))*r,.18+.43*life);
      v.y+=life*life*(position.z-.25)*.93;
      vec4 p=modelViewMatrix*vec4(v,1.);
      gl_Position=projectionMatrix*p;
      gain=sin(life*3.14159)*(1.-smoothstep(2.1,3.8,time))*smoothstep(.05,.6,time);
      gl_PointSize=clamp(height*(.005+.026*position.z*position.z)/max(-p.z,.2),1.,23.);
    }`,
    fragmentShader: `varying float gain;void main(){
    vec2 q=gl_PointCoord*2.-1.;
    float a=1.-smoothstep(.03,1.,dot(q,q));
    gl_FragColor=vec4(3.,1.74,.72,gain*a*a);
   }`,
  })
  const points = new T.Points(g, m)
  points.position.set(0, centerY, 2.57)
  points.frustumCulled = false
  points.renderOrder = 4
  return { points, u }
}

export class Shell {
  private readonly skin
  private readonly drops = mistDrops()
  private glass?: T.FramebufferTexture
  private readonly u = {
    time: { value: 0 },
    extent: { value: 0 },
    peel: { value: 0 },
    sheen: { value: 0 },
    viewport: { value: new T.Vector2() },
    interior: { value: null as T.Texture | null },
    canopy: { value: null as T.Texture | null },
    basis: { value: new T.Matrix3() },
  }
  private readonly seal = new T.Mesh(
    new T.RingGeometry(0, 1, 112, 23),
    new T.ShaderMaterial({
      uniforms: this.u,
      vertexShader: sealVertex,
      fragmentShader: sealFragment,
      transparent: true,
      side: T.DoubleSide,
      depthWrite: true,
      forceSinglePass: true,
    }),
  )
  private readonly flare = new T.PointLight(0xffb568, 0, 4.4, 1.75)
  constructor(root: T.Group, data: StopData) {
    this.skin = shellMaterial(data.snail, data.nacre)
    root.add(data.snail.scene)
    this.seal.onBeforeRender = (renderer, scene) => {
      const target = renderer.getRenderTarget()
      if (!target) return
      const { width: w, height: h } = target
      if (!this.glass || this.glass.image.width !== w || this.glass.image.height !== h) {
        this.glass?.dispose()
        const image = (this.glass = new T.FramebufferTexture(w, h))
        image.type = T.HalfFloatType
        image.minFilter = image.magFilter = T.LinearFilter
        this.u.interior.value = image
        this.u.viewport.value.set(w, h)
      }
      this.u.canopy.value = scene.environment
      this.u.basis.value.setFromMatrix4(this.seal.matrixWorld)
      renderer.copyFramebufferToTexture(this.glass)
    }
    this.seal.position.set(0, centerY, 2.575)
    this.seal.frustumCulled = false
    this.seal.renderOrder = 3
    this.flare.position.set(0, centerY, 2.96)
    root.add(this.seal, this.drops.points, this.flare)
  }
  update(now: number, t: number, eye: T.Vector3, height: number) {
    const { skin, u } = this
    const opening = smooth(beats.spark, beats.open, t)
    const glow = smooth(0.16, 0.61, t) * (1 - smooth(1.56, 2.79, t))
    skin.clock.value = now
    skin.opening.value = opening
    skin.watch.value.set(clamp((eye.x - 2.8) / 7, -1, 1), clamp((eye.y - 3) / 7, -0.8, 1))
    skin.wake.value = smooth(-0.001, 0.75, t) * (1 - 0.52 * smooth(1.6, 4, t))
    skin.pulse.value = glow
    skin.retract.value = smooth(1.54, 2.101, t)
    this.flare.intensity = glow * 2.9
    this.seal.visible = t > beats.spark && t < 2.41
    this.drops.points.visible = t > beats.spark && t < beats.clear + 0.62
    this.drops.u.time.value = t - 0.35
    this.drops.u.height.value = height
    this.drops.u.radius.value = radius * opening
    u.extent.value = radius * opening
    u.time.value = t
    u.peel.value = smooth(1.665, 2.39, t)
    u.sheen.value = smooth(0.45, 1.81, t) * (1 - smooth(2, 3.08, t))
  }
}
