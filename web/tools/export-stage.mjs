// Transfer the actual browser-built set and its cue sheet to Blender.
// Only staging data lives in playtest. The browser never loads a .blend.
import { NodeIO } from '@gltf-transform/core'
import { ALL_EXTENSIONS } from '@gltf-transform/extensions'
import { editable } from './editable.mjs'
import { dedup, weld } from '@gltf-transform/functions'
import { MeshoptDecoder } from 'meshoptimizer/decoder'
import { validateBytes } from 'gltf-validator'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { existsSync, writeFileSync, mkdirSync } from 'node:fs'
import { resolve } from 'node:path'
import assert from 'node:assert/strict'
import sharp from 'sharp'
import { browser, page, out, url } from './chrome.mjs'
const web = fileURLToPath(new URL('../', import.meta.url))
const folder = out + 'stage/'
const destination = resolve(process.argv[2] || web + '../art/encounter/motion/LastStop.blend')
const fps = 60
mkdirSync(folder, { recursive: true })

async function sample() {
  const b = await browser()
  try {
    const p = await page(b, 1440, 900)
    await p.goto(url + '?qa&record&tour')
    await p.waitForSelector('body[data-settled=true]', { timeout: 60000 })
    return await p.evaluate((fps) => {
      const g = window.grove,
        { walk, encounter, camera } = g
      const { cabin, shell, root } = encounter
      g.tick(31 * 120)
      for (let i = 0; walk.time < 0 && i < 600; i++) g.tick(1)
      if (walk.time !== 0) throw Error('Arrival outside the gate')
      g.draw()
      const frame = root.matrixWorld.clone().invert()
      cabin.update(4, walk.now, 1080)
      const transforms = (o) => ({ t: o.position.toArray(), q: o.quaternion.toArray(), s: o.scale.toArray() })
      const channel = (o) => [
        ...o.position.toArray(),
        ...o.quaternion.toArray(),
        ...o.scale.toArray(),
        +o.visible,
      ]
      const buffers = (a) => {
        const view = new Uint8Array(a.buffer, a.byteOffset, a.byteLength)
        let s = ''
        for (let i = 0; i < view.length; i += 8192) s += String.fromCharCode(...view.subarray(i, i + 8192))
        return btoa(s)
      }
      const nodes = [],
        map = new Map()
      const add = (o, parent) => {
        if (!o.isGroup && !o.isMesh) return
        const id = nodes.length
        const node = { id, name: o.name || 'Clock support', parent, ...transforms(o) }
        if (o.isMesh) {
          const m = o.material,
            geo = o.geometry
          let src = m.map?.image?.src?.split('/').pop() || ''
          if (src && !/^(brass|velvet|oak|linen|silk|nacre)\.webp$/.test(src))
            throw Error('Run with the served website to preserve the set fabrics')
          const a = geo.attributes
          node.geom = {
            p: buffers(a.position.array),
            n: buffers(a.normal.array),
            u: src ? buffers(a.uv.array) : null,
            i: geo.index ? buffers(new Uint32Array(geo.index.array)) : null,
          }
          node.m = {
            color: m.color?.toArray() || [0.19, 0.042, 0.015],
            roughness: m.roughness ?? 0.14,
            metalness: m.metalness ?? 0.03,
            emit: !!m.isMeshBasicMaterial,
            src,
          }
        }
        map.set(o, id)
        nodes.push(node)
        for (const c of o.children) add(c, id)
      }
      add(cabin.group, null)
      const hull = root.getObjectByName('LastStop')
      // Match the fitted foot and the part seated below grade.
      const snail = { ...transforms(hull), pos: buffers(hull.geometry.getAttribute('position').array) }
      const moving = [cabin.trim, cabin.hand, cabin.sill, ...cabin.stairs]
      const props = moving.map((o) => map.get(o))
      const origin = camera.position.clone()
      const frames = []
      for (let i = 0; i <= fps * 15; i++) {
        if (i) g.tick(120 / fps, i > fps * 12.5 ? { forward: 1 } : {})
        const { now, time: t } = walk
        origin.fromArray(walk.eye).applyMatrix4(frame)
        cabin.update(t, now, 1080)
        shell.update(now, t, origin, 1080)
        const u = shell.skin
        frames.push({
          time: t,
          clock: now,
          eye: origin.toArray(),
          yaw: walk.yaw,
          pitch: walk.pitch,
          focus: walk.focus,
          opening: u.opening.value,
          retract: u.retract.value,
          wake: u.wake.value,
          watch: u.watch.value.toArray(),
          pulse: u.pulse.value,
          props: moving.map(channel),
        })
      }
      // Sample the authored landing. In Blender it is a separate, removable
      // receiver so animators can see how each boot meets the path.
      const ground = { vertices: [], cols: 149, rows: 219 }
      const sample = camera.position.clone()
      for (let row = 0; row < ground.rows; row++)
        for (let col = 0; col < ground.cols; col++) {
          const x = (col - 74) / 14,
            z = (row - 63) / 14
          sample.set(x, 0, z).applyMatrix4(root.matrixWorld)
          const y = g.grove.land.height(sample.x, sample.z) - root.position.y
          ground.vertices.push([x, -z, y])
        }
      return {
        snail,
        nodes,
        ground,
        take: {
          fps,
          props,
          frames,
          meeting: walk.meeting,
          fov: camera.fov,
          markers: walk.tracks.map((x) => ({ stopAt: x.stopAt, steps: [...x.contacts, ...x.sidesteps] })),
        },
      }
    }, fps)
  } finally {
    await b.close()
  }
}

const { snail, nodes, ground, take } = await sample()
await MeshoptDecoder.ready
const io = new NodeIO()
  .registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({ 'meshopt.decoder': MeshoptDecoder })
const doc = await io.read(web + 'public/stop/LastStop.glb')
await editable(doc)
const root = doc.getRoot()
const scene = root.listScenes()[0],
  buf = root.listBuffers()[0],
  hull = root.listNodes().find((n) => n.getName() === 'LastStop')
const typed = (b, T = Float32Array) => new T(Uint8Array.from(Buffer.from(b, 'base64')).buffer)
const acc = (data, type, k = Float32Array) =>
  doc.createAccessor('', buf).setType(type).setArray(typed(data, k))
const position = hull.getMesh().listPrimitives()[0].getAttribute('POSITION')
const pos = typed(snail.pos),
  old = position.getArray()
assert.equal(old.length, pos.length)
for (let i = 0; i < pos.length; i += 3)
  assert.ok(Math.abs(old[i] - pos[i]) < 1e-5 && Math.abs(old[i + 2] - pos[i + 2]) < 1e-5)
position.setArray(pos)
hull.setTranslation(snail.t).setRotation(snail.q).setScale(snail.s)
const mats = new Map(),
  maps = new Map(),
  parts = []
let count = 0
for (const part of nodes) {
  const { id, parent, t, q, s, geom, m } = part
  const name = part.name.split(' · ')[0]
  const node = doc
    .createNode('Set ' + id + ' · ' + name)
    .setTranslation(t)
    .setRotation(q)
    .setScale(s)
  ;(parent === null ? scene : parts[parent]).addChild(node)
  parts.push(node)
  if (!geom) continue
  const { p, n, u, i } = geom
  const prim = doc
    .createPrimitive()
    .setAttribute('POSITION', acc(p, 'VEC3'))
    .setAttribute('NORMAL', acc(n, 'VEC3'))
  if (i) prim.setIndices(acc(i, 'SCALAR', Uint32Array))
  if (u) prim.setAttribute('TEXCOORD_0', acc(u, 'VEC2'))
  const key = JSON.stringify(m)
  if (!mats.has(key)) {
    const color = m.color.map((x) => Math.min(1, x))
    const matName = m.emit ? (m.src ? 'Dawn lace' : 'Opal glow') : m.src?.split('.')[0] || 'Enamel'
    const mat = doc
      .createMaterial(matName)
      .setBaseColorFactor([...color, 1])
      .setDoubleSided(true)
      .setMetallicFactor(m.metalness)
      .setRoughnessFactor(m.roughness)
    if (m.emit) mat.setEmissiveFactor(m.color.map((x) => x / Math.max(...m.color)))
    if (m.src) {
      if (!maps.has(m.src))
        maps.set(
          m.src,
          doc
            .createTexture(m.src)
            .setImage(
              await sharp(web + 'public/stop/' + m.src)
                .png()
                .toBuffer(),
            )
            .setMimeType('image/png'),
        )
      mat.setBaseColorTexture(maps.get(m.src))
    }
    mats.set(key, mat)
  }
  prim.setMaterial(mats.get(key))
  node.setMesh(doc.createMesh(name).addPrimitive(prim))
  count++
}
await doc.transform(weld(), dedup())
const bytes = await io.writeBinary(doc)
const result = await validateBytes(bytes, { maxIssues: 8 })
if (result.issues.numErrors || result.issues.numWarnings) console.log(result.issues.messages)
assert.equal(result.issues.numErrors, 0)
writeFileSync(folder + 'Carriage.glb', bytes)
writeFileSync(folder + 'take.json', JSON.stringify(take))
writeFileSync(folder + 'ground.json', JSON.stringify(ground))
console.log('Staged', count, 'mesh parts,', mats.size, 'finishes,', take.frames.length, 'samples')
const mac = '/Applications/Blender.app/Contents/MacOS/Blender'
const blender = process.env.BLENDER || (existsSync(mac) ? mac : 'blender')
if (!process.env.STAGE_ONLY)
  execFileSync(
    blender,
    ['-b', '--factory-startup', '--python-exit-code', '11', '-P', web + 'tools/stage.py', '--', destination],
    { stdio: 'inherit' },
  )
