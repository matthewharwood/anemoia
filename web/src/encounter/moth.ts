import * as T from 'three'
import { doorway, stop as site } from '../game/site.ts'
import { mix, smooth } from '../game/math.ts'
import type { StopData } from './assets.ts'

// A 69 mm wingspan, on the path and inside the jar alike. Keep the
// silhouette and its eye spots from changing at either handoff.
const copperScale = 0.774
const forward = new T.Quaternion().setFromAxisAngle(new T.Vector3(0, 1, 0), Math.PI * 0.5)
const through = new T.Quaternion().setFromAxisAngle(new T.Vector3(0, 1, 0), 0.44)
const shellPoint = new T.Vector3(0, doorway.centerY, 2.61)
const rest = new T.Vector3(-1.599, 1.852, 11.622)
const landing = new T.Vector3(),
  rotation = new T.Quaternion(),
  unit = new T.Vector3()
const matrix = new T.Matrix4()

/** One moth, from the far bank through the open seal to Nella's glass.
 * All marks are authored in the same local frame as the encounter. */
export class Moth {
  readonly root = new T.Group()
  private readonly left: T.Object3D
  private readonly right: T.Object3D
  private readonly backL: T.Object3D
  private readonly backR: T.Object3D
  private readonly anchor: T.Object3D
  private readonly stop: T.Group
  private readonly glow
  private readonly route = new T.CatmullRomCurve3([
    rest,
    new T.Vector3(-1.113, 1.619, 10.495),
    new T.Vector3(-0.612, 1.652, 9.191),
    new T.Vector3(-1.101, 1.532, 7.37),
    new T.Vector3(-1.41, 1.675, 5.451),
    new T.Vector3(-0.514, 1.405, 4.04),
    shellPoint,
  ])
  constructor(stop: T.Group, nella: T.Group, data: StopData) {
    this.stop = stop
    this.anchor = nella.getObjectByName('Landing')!
    this.root.name = 'Last light'
    const model = data.copper.scene
    model.name = 'Copper'
    this.root.add(model)
    this.left = model.getObjectByName('ForeL')!
    this.right = model.getObjectByName('ForeR')!
    this.backL = model.getObjectByName('HindL')!
    this.backR = model.getObjectByName('HindR')!
    model.traverse((mesh) => {
      if (!(mesh instanceof T.Mesh)) return
      if (!mesh.material.map) return
      const body = mesh.name.includes('body')
      mesh.material.map.updateMatrix()
      mesh.material = new T.ShaderMaterial({
        uniforms: {
          fit: { value: mesh.material.map.matrix },
          scales: { value: mesh.material.map },
          thorax: { value: body ? 1 : 0 },
        },
        side: T.DoubleSide,
        vertexShader: `uniform mat3 fit;varying vec2 coord;varying vec3 n;
         void main(){coord=(fit*vec3(uv,1.)).xy;n=normalMatrix*normal;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
        fragmentShader: `varying vec2 coord;varying vec3 n;
        uniform sampler2D scales;
        uniform float thorax;
        void main(){
          vec3 dust=texture2D(scales,coord).rgb;
          float sun=abs(dot(normalize(n),normalize(vec3(.27,.51,.75))));
          float edge=smoothstep(.67,.991,abs(dot(normalize(n),vec3(0.,0.,1.))));
          float backlight=mix(.91,1.62,sun);
          vec3 color=pow(dust,vec3(1.28))*vec3(1.34,1.18,1.06)*backlight;
          color+=vec3(.019,.005,.003)+dust*dust*edge*.34;
          color*=mix(1.,.59,thorax);
          gl_FragColor=vec4(color,.505);
        }`,
      })
    })

    const geo = new T.BufferGeometry()
    geo.setAttribute('position', new T.Float32BufferAttribute([0, 0, 0], 3))
    this.glow = new T.Points(
      geo,
      new T.ShaderMaterial({
        depthWrite: false,
        transparent: true,
        blending: T.AdditiveBlending,
        uniforms: { light: { value: 0 }, size: { value: 1 } },
        vertexShader: `uniform float size;void main(){
         vec4 p=modelViewMatrix*vec4(position,1.);gl_Position=projectionMatrix*p;
         gl_PointSize=clamp(size/max(.28,-p.z),1.,184.);
       }`,
        fragmentShader: `uniform float light;void main(){
         vec2 q=gl_PointCoord*2.-1.;float r=dot(q,q);
         float falloff=exp(-11.*r)+.22*exp(-4.*r)+2.45*exp(-176.*r);
         gl_FragColor=vec4(1.7,.8,.21,light*falloff);
       }`,
      }),
    )
    this.glow.renderOrder = 9
    this.root.add(this.glow)
    stop.add(this.root)
  }
  point() {
    return this.root.getWorldPosition(new T.Vector3())
  }
  // Continue the same pair of wing meshes. Convert into the carriage
  // frame only at the boundary so the jar can keep a world-space grip.
  follow(
    world: T.Vector3,
    yaw: number,
    now: number,
    flight: number,
    light: number,
    height: number,
    atRim = 0,
  ) {
    const m = this.root
    m.visible = true
    m.position.fromArray(site.local(world.x, world.y, world.z))
    m.rotation.set(
      0.18 + 0.211 * Math.sin(now * 3.51) * flight,
      Math.PI / 2 - yaw,
      0.156 + 0.17 * Math.sin(now * 2.81) + 0.225 * Math.sin(now * 4.37) * flight,
      'YXZ',
    )
    m.rotation.x *= 1 - atRim
    m.rotation.z *= 1 - atRim
    const flap = mix(
      0.438 +
        0.16 * Math.sin(now * 3.6) +
        0.172 * Math.sin(now * 22.4) * Math.pow(0.5 + 0.5 * Math.cos(now * 2.12), 6),
      0.47 + 0.77 * Math.sin(now * 31.3),
      flight,
    )
    this.left.rotation.y = flap
    this.right.rotation.y = -flap
    const lag = flap - 0.15 * flight * Math.cos(now * 31.3) - 0.071
    this.backL.rotation.y = lag
    this.backR.rotation.y = -lag
    m.scale.setScalar(copperScale)
    this.glow.visible = light > 0.001
    this.glow.material.uniforms.light.value = light * (0.72 + 0.16 * Math.sin(now * 7.6))
    this.glow.material.uniforms.size.value = height * 0.248
  }
  update(t: number, now: number, hover: number, lead: number, height: number) {
    const m = this.root
    m.visible = hover >= 0 || t >= 0
    if (!m.visible) return
    const progress = smooth(0, 4.16, lead)
    const settle = smooth(1.25, 2.62, t)
    const approach = smooth(0, 0.43, t)
    if (hover >= 0) {
      this.route.getPointAt(progress, m.position)
      m.position.lerp(shellPoint, approach)
      const f = (1 - smooth(0.22, 1, progress)) * (1 - approach)
      m.position.x += f * (0.156 * Math.sin(hover * 3.43) + 0.36 * (1 - smooth(0, 1.31, hover)))
      m.position.y += f * (0.097 * Math.sin(hover * 4.137) - 0.623 * (1 - smooth(0, 3.33, hover)))
      m.position.z += f * (0.184 * Math.sin(hover * 1.43) + 0.357 * (1 - smooth(0, 1.45, hover)))
    } else m.position.copy(shellPoint)
    m.quaternion.copy(forward).slerp(through, Math.max(approach, progress))
    if (settle > 0) {
      this.anchor.updateWorldMatrix(true, false)
      matrix.copy(this.stop.matrixWorld).invert().multiply(this.anchor.matrixWorld)
      matrix.decompose(landing, rotation, unit)
      m.position.lerp(landing, settle)
      const arc = Math.sin(Math.PI * settle)
      m.position.y += 0.5 * arc
      m.position.x += 0.42 * arc
      m.quaternion.slerp(rotation, settle)
    }
    const f = 1 - settle
    m.rotateZ(0.149 + f * 0.45 * Math.sin(3 * now))
    m.rotateX(0.096 * Math.sin(4 * now))
    const flap = mix(
      0.353 +
        0.094 * Math.sin(now * 2.4) +
        0.27 * Math.sin(17 * now) * Math.pow(0.5 + 0.5 * Math.sin(now * 1.8), 10),
      0.6 + 0.851 * Math.sin(now * 30.3),
      f,
    )
    this.left.rotation.y = flap
    this.right.rotation.y = -flap
    this.backL.rotation.y = flap - 0.069 - 0.17 * f * Math.cos(now * 30.3)
    this.backR.rotation.y = -this.backL.rotation.y
    m.scale.setScalar(copperScale)
    this.glow.material.uniforms.size.value = height * (0.393 + 0.153 * progress)
    this.glow.material.uniforms.light.value =
      (hover < 0 ? 1 : smooth(0, 0.487, hover)) * (0.47 + 0.126 * Math.sin(now * 5)) * (1 - settle)
    this.glow.visible = settle < 1
  }
}
