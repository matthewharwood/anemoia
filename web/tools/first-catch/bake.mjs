// The editable and native editions use the same armatures, set, metre
// scale and 30 Hz pose samples. This exporter captures transforms and
// lighting cues only. It has no framebuffer or video source.
import { bands } from './shell.mjs'
import { browser, url, out } from '../chrome.mjs'
import { NodeIO } from '@gltf-transform/core'
import { prune, dedup } from '@gltf-transform/functions'
import { ALL_EXTENSIONS } from '@gltf-transform/extensions'
import assert from 'node:assert/strict'
import { fileURLToPath } from 'node:url'
import { writeFileSync, readFileSync, existsSync, mkdirSync } from 'node:fs'
import { validateBytes } from 'gltf-validator'
import { gunzipSync } from 'node:zlib'
import sharp from 'sharp'
const root = fileURLToPath(new URL('../../../', import.meta.url))
const dst = root + 'assets/encounters/first-catch/'
mkdirSync(dst, { recursive: true })
const read = (p) => JSON.parse(readFileSync(p))
for (const n of ['Venn-face', 'Nella-face', 'linen', 'pores', 'grain']) {
  await sharp(root + 'web/public/stop/' + n + '.webp')
    .png()
    .toFile(dst + n + '.png')
}
if (process.env.DETAIL_ONLY) process.exit(0)
const actors = root + 'art/encounter/motion/'
const stage = out + 'stage/'
if (!existsSync(stage + 'Carriage.glb')) throw Error('Run STAGE_ONLY=1 node tools/export-stage.mjs first.')
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
async function standard(name, src) {
  const doc = await io.read(src)
  const model = doc.getRoot()
  if (name === 'Carriage') await bands(doc, read(root + 'assets/encounters/grove.json'))
  for (const clip of model.listAnimations()) clip.dispose()
  // Preserve dequantised joint space and UVs. Remove the previous
  // passage take and its accessors before binding the complete lesson.
  await doc.transform(prune({ keepLeaves: true }), dedup())
  for (const mat of model.listMaterials()) {
    const map = mat.getBaseColorTexture()
    if (!map) continue
    const factor = mat.getBaseColorFactor()
    mat.setBaseColorFactor(factor.map((v) => Math.min(1, v)))
  }
  for (const tex of model.listTextures()) {
    const bytes = tex.getImage(),
      im = sharp(bytes)
    const meta = await im.metadata()
    const limit = meta.hasAlpha ? 2048 : 3072
    if (Math.max(meta.width, meta.height) > limit || tex.getMimeType() !== 'image/png') {
      const img = im.resize(limit, limit, { fit: 'inside', withoutEnlargement: true })
      tex.setImage(await img.png({ compressionLevel: 6 }).toBuffer()).setMimeType('image/png')
    }
  }
  model.getAsset().generator = 'Anemoia / First Catch'
  const buf = await io.writeBinary(doc)
  const result = await validateBytes(buf, { maxIssues: 20 })
  if (result.issues.numErrors) throw Error(JSON.stringify(result.issues.messages.slice(0, 3)))
  writeFileSync(dst + name + '.glb', buf)
  console.log(name, buf.length, model.listNodes().length, 'nodes')
}
const fps = 30,
  seconds = 94,
  frames = fps * seconds + 1
const getNodes = (f) => {
  const b = readFileSync(f)
  return JSON.parse(b.subarray(20, 20 + b.readUInt32LE(12))).nodes
}
const setNodes = getNodes(stage + 'Carriage.glb').map((n) => n.name)
const ids = read(stage + 'take.json').props
const setKeys = ids.map((i) => setNodes.find((n) => n.startsWith('Set ' + i + ' · ')))
const castKeys = ['Venn', 'Nella'].map((actor) => getNodes(actors + actor + '.glb').map((n) => n.name))
async function capture() {
  const b = await browser()
  try {
    const p = await b.newPage({ viewport: { width: 1440, height: 900 } })
    await p.goto(url + '?record&tour&qa')
    await p.waitForSelector('body[data-settled=true]', { timeout: 45000 })
    return await p.evaluate(
      async ({ fps, frames, setKeys, castKeys }) => {
        const lab = window.grove,
          { objects: obj, encounter: enc, camera: cam, walk: w, lesson } = lab
        const { cast, cabin, moth } = enc
        const v = cam.position.clone(),
          q = cam.quaternion.clone(),
          s = cam.scale.clone()
        const channels = []
        const track = (id, key, node, kind = 'bone') => {
          if (!key || !node) throw Error('Missing ' + id + ' ' + key)
          if (channels.some((c) => c.id === id && c.key === key)) throw Error('Duplicate ' + id + ' ' + key)
          channels.push({ id, key, node, kind, values: new Float32Array(frames * 11) })
        }
        const main = (id, obj) => track(id, '@', obj, 'world')
        const bones = (id, table) => Object.entries(table).forEach(([key, b]) => track(id, key, b))
        main('Eye', cam)
        main('Cabin', enc.root)
        track('Cabin', 'Set 0 · The Last Stop', cabin.group)
        ;[cabin.trim, cabin.hand, cabin.sill, ...cabin.stairs].forEach((el, i) =>
          track('Cabin', setKeys[i], el),
        )
        for (const [i, a] of cast.entries()) {
          const id = a.root.name
          main(id, a.root)
          bones(id, a.bones)
          let j = 0
          const add = (o) => {
            if (o.name === 'Loose strands' || o.name === 'Landing') return
            const key = castKeys[i][1 + Object.keys(a.bones).length + j++]
            if (key && castKeys[i].filter((n) => n === key).length === 1) track(id, key, o)
            for (const c of o.children) add(c)
          }
          for (const bone of Object.values(a.bones))
            for (const child of bone.children) if (!child.isBone) add(child)
        }
        main('Walker', obj.legs.root)
        bones('Walker', obj.legs.b)
        for (const [id, hand] of [
          ['Left', obj.left],
          ['Right', obj.right],
        ]) {
          main(id, hand.root)
          bones(id, hand.bones)
        }
        main('Rose', obj.rose)
        main('Mint', obj.mint)
        main('Copper', moth.root)
        for (const key of ['ForeL', 'ForeR', 'HindL', 'HindR'])
          track('Copper', key, moth.root.getObjectByName(key))
        const segments = [],
          clipStarts = {}
        let gate = -1
        for (let i = 0; i < frames; i++) {
          if (i) lab.tick(120 / fps)
          lab.pose()
          lab.scene.updateMatrixWorld()
          cam.updateMatrixWorld()
          if (w.time >= 0 && gate < 0) gate = w.now - w.time
          if (!(lesson.stage in clipStarts)) clipStarts[lesson.stage] = w.now
          for (const c of channels) {
            const o = c.node,
              d = c.values,
              k = i * 11
            if (c.kind === 'world') {
              o.matrixWorld.decompose(v, q, s)
              if (c.id === 'Left') s.x = -1
              if (c.id === 'Eye') s.set(w.focus, w.aperture, (cam.getEffectiveFOV() * Math.PI) / 180)
            } else {
              v.copy(o.position)
              q.copy(o.quaternion)
              s.copy(o.scale)
            }
            v.toArray(d, k)
            if (i > 0 && q.x * d[k - 8] + q.y * d[k - 7] + q.z * d[k - 6] + q.w * d[k - 5] < 0)
              q.set(-q.x, -q.y, -q.z, -q.w)
            q.toArray(d, k + 3)
            s.toArray(d, k + 7)
            d[k + 10] = Number(o.visible)
          }
        }
        if (lesson.stage !== 'complete') throw Error('Incomplete take')
        let first = 0
        const tracks = channels.map(({ id, key, values }) => {
          // Hold constant leading/trailing poses instead of storing duplicates.
          const same = (i, j) => {
            for (let k = 0; k < 11; k++)
              if (Math.abs(values[11 * i + k] - values[11 * j + k]) > 1e-6) return false
            return true
          }
          let a = 0,
            z = frames - 1
          while (a < z && same(0, a + 1)) a++
          while (z > a && same(frames - 1, z - 1)) z--
          const part = values.subarray(a * 11, (z + 1) * 11)
          const result = { id, key, first, start: a, last: z }
          first += part.length
          segments.push(part)
          return result
        })
        const compress = async (arr) => {
          const raw = await new Response(
            new Blob(arr).stream().pipeThrough(new CompressionStream('gzip')),
          ).arrayBuffer()
          let s = ''
          const bytes = new Uint8Array(raw)
          for (let i = 0; i < bytes.length; i += 16384)
            s += String.fromCharCode(...bytes.subarray(i, i + 16384))
          return btoa(s)
        }
        const cues = lab.events.filter(
          (e) => e.name.startsWith('line') || ['wing', 'chime', 'rim', 'fold', 'catch'].includes(e.name),
        )
        return {
          header: { fps, frames, tracks, gate, clipStarts, cues, record: lesson.record },
          motion: await compress(segments),
          soil: await compress([w.land.rgba]),
        }
      },
      { fps, frames, setKeys, castKeys },
    )
  } finally {
    await b.close()
  }
}
const result = await capture()
const motion = gunzipSync(Buffer.from(result.motion, 'base64'))
const soil = gunzipSync(Buffer.from(result.soil, 'base64'))
assert.equal(soil.length, 925 * 925 * 4)
for (const track of result.header.tracks)
  assert.ok(track.first + (track.last - track.start + 1) * 11 <= motion.length / 4)
writeFileSync(dst + 'Grove.rgba', soil)
writeFileSync(dst + 'FirstCatch.bin', motion)
writeFileSync(dst + 'FirstCatch.json', JSON.stringify(result.header, null, 1))
console.log('Baked', frames, 'samples on', result.header.tracks.length, 'channels,', motion.length, 'bytes')
if (!process.env.POSES_ONLY) {
  await standard('Carriage', stage + 'Carriage.glb')
  for (const name of ['Venn', 'Nella']) await standard(name, actors + name + '.glb')
}
