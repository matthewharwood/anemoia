import * as T from 'three'
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'
import type { Trip } from '../game/expedition.ts'
import { asset } from '../game/files.ts'
import { clamp, rng, smooth, tau } from '../game/math.ts'
import { stop } from '../game/site.ts'
import { Passage } from '../game/track.ts'
import type { LastStop } from '../encounter/last-stop.ts'
import { Flint } from '../encounter/vessel.ts'
import type { Grove } from '../grove/grove.ts'
import type { Lens } from './lens.ts'

export interface Stage {
  scene: T.Scene
  renderer: T.WebGLRenderer
  lens: Lens
  camera: T.PerspectiveCamera
  grove: Grove
  encounter: LastStop
}

const colours = [0xffc263, 0x6ef4ee, 0x99c1ff, 0xf989ab, 0xff825a, 0x9ff7bb, 0xc7e8ff, 0xffdda4]

// Drift, rain, rising bubbles, blossoms, cinders, paper, snow and dust.
// Single batched field in world space so the camera can move through it.
function air() {
  const random = rng(511)
  const geometry = new T.BufferGeometry()
  const particles = Float32Array.from({ length: 3 * 340 }, () => random())
  geometry.setAttribute('position', new T.BufferAttribute(particles, 3))
  const uniforms = {
    tint: { value: new T.Color() },
    height: { value: 0 },
    time: { value: 0 },
    stage: { value: 0 },
    rate: { value: 0 },
  }
  const field = new T.Points(
    geometry,
    new T.ShaderMaterial({
      uniforms,
      transparent: true,
      depthWrite: false,
      vertexShader: `
      uniform float time, rate, height, stage;
      varying float fade, turn;
      void main(){
        turn=position.x*34.+time*(.45+position.z);
        float rain=1.-step(.1,abs(stage-1.));
        float y=fract(position.y+time*rate*(.77+.31*position.z));
        vec3 p=vec3(4.9+position.x*6.,y*4.+.1,-9.5+position.z*7.5);
        p.z+=mix(sin(turn)*.37,y*.27,rain);
        vec4 eye=modelViewMatrix*vec4(p,1.);
        gl_Position=projectionMatrix*eye;
        gl_PointSize=clamp((.035+rain*.125)*height/max(.2,-eye.z),1.,64.);
        fade=smoothstep(.0,.16,y)*smoothstep(0.,.12,1.-y)*(.49+.22*sin(turn));
      }`,
      fragmentShader: `
      uniform vec3 tint;
      uniform float stage;
      varying float fade,turn;
      void main(){
        vec2 q=gl_PointCoord*2.-1.;
        float d=length(q);
        if(stage==1.)d=max(abs(q.x+.09*q.y)*15.,abs(q.y));
        if(stage==2.)d=abs(d-.65)*4.;
        if(stage==3.||stage==5.){
          q=mat2(cos(turn),sin(turn),-sin(turn),cos(turn))*q;
          q.x*=1.+2.*abs(cos(turn*1.3));
          d=stage==3.?length(q):max(abs(q.x),abs(q.y));
        }
        gl_FragColor=vec4(tint,fade*(1.-smoothstep(.28,1.,d)));
      }`,
    }),
  )
  field.frustumCulled = false
  function update(stage: number, time: number, height: number) {
    uniforms.time.value = time
    uniforms.stage.value = stage
    uniforms.height.value = height
    uniforms.tint.value.setHex(colours[stage]).multiplyScalar(2.6)
    uniforms.rate.value = [0.035, -1.35, 0.14, -0.135, 0.24, -0.16, -0.09, 0.048][stage]
    geometry.setDrawRange(0, [90, 340, 170, 180, 150, 120, 300, 105][stage])
  }
  return { field, update }
}

// Two engraved concentric tracks and 48 graduations, batched into a single draw.
function dial() {
  const lines: number[] = []
  function point(a: number, radius: number) {
    lines.push(Math.sin(a) * radius, 0, Math.cos(a) * radius)
  }
  for (let i = 0; i < 192; i++) {
    const a = (tau * i) / 192
    for (const r of [1, 1.13]) {
      point(a, r)
      point(a + tau / 192, r)
    }
    if (i % 4 === 0) {
      point(a, i % 16 === 0 ? 0.88 : 1.06)
      point(a, 1.13)
    }
  }
  const geometry = new T.BufferGeometry()
  geometry.setAttribute('position', new T.Float32BufferAttribute(lines, 3))
  const material = new T.LineBasicMaterial({
    transparent: true,
    blending: T.AdditiveBlending,
    depthWrite: false,
  })
  return new T.LineSegments(geometry, material)
}

function bolt() {
  const colour = new T.Color()
  const mesh = new T.InstancedMesh(
    new T.IcosahedronGeometry(1, 1),
    new T.MeshBasicMaterial({ blending: T.AdditiveBlending, transparent: true, depthWrite: false }),
    42,
  )
  mesh.frustumCulled = false
  const matrix = new T.Matrix4()
  function fly(a: T.Vector3, b: T.Vector3, t: number, tint: number) {
    mesh.visible = t >= 0 && t < 1
    if (!mesh.visible) return
    colour.setHex(tint).multiplyScalar(5)
    mesh.material.color.copy(colour)
    for (let i = 0; i < mesh.count; i++) {
      const tail = i < 18
      const u = clamp((t - (tail ? i * 0.016 : 0)) / 0.62)
      const spread = tail ? i * 0.003 : Math.max(0, t - 0.61) * 1.6
      const angle = i * 2.39996
      const r = tail
        ? (0.065 - i * 0.0033) * (1 - smooth(0.8, 1, t))
        : 0.028 * Math.sin(Math.PI * clamp((t - 0.61) / 0.39))
      matrix.makeScale(r, r, r)
      matrix.setPosition(
        a.x + (b.x - a.x) * u + spread * Math.cos(angle * 2),
        a.y + (b.y - a.y) * u + 0.36 * Math.sin(Math.PI * u) + spread * Math.cos(angle),
        a.z + (b.z - a.z) * u + spread * Math.sin(angle),
      )
      mesh.setMatrixAt(i, matrix)
    }
    mesh.instanceMatrix.needsUpdate = true
  }
  return { mesh, fly }
}

export function weather({ scene, camera, lens, grove, encounter, renderer }: Stage) {
  const tracks = [new Passage(-1, [0, 9], grove.land), new Passage(1, [0, 9], grove.land)]
  const glass = new Flint()
  const target = new T.Vector3()
  const team = [new T.Vector3(4.1, 1.33, -6.55), new T.Vector3(4.1, 1.27, -4.95), new T.Vector3()]
  const circle = dial()
  const shot = bolt()
  const motes = air()
  const light = new T.PointLight(0xffbf70, 1, 5)
  light.position.set(5.9, 1.74, -6.92)
  scene.add(circle, shot.mesh, light, motes.field)
  const loader = new GLTFLoader()
  let guardian: T.Group | undefined
  let cups: T.Group | undefined
  let pivots: Record<string, T.Object3D> = {}
  async function load(stage: number) {
    if (!cups) {
      cups = (await loader.loadAsync(asset('./arcade/cups.glb'))).scene
      cups.position.set(6.25, grove.land.height(6.25, -4.5), -4.5)
      cups.visible = false
      cups.traverse((node) => {
        if (node instanceof T.Mesh) node.castShadow = node.receiveShadow = true
      })
      scene.add(cups)
    }
    const model = await loader.loadAsync(asset('./arcade/boss' + (stage + 1) + '.glb'))
    if (!model.scene.getObjectByName('Head')) throw Error('Guardian missing head pivot')
    if (guardian) {
      scene.remove(guardian)
      const materials = new Set<T.MeshStandardMaterial>()
      guardian.traverse((node) => {
        if (node instanceof T.Mesh) {
          node.geometry.dispose()
          materials.add(node.material)
        }
      })
      for (const m of materials) {
        m.map?.dispose()
        m.normalMap?.dispose()
        m.roughnessMap?.dispose()
        m.dispose()
      }
    }
    guardian = model.scene
    pivots = {}
    guardian.traverse((node) => {
      if (node.name) pivots[node.name] = node
      if (node instanceof T.Mesh) {
        node.castShadow = true
        node.receiveShadow = true
      }
    })
    guardian.rotation.y = -Math.PI / 2
    scene.add(guardian)
    light.color.setHex(colours[stage])
    circle.material.color.copy(light.color).multiplyScalar(3.8)
    lens.cut()
  }
  function draw(s: Trip, view: number, time: number, quality: number) {
    if (!guardian || !cups) return
    cups.visible = s.gifted
    const height = renderer.domElement.height
    motes.update(s.stage, time, height)
    renderer.info.reset()
    const portrait = clamp((1.12 - camera.aspect) * 1.5)
    const impact = clamp(1 - s.burst / 38)
    const hurt = s.mode === 3 ? 1 : clamp(1 - s.pulse / 30)
    const smash = Math.sin(Math.PI * smooth(0.43, 0.94, impact))
    const hit = Math.sin(Math.PI * smooth(0.47, 1, hurt))
    const wave = s.mode === 0 ? 2 : s.wave
    const scale = [0.4, 0.58, 0.85][wave]
    const dissolve = (s.mode === 1 || s.mode === 2) && s.foe === 0 ? smooth(32, 94, s.elapsed) : 0
    const y = grove.land.height(7.25, -5.75)
    const swim = s.stage === 2 || s.stage === 5
    const hover = swim ? 0.34 + 0.095 * Math.sin(time * 2.4) : 0
    const swipe = Math.sin(Math.PI * smooth(0.0, 0.63, impact))
    guardian.position.set(7.25 - 0.35 * swipe + 0.12 * hit, y + hover, -5.75)
    guardian.scale.setScalar(scale * Math.max(0.01, 1 - dissolve))
    guardian.rotation.z = -0.065 * hit + 0.026 * Math.sin(time * 2.3)
    target.copy(guardian.position)
    target.y += scale * 1.1
    target.x -= 0.55 * scale
    const head = pivots.Head
    head.rotation.y = 0.105 * Math.sin(time * 1.8)
    head.rotation.x = 0.038 * Math.sin(time * 3.2) - 0.27 * swipe + 0.16 * hit
    for (const side of ['L', 'R']) {
      const wing = pivots['Wing' + side]
      if (wing) wing.rotation.z = (side === 'L' ? -1 : 1) * (0.28 * Math.sin(time * 3.6) + 0.51 * swipe)
      const foot = pivots['Fore' + side]
      if (foot) foot.rotation.x = -swipe * 0.38
    }
    if (pivots.Tail) pivots.Tail.rotation.y = 0.19 * Math.sin(time * 2.8)
    for (let n = 1; pivots['Segment' + n]; n++)
      pivots['Segment' + n].rotation.y = 0.045 * Math.sin(2 * time - n * 0.6)
    circle.position.set(7.25, y + 0.069, -5.75)
    circle.scale.setScalar(0.54 + 1.08 * scale + 0.08 * hit)
    circle.rotation.y = time * 0.132
    light.intensity = 2.3 + 1.7 * swipe + 4 * hit

    camera.up.set(0, 1, 0)
    if (view === 2) {
      // Rotate the long axis of the arena into the long axis of the screen.
      const tall = camera.aspect < 1
      if (tall) camera.up.set(1, 0, 0)
      else camera.up.set(0, 0, -1)
      camera.position.set(tall ? 5.27 : 5.35, 7.6, tall ? -5.75 : -5.16)
      camera.lookAt(camera.position.x, 0.14, camera.position.z)
      camera.fov = tall ? 89 : 53
    } else {
      if (view === 0) camera.position.set(2.45 - portrait * 0.84, 2.03, -6.15 + portrait * 0.4)
      else camera.position.set(3.96, 1.56, -5.75)
      camera.lookAt(7.25, 0.46 + scale * 0.35 + hover, -5.75)
      camera.fov = (view === 0 ? 50 : 62) + portrait * 30
    }
    camera.updateProjectionMatrix()
    grove.update(camera, time, 0, quality)
    encounter.update(camera, time, 14 + time, height, tracks)
    encounter.cast.forEach((actor, i) => {
      const z = team[i].z
      const x = 3.9
      const ground = grove.land.height(x, z)
      const cast = s.last === i + 1 ? Math.sin(Math.PI * Math.sqrt(hurt)) : 0
      actor.root.position.fromArray(stop.local(x, ground, z))
      actor.root.rotation.y = Math.PI + (i ? 1 : -1) * 0.2
      actor.bones.Chest.rotation.x += cast * 0.16 - (s.target === i ? 0.17 * smash : 0)
      actor.bones.ArmR.rotation.x -= 1.05 * cast
      actor.bones.Head.rotation.x += s.hp[i] === 0 ? 0.55 : 0
      // Wardrobe resets this local rotation each frame. Match the Bevy battle pose.
      if (i === 1) actor.bones.Neck.getObjectByName('Pink glass · a captured ripple')?.rotateZ(-0.14)
      const field = grove.uniforms
      ;(i ? field.passengerB : field.passengerA).value.set(x, ground, z)
      for (let j = 0; j < 2; j++) field.boots.value[i * 2 + j].set(x, ground, z + 0.12 * (j ? 1 : -1))
    })
    const copper = team[2]
    const drift = 0.24 * Math.sin(time * 1.74)
    copper.set(
      4.65 + 0.14 * Math.cos(time * 2.3),
      1.47 + 0.12 * Math.sin(time * 2.4) + portrait * 0.16,
      -5.75 + (view === 1 ? -0.35 + portrait * 0.16 + 0.12 * drift : 0.38 + drift),
    )
    encounter.moth.follow(copper, Math.PI / 2, time, 1, 0.91, height)
    encounter.moth.root.scale.multiplyScalar(2.2)
    encounter.moth.root.visible = s.hp[2] > 0
    const enemy = s.last === 4
    shot.fly(
      enemy ? target : team[Math.max(0, s.last - 1)],
      enemy ? team[s.target] : target,
      enemy ? impact : hurt,
      enemy ? 0xff704e : [0xffdb88, 0x86ffd8, 0xff9038][s.last - 1],
    )
    lens.render(scene, time, [4.15, 2.35, 6.9][view], 4, quality, glass)
  }
  return { draw, load, hasCups: () => !!cups?.visible }
}
