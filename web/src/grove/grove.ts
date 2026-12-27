import * as T from 'three'
import { type GroveData } from './assets.ts'
import { Land, road } from '../game/land.ts'
import { cell, rng, smooth, tau, mix } from '../game/math.ts'
import { doorway, site, stop } from '../game/site.ts'
import vertexShader from './plants.vert.glsl?raw'
import fragmentShader from './plants.frag.glsl?raw'

type Batch = { mesh: T.InstancedMesh; range: number; poses: T.Matrix4[]; near: number }
type MeadowTile = { x: number; z: number; kind: number; bounds: T.Box3; scale: number }
type GrassBatch = { mesh: T.Mesh<T.InstancedBufferGeometry>; attr: T.InstancedBufferAttribute; total: number }
const vec = new T.Vector3(),
  matrix = new T.Matrix4(),
  quat = new T.Quaternion(),
  scale = new T.Vector3()
const up = new T.Vector3(0, 1, 0)
function transform(x: number, y: number, z: number, s: number, yaw: number, sy = s) {
  return new T.Matrix4().compose(vec.set(x, y, z), quat.setFromAxisAngle(up, yaw), scale.set(s, sy, s))
}

export class Grove {
  readonly root = new T.Group()
  readonly land: Land
  readonly data: GroveData
  readonly shadowTexture = new T.WebGLRenderTarget(2048, 2048, {
    depthTexture: new T.DepthTexture(2048, 2048),
    minFilter: T.NearestFilter,
    magFilter: T.NearestFilter,
  })
  private readonly batches: Batch[] = []
  private readonly grass: GrassBatch[] = []
  private readonly meadow: MeadowTile[] = []
  private readonly materials = new Map<string, T.ShaderMaterial>()
  private readonly terrain: T.Mesh[] = []
  private readonly view = new T.Frustum()
  private readonly focal: T.Mesh[] = []
  private readonly grassBound = new T.Box3()
  private readonly groundBound = new T.Sphere(new T.Vector3(), 1.32)
  private readonly useFar = new Map<T.Mesh, T.BufferGeometry>()
  private readonly useNear = new Map<T.Mesh, T.BufferGeometry>()
  readonly uniforms
  constructor(data: GroveData) {
    this.data = data
    this.land = new Land(data.terrain.image.data as Uint8Array, data.layout.trunks)
    const look = data.card.look
    this.uniforms = {
      groom: { value: new T.Vector3() },
      time: { value: 0 },
      brush: { value: 0 },
      density: { value: 1 },
      field: { value: data.terrain },
      moss: { value: data.moss },
      bark: { value: data.bark },
      ambient: {
        value: new T.Color().setRGB(...look.ambient, T.SRGBColorSpace).multiplyScalar(look.brightness),
      },
      exposure: { value: 1 / (1.2 * 2 ** look.ev) },
      bounce: { value: data.bounce },
      lamina: { value: data.lamina },
      transmission: { value: data.transmission },
      leaf: { value: data.leaf },
      shadeOn: { value: 0 },
      shadowVP: { value: new T.Matrix4() },
      shade: { value: this.shadowTexture.depthTexture },
      landing: { value: new T.Vector3(...site.origin) },
      track: { value: new T.Vector3(...stop.world(0, 0.3, doorway.thresholdZ + 1)) },
      soles: { value: [new T.Vector4(-40, -40, -40, 0), new T.Vector4(-40, -40, -40, 0)] },
      boots: { value: Array.from({ length: 4 }, () => new T.Vector3(-50, -50, -50)) },
      localShadow: { value: null as T.DepthTexture | null },
      localVP: { value: new T.Matrix4() },
      localShade: { value: 0 },
      passengerA: { value: new T.Vector3(-50, -50, -50) },
      passengerB: { value: new T.Vector3(-50, -50, -50) },
      openDoor: { value: 0 },
    }
    this.root.name = 'The Grove'
    this.plantTrees()
    this.plantGround()
    this.plantGrass()
    this.plantFerns()
  }
  private material(flags: string) {
    if (!this.materials.has(flags)) {
      const m = new T.ShaderMaterial({
        name: flags,
        vertexShader,
        fragmentShader,
        defines: Object.fromEntries(flags.split(' ').map((s) => [s, 1])),
        uniforms: this.uniforms,
        vertexColors: true,
        side: ['WOOD', 'GROUND'].includes(flags) ? T.FrontSide : T.DoubleSide,
      })
      this.materials.set(flags, m)
    }
    return this.materials.get(flags)!
  }
  private batch(name: string, material: string, poses: T.Matrix4[], range: number, near = 0) {
    const geo = this.data.meshes[name]
    const mesh = new T.InstancedMesh(geo, this.material(material), poses.length)
    mesh.name = name
    mesh.frustumCulled = false
    mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
    this.root.add(mesh)
    this.batches.push({ mesh, poses, range, near })
    return mesh
  }
  private plantTrees() {
    const layout = this.data.layout,
      trees: Record<string, T.Matrix4[]> = {}
    for (const [i, [x, z, r]] of this.land.trunks.entries()) {
      const name = layout.variants[i] ?? 'cedar'
      const y = i < 2 ? 0.045 : this.land.height(x, z) - 0.02
      const pose = transform(x, y, z, r, i < 2 ? 0 : i * 2.39996, Math.max(r, 0.85))
      ;(trees[name] ??= []).push(pose)
    }
    const unit = rng(0x73514227)
    trees.distant = []
    for (let row = -7; row <= 7; row++)
      for (let col = -7; col <= 7; col++) {
        const x = (col + 0.67 * unit() - 0.335) * 4.95,
          z = (row + 0.67 * unit() - 0.335) * 4.95
        if (Math.max(Math.abs(x), Math.abs(z)) < 17 || Math.hypot(x, z) > 35) continue
        const r = 0.32 + unit() * 0.64
        const a = unit() * tau,
          s = 0.88 + 0.48 * unit()
        if (Math.max(Math.abs(x), Math.abs(z)) >= 18.1) {
          const ridge = smooth(18.1, 26, Math.max(Math.abs(x), Math.abs(z)))
          trees.distant.push(transform(x, mix(-0.35, this.bank(x, z) - 0.31, ridge), z, r, a, s))
        }
      }
    trees.islet = layout.suspended.map((v) => transform(...v))
    trees.bough = [new T.Matrix4()]
    for (const [variant, poses] of Object.entries(trees)) {
      const wood = variant + '_wood',
        far = wood + '-far'
      const m = this.batch(wood, 'WOOD', poses, 34)
      if (this.data.meshes[far] && variant !== 'islet') {
        if (poses.length > 1) {
          this.batches.at(-1)!.range = 9.6
          this.batch(far, 'WOOD', poses, 34, 9.6)
        } else {
          this.useFar.set(m, this.data.meshes[far])
          this.useNear.set(m, this.data.meshes[wood])
        }
      }
      this.batch(variant + '_leaves', 'CANOPY', poses, 33)
    }
  }
  // The playable field ends under a second, non-walkable ridge. Match
  // the last native vertex exactly and roll the distant woods into the fog.
  private bank(x: number, z: number) {
    const d = Math.max(Math.abs(x), Math.abs(z)) - 20
    const base = this.land.height(x, z)
    if (d <= 0) return base
    const crest =
      0.88 +
      0.34 * Math.sin(0.92 * x + 0.31 * z) +
      0.31 * Math.cos(0.285 * x - 0.521 * z) +
      0.21 * Math.cos(2.8 * x + 0.61 * z)
    return mix(base, crest + 0.248 * d, smooth(0, 4.66, d))
  }
  private plantGround() {
    const size = 4
    const extend = (v: number) => (Math.abs(v) <= 20 ? v : Math.sign(v) * (20 + (Math.abs(v) - 20) ** 2))
    for (let j = -6; j < 6; j++)
      for (let i = -6; i < 6; i++) {
        const make = (n: number) => {
          const nx = i === -6 || i === 5 ? 16 : n,
            nz = j === -6 || j === 5 ? 16 : n
          const p = new Float32Array((nx + 1) * (nz + 1) * 3),
            norm = new Float32Array(p.length),
            uv = new Float32Array((nx + 1) * (nz + 1) * 2),
            color = new Float32Array((nx + 1) * (nz + 1) * 4),
            idx = new Uint16Array(nx * nz * 6)
          let l = 0,
            k = 0
          for (let row = 0; row <= nz; row++)
            for (let col = 0; col <= nx; col++, l++) {
              const x = extend((i + col / nx) * size),
                z = extend((j + row / nz) * size)
              const y = this.bank(x, z),
                r = road(x, z)
              const h = 0.04
              const normal = vec
                .set(
                  this.bank(x - h, z) - this.bank(x + h, z),
                  2 * h,
                  this.bank(x, z - h) - this.bank(x, z + h),
                )
                .normalize()
              const wet = smooth(0, 0.2, r),
                crest = smooth(0.015, 0.32, y)
              p.set([x, y, z], l * 3)
              normal.toArray(norm, l * 3)
              uv.set([x * 0.89 + z * 0.24, z * 0.87 - x * 0.24], l * 2)
              color.set(
                [
                  2.1 * (1 - wet) + (0.66 + 0.21 * crest) * wet,
                  1.83 * (1 - wet) + (1.08 + 0.56 * crest) * wet,
                  0.75 * (1 - wet) + (0.76 + 0.53 * crest) * wet,
                  1,
                ],
                l * 4,
              )
              if (row < nz && col < nx) {
                const b = l + nx + 1
                idx.set([l, b, l + 1, l + 1, b, b + 1], k)
                k += 6
              }
            }
          const geom = new T.BufferGeometry()
          geom.setAttribute('position', new T.BufferAttribute(p, 3))
          geom.setAttribute('normal', new T.BufferAttribute(norm, 3))
          geom.setAttribute('uv', new T.BufferAttribute(uv, 2))
          geom.setAttribute('color', new T.BufferAttribute(color, 4))
          geom.setIndex(new T.BufferAttribute(idx, 1))
          geom.computeBoundingBox()
          geom.computeBoundingSphere()
          return geom
        }
        const geo = make(56),
          m = new T.Mesh(geo, this.material('GROUND'))
        m.name = 'Bank'
        m.renderOrder = -2
        this.root.add(m)
        this.terrain.push(m)
      }
  }
  private plantGrass() {
    // Build conservative bounds once. The imported vertex buffer contains only
    // blade roots, so its ordinary bounding box would cut the tips off on hills.
    // Include one field texel beyond the farthest root for bilinear filtering.
    const field = this.land.rgba
    for (let j = -19; j < 19; j++)
      for (let i = -19; i < 19; i++) {
        const x = i + 0.5,
          z = j + 0.5
        const [u, , v] = stop.local(x, 0, z)
        if ((u / 2.7) ** 2 + (v / 1.75) ** 2 < 1) continue
        let high = 0,
          low = 255,
          density = 0
        let x1 = x,
          x2 = x,
          z1 = z,
          z2 = z
        const start = ((22 + j) * 925 + 22 + i) * 21
        for (let row = -1; row <= 22; row++) {
          let at = 4 * (start + row * 925 - 1)
          for (let col = -1; col <= 22; col++, at += 4) {
            high = Math.max(high, field[at])
            low = Math.min(low, field[at])
            density = Math.max(density, field[at + 3])
            const scale = field[at + 3] / 255
            // Growth at a root is radial plus the signed slope groom.
            // Include full wind and a sample of interpolation error.
            const bend = 0.166 * scale + 0.047,
              rx = i + col / 21,
              rz = j + row / 21
            const sx = (field[at + 1] / 127.5 - 1) * 0.218 * scale,
              sz = (field[at + 2] / 127.5 - 1) * 0.218 * scale
            x1 = Math.min(x1, rx - bend + Math.min(0, sx))
            x2 = Math.max(x2, rx + bend + Math.max(0, sx))
            z1 = Math.min(z1, rz - bend + Math.min(0, sz))
            z2 = Math.max(z2, rz + bend + Math.max(0, sz))
          }
        }
        const scale = density / 255
        const bounds = new T.Box3(
          new T.Vector3(x1, (low * 2) / 255 - 0.29 - 0.54 * scale, z1),
          new T.Vector3(x2, (high * 2) / 255 - 0.243 + 0.207 * scale, z2),
        )
        this.meadow.push({ x, z, kind: cell(i, j) % 4, bounds, scale })
      }
    for (let tier = 0; tier < 3; tier++)
      for (let kind = 0; kind < 4; kind++) {
        const name = 'grass-' + tier + '-' + kind
        const ref = this.data.meshes[name]
        const geo = new T.InstancedBufferGeometry()
        geo.setIndex(ref.index!)
        for (const [key, a] of Object.entries(ref.attributes)) geo.setAttribute(key, a)
        const attr = new T.InstancedBufferAttribute(new Float32Array(420 * 3), 3)
        attr.setUsage(T.DynamicDrawUsage)
        geo.setAttribute('tile', attr)
        const mesh = new T.Mesh(geo, this.material('GRASS'))
        mesh.name = name
        mesh.frustumCulled = false
        mesh.renderOrder = 1
        this.grass.push({ mesh, attr, total: ref.index!.count })
        this.root.add(mesh)
      }
  }
  private plantFerns() {
    const { root, sites } = this.data.ferns
    for (let i = 0; i < 2; i++) {
      for (const [part, flag] of [
        ['tissue', 'FERN WET'],
        ['water', 'DEW'],
        ['glints', 'GLINT'],
      ]) {
        const name = 'fern-' + i + '-' + part
        const m = new T.Mesh(this.data.meshes[name], this.material(flag + (i === 0 ? ' HERO' : ' CROWN')))
        m.name = name
        m.position.set(...root)
        this.root.add(m)
        this.focal.push(m)
      }
    }
    const ferns: T.Matrix4[][] = Array.from({ length: 4 }, () => [])
    for (const [i, [[x, y, z], s, yaw]] of sites.entries()) {
      const [w, , l] = stop.local(x, y, z)
      if ((x > 2.3 && Math.abs(w) < 1.7 && l > 0) || Math.hypot(w / 3.8, l / 3.5) < 1) continue
      ferns[i % 4].push(transform(x, y, z, s, yaw))
    }
    for (const [i, [x, z, s]] of site.plusFerns.entries()) {
      ferns[i % 4].push(transform(x, this.land.height(x, z) - 0.085, z, s, i * 2.39996))
    }
    const unit = rng(58761)
    for (let edge = 0; edge < 4; edge++)
      for (let step = 0; step < 28; step++) {
        const r = 17.85 + 3.5 * unit(),
          v = -19.5 + (step + unit()) * 1.4
        const x = edge < 2 ? v : edge === 2 ? r : -r,
          z = edge < 2 ? (edge === 0 ? r : -r) : v
        ferns[step % 4].push(transform(x, this.bank(x, z) - 0.071, z, 0.78 + unit() * 0.95, unit() * tau))
      }
    ferns.forEach((poses, i) => {
      this.batch('rosette-' + i + '-0', 'FERN', poses, 4.9)
      this.batch('rosette-' + i + '-1', 'FERN', poses, 17, 4.9)
    })
    const sorrel: T.Matrix4[][] = Array.from({ length: 8 }, () => [])
    for (const [kind, [x, y, z], q, s] of this.data.sprigs) {
      const level = x > 1.8 ? this.land.height(x, z) - 0.018 : y
      if (x > 3.15 && x < 14 && Math.abs(z - site.origin[2]) < 1.8) continue
      sorrel[kind].push(new T.Matrix4().compose(vec.set(x, level, z), quat.fromArray(q), scale.fromArray(s)))
    }
    sorrel.forEach((poses, i) => this.batch('sorrel-' + i, 'SORREL', poses, 8.5))
  }
  private instances(camera: T.Camera, initial = false) {
    for (const { mesh, poses, range, near } of this.batches) {
      let n = 0
      for (const pose of poses) {
        const pos = vec.setFromMatrixPosition(pose)
        const d = Math.hypot(camera.position.x - pos.x, camera.position.z - pos.z)
        if (!initial && (d > range || (d <= near && near > 0))) continue
        if (this.useFar.has(mesh)) mesh.geometry = d > 10 ? this.useFar.get(mesh)! : this.useNear.get(mesh)!
        if (!initial) {
          this.groundBound.copy(mesh.geometry.boundingSphere!).applyMatrix4(pose)
          this.groundBound.radius += 0.08
          if (!this.view.intersectsSphere(this.groundBound)) continue
        }
        mesh.setMatrixAt(n++, pose)
      }
      mesh.count = n
      mesh.visible = n > 0
      if (n > 0) {
        mesh.instanceMatrix.clearUpdateRanges()
        mesh.instanceMatrix.addUpdateRange(0, n * 16)
        mesh.instanceMatrix.needsUpdate = true
      }
    }
  }
  /** A fixed sun means static tree shade is a single depth pass per load. */
  bakeShadows(renderer: T.WebGLRenderer, scene: T.Scene) {
    const sun = new T.OrthographicCamera(-16, 16, 16, -16, 1, 75)
    const aim = new T.Vector3(3.2, 1.6, -4)
    sun.position.set(6, 8, -4).normalize().multiplyScalar(38).add(aim)
    sun.lookAt(aim)
    sun.updateMatrixWorld(true)
    this.uniforms.shadowVP.value.multiplyMatrices(sun.projectionMatrix, sun.matrixWorldInverse)
    this.instances(sun, true)
    this.grass.forEach((g) => (g.mesh.visible = false))
    const parent = this.root.parent
    const stage = new T.Scene()
    stage.add(this.root)
    stage.overrideMaterial = new T.MeshBasicMaterial({ side: T.DoubleSide, colorWrite: false })
    renderer.setRenderTarget(this.shadowTexture)
    renderer.render(stage, sun)
    renderer.setRenderTarget(null)
    stage.overrideMaterial.dispose()
    stage.remove(this.root)
    if (parent) parent.add(this.root)
    this.uniforms.shadeOn.value = 1
    // A small probe inside this grove gives wet materials the actual silhouettes
    // of the surrounding canopy. The renderer filters it once for roughness.
    const cube = new T.WebGLCubeRenderTarget(192, { type: T.HalfFloatType })
    const camera = new T.CubeCamera(0.07, 40, cube)
    camera.position.set(...stop.world(0, 2.32, 2.9))
    camera.update(renderer, scene)
    scene.environment = cube.texture
    scene.environmentIntensity = 0.55
  }
  update(camera: T.PerspectiveCamera, t: number, brush: number, quality: number) {
    camera.updateMatrixWorld()
    this.view.setFromProjectionMatrix(
      matrix.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse),
    )
    this.uniforms.time.value = t
    // src/grove/fern.rs applies identical morph weights to water, veins and leaf.
    const anchor = this.data.ferns.anchor
    const phase = anchor[0] * 1.6 - anchor[2]
    this.uniforms.brush.value =
      brush + 0.051 * (Math.sin(1.53 * t + phase) + 0.32 * Math.sin(3.17 * t + phase * 2.3))
    this.instances(camera)
    const dist = camera.position.distanceToSquared(this.focal[0].position)
    for (const m of this.focal) m.visible = dist < (m.name.endsWith('tissue') ? 110 : 24)
    for (const m of this.terrain) m.visible = m.geometry.boundingBox!.distanceToPoint(camera.position) < 19.98
    const fraction = 0.23 + 0.77 * quality
    this.uniforms.density.value = 1.0 + (1 - fraction) * 0.35
    for (const [i, b] of this.grass.entries()) {
      const g = b.mesh.geometry
      g.instanceCount = 0
      g.setDrawRange(
        0,
        Math.floor((b.total * (i < 4 ? fraction : i < 8 ? 0.55 + 0.45 * quality : 1)) / 3) * 3,
      )
    }
    // The tiers meet over the same fade region as the native grass.
    // Lighter modes keep individual ribbons continuous but shorten the
    // distance at which the costliest blades are still visible.
    const fine = 1.15 + quality * 2.45,
      medium = 3.35 + quality * 3.65,
      far = 9 + quality * 8
    for (const { x, z, kind, bounds, scale } of this.meadow) {
      const dx = camera.position.x - x,
        dz = camera.position.z - z
      const square = dx * dx + dz * dz
      if (square > far * far) continue
      // Only the boots or the visitor can flatten the tips. Lower levels
      // widen the remaining ribbons slightly to maintain coverage.
      const underfoot =
        square < 2 || (Math.abs(x - site.origin[0]) < 10 && Math.abs(z - site.origin[2]) < 4.25)
      const extra = scale * ((underfoot ? 0.092 : 0) + (1 - quality) * 0.054)
      const test = extra ? this.grassBound.copy(bounds).expandByScalar(extra) : bounds
      if (!this.view.intersectsBox(test)) continue
      const d = Math.sqrt(square)
      const a = smooth(fine, fine + 0.95, d),
        b = smooth(medium, medium + 1.5, d)
      if (a < 1) this.put(kind, x, z, 1 - a)
      if (a > 0 && b < 1) this.put(4 + kind, x, z, a * (1 - b))
      if (b > 0) this.put(8 + kind, x, z, b * (1 - smooth(far - 4, far, d)))
    }
    for (const g of this.grass) {
      g.mesh.visible = g.mesh.geometry.instanceCount > 0
      if (g.mesh.visible) {
        g.attr.clearUpdateRanges()
        g.attr.addUpdateRange(0, g.mesh.geometry.instanceCount * 3)
        g.attr.needsUpdate = true
      }
    }
  }
  private put(index: number, x: number, z: number, fade: number) {
    const batch = this.grass[index]
    batch.attr.setXYZ(batch.mesh.geometry.instanceCount++, x, z, fade)
  }
}
