// Export a reusable pair of rigged GLBs for animation work. The footage
// and gameplay do not depend on these files. Capture the default approach
// at a fixed 60 Hz from the actual contact planner and skeleton solver.
import { NodeIO } from '@gltf-transform/core'
import { ALL_EXTENSIONS } from '@gltf-transform/extensions'
import { editable } from './editable.mjs'
import { dedup } from '@gltf-transform/functions'
import { MeshoptDecoder } from 'meshoptimizer/decoder'
import { validateBytes } from 'gltf-validator'
import sharp from 'sharp'
import { fileURLToPath } from 'node:url'
import { resolve } from 'node:path'
import { mkdirSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { browser, page, url } from './chrome.mjs'

const web = fileURLToPath(new URL('../', import.meta.url))
const output = resolve(process.argv[2] || web + '../art/encounter/motion')
const fps = 60
async function record() {
  const b = await browser()
  try {
    const p = await page(b, 1440, 900)
    await p.goto(url + '?qa&record&tour')
    await p.waitForSelector('body[data-settled=true]', { timeout: 60000 })
    return await p.evaluate((fps) => {
      const lab = window.grove,
        { walk, encounter } = lab
      lab.tick(31 * 120)
      for (let i = 0; walk.time < 0 && i < 600; i++) lab.tick(1)
      if (walk.time !== 0) throw Error('Camera missed the arrival volume')
      const localEye = lab.camera.position.clone()
      const capture = encounter.cast.map((actor) => {
        const props = [],
          objects = new Map(),
          channels = {}
        const bind = (obj, parent) => {
          // Fine loose strands expand in the viewer's vertex shader. Their
          // centerlines have no static surface. The modeled hair remains.
          if (obj.name === 'Loose strands' || obj.name === 'Landing') return
          const id = 'prop-' + props.length
          const prop = {
            id,
            parent,
            name: obj.name || id,
            translation: obj.position.toArray(),
            rotation: obj.quaternion.toArray(),
            scale: obj.scale.toArray(),
          }
          objects.set(id, obj)
          props.push(prop)
          if (obj.isMesh) {
            const g = obj.geometry,
              m = obj.material
            const src = m.map?.image?.src || ''
            const data = (a) => Array.from(a.array)
            prop.mesh = {
              position: data(g.attributes.position),
              normal: data(g.attributes.normal),
              uv: data(g.attributes.uv),
              indices: g.index ? data(g.index) : null,
              material: {
                name: obj.name,
                color: m.color?.toArray() ?? [0.95, 0.32, 0.54],
                opacity: m.color ? m.opacity : 0.32,
                roughness: m.roughness ?? 0.12,
                metalness: m.metalness ?? 0.08,
                map: src.split('/').pop(),
              },
            }
          }
          for (const child of obj.children) bind(child, id)
        }
        actor.update(walk.tracks[actor.side < 0 ? 0 : 1].sample(0), 0, walk.now, localEye)
        for (const [name, bone] of Object.entries(actor.bones)) {
          objects.set(name, bone)
          for (const child of bone.children) if (!child.isBone) bind(child, name)
        }
        return { name: actor.root.name, props, objects, channels }
      })
      const take = (dst, obj, root, hips) => {
        // Apply the shell-relative root motion to the hips. A skinned mesh
        // node must remain at scene root for interoperable glTF playback.
        const t = obj.position.clone(),
          q = obj.quaternion.clone()
        if (hips) {
          t.applyQuaternion(root.quaternion).add(root.position)
          q.premultiply(root.quaternion)
        }
        const v = q.toArray(),
          a = dst.rotation
        // Choose a consistent hemisphere through the 180-degree boundary.
        if (a.length && v.reduce((dot, u, i) => dot + u * a[a.length - 4 + i], 0) < 0)
          for (let i = 0; i < 4; i++) v[i] *= -1
        a.push(...v)
        dst.translation.push(...t.toArray())
        dst.scale.push(...obj.scale.toArray())
      }
      const count = fps * 15 + 1
      for (let frame = 0; frame < count; frame++) {
        if (frame) lab.tick(120 / fps, frame > fps * 12.5 ? { forward: 1 } : {})
        encounter.root.worldToLocal(localEye.fromArray(walk.eye))
        for (const [i, actor] of encounter.cast.entries()) {
          actor.update(walk.tracks[i].sample(walk.time), walk.time, walk.now, localEye)
          const a = capture[i]
          for (const [id, obj] of a.objects) {
            take(
              (a.channels[id] ??= { translation: [], rotation: [], scale: [] }),
              obj,
              actor.root,
              id === 'Hips',
            )
          }
        }
      }
      if (walk.entries !== 1 || !walk.aisle.fired) throw Error('Missing a volume crossing')
      return capture.map(({ objects, ...body }, i) => ({
        ...body,
        joints: Object.keys(encounter.cast[i].bones).length,
        stopAt: walk.tracks[i].stopAt,
      }))
    }, fps)
  } finally {
    await b.close()
  }
}
await MeshoptDecoder.ready
const io = new NodeIO()
  .registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({ 'meshopt.decoder': MeshoptDecoder })
async function actor(model) {
  const { name, props, channels } = model
  const doc = await io.read(web + 'public/stop/' + name + '.glb'),
    root = doc.getRoot()
  await editable(doc)
  const buf = root.listBuffers()[0]
  const joints = root.listSkins()[0].listJoints()
  assert.equal(joints.length, model.joints)
  const nodes = new Map(joints.map((j) => [j.getName(), j]))
  const acc = (name, type, data) => doc.createAccessor(name, buf).setType(type).setArray(data)
  const floats = (type, a) => acc('', type, new Float32Array(a))
  const textures = new Map()
  for (const prop of props) {
    const node = doc
      .createNode(prop.name)
      .setTranslation(prop.translation)
      .setRotation(prop.rotation)
      .setScale(prop.scale)
    nodes.get(prop.parent).addChild(node)
    nodes.set(prop.id, node)
    if (!prop.mesh) continue
    const { position, normal, uv, indices, material: m } = prop.mesh
    const mat = doc
      .createMaterial(prop.name)
      .setBaseColorFactor([...m.color.map((x) => Math.min(1, x)), m.opacity])
      .setRoughnessFactor(m.roughness)
      .setMetallicFactor(m.metalness)
      .setDoubleSided(true)
    if (m.opacity < 1) mat.setAlphaMode('BLEND')
    if (/^(oak|brass|silk)\.webp$/.test(m.map)) {
      if (!textures.has(m.map))
        textures.set(
          m.map,
          doc
            .createTexture(m.map)
            .setImage(
              await sharp(web + 'public/stop/' + m.map)
                .png()
                .toBuffer(),
            )
            .setMimeType('image/png'),
        )
      mat.setBaseColorTexture(textures.get(m.map))
    }
    const prim = doc
      .createPrimitive()
      .setMaterial(mat)
      .setAttribute('POSITION', floats('VEC3', position))
      .setAttribute('NORMAL', floats('VEC3', normal))
    if (m.map) prim.setAttribute('TEXCOORD_0', floats('VEC2', uv))
    if (indices) prim.setIndices(acc('', 'SCALAR', new Uint16Array(indices)))
    node.setMesh(doc.createMesh(prop.name).addPrimitive(prim))
  }
  const asset = root.getAsset()
  asset.generator = 'Anemoia / The Last Stop'
  root.setExtras({ space: 'Shell local, Y up, Z forward, metres', fps, stopAt: model.stopAt })
  const clips = [
    ['The Last Stop', 0, 15],
    ['Arrival', 0, 12.5],
    ['Make room', 12.5, 15],
  ]
  for (const [label, from, to] of clips) {
    const n = Math.round((to - from) * fps) + 1,
      start = Math.round(from * fps)
    const input = floats(
      'SCALAR',
      Array.from({ length: n }, (_, i) => i / fps),
    )
    const animation = doc.createAnimation(label)
    for (const [id, anim] of Object.entries(channels)) {
      const node = nodes.get(id)
      assert.ok(node, id)
      for (const [key, all] of Object.entries(anim)) {
        const k = key === 'rotation' ? 4 : 3,
          atBind = {
            translation: node.getTranslation(),
            rotation: node.getRotation(),
            scale: node.getScale(),
          }[key]
        const data = all.slice(start * k, (start + n) * k)
        assert.equal(data.length, k * n)
        assert.ok(data.every(Number.isFinite))
        if (data.every((x, i) => Math.abs(x - atBind[i % k]) < 0.0000001)) continue
        const values = floats(k === 4 ? 'VEC4' : 'VEC3', data)
        const sampler = doc
          .createAnimationSampler()
          .setInput(input)
          .setOutput(values)
          .setInterpolation('LINEAR')
        const channel = doc
          .createAnimationChannel()
          .setSampler(sampler)
          .setTargetNode(node)
          .setTargetPath(key)
        animation.addSampler(sampler).addChannel(channel)
      }
    }
  }
  await doc.transform(dedup())
  const bytes = await io.writeBinary(doc)
  const check = await validateBytes(bytes, { maxIssues: 16 })
  if (check.issues.numErrors || check.issues.numWarnings) console.log(check.issues.messages)
  assert.equal(check.issues.numErrors, 0)
  const checkDoc = await io.readBinary(bytes)
  assert.equal(checkDoc.getRoot().listAnimations().length, 3)
  const path = resolve(output, name + '.glb')
  mkdirSync(output, { recursive: true })
  writeFileSync(path, bytes)
  console.log(
    path,
    Math.round(bytes.length / 1024),
    'KiB',
    joints.length,
    'joints',
    check.issues.numErrors,
    'errors',
    check.issues.numWarnings,
    'warnings',
  )
}
for (const model of await record()) await actor(model)
