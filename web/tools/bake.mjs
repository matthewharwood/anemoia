// Read Bevy's source meshes and fields. Bound the error of secondary plants in metres.
// This is offline. Launching the browser version requires no Cargo or Blender.
import {
  readFileSync as read,
  writeFileSync as write,
  readdirSync as list,
  mkdirSync,
  globSync,
  copyFileSync,
} from 'node:fs'
import { gzipSync, zstdDecompressSync } from 'node:zlib'
import { resolve } from 'node:path'
import { homedir } from 'node:os'
import { fileURLToPath } from 'node:url'
import { NodeIO } from '@gltf-transform/core'
import { MeshoptEncoder as enc } from 'meshoptimizer/encoder'
import { MeshoptSimplifier as simp } from 'meshoptimizer/simplifier'
import sharp from 'sharp'

const root = fileURLToPath(new URL('../../', import.meta.url))
const src = resolve(process.argv[2] || root + 'target/web-bake')
const out = root + 'web/public/grove/'
const game = root + 'assets/'
const readJSON = (path) => JSON.parse(read(path, 'utf8'))
mkdirSync(out, { recursive: true })
await Promise.all([enc.ready, simp.ready])
const io = new NodeIO()

// Byte ranges in a single gzipped file avoid hundreds of tiny HTTP requests.
function pack(name, meta, files) {
  let offset = 0
  meta.files = {}
  const contents = []
  for (const [key, data] of files) {
    meta.files[key] = [offset, data.byteLength]
    contents.push(data)
    offset += data.byteLength
  }
  const header = Buffer.from(JSON.stringify(meta))
  const count = Buffer.alloc(4)
  count.writeUInt32LE(header.length)
  const packed = gzipSync(Buffer.concat([count, header, ...contents]), { level: 9 })
  write(out + name + '.bin', packed)
  console.log(name, files.size, 'entries,', Math.round(packed.length / 1024), 'KiB')
}

// Each attribute uses its own min and max, including HDR dew and negative UVs.
const files = new Map(),
  meshes = {}
function mesh(name, indices, channels) {
  const [remap, n] = enc.reorderMesh(indices, true, false)
  const data = new Uint16Array(12 * n)
  const min = [],
    extent = []
  let lane = 0
  for (const [values, k] of channels) {
    for (let j = 0; j < k; j++) {
      let lo = Infinity,
        hi = -Infinity
      for (let i = j; i < values.length; i += k) {
        lo = Math.min(lo, values[i])
        hi = Math.max(hi, values[i])
      }
      if (!Number.isFinite(lo + hi)) throw new Error('Non-finite ' + name)
      // Positions retain 16 bits. Spare low bits in the other streams are
      // below the useful precision of the normal, colour and vein maps.
      const bits = lane < 3 ? 16 : lane < 6 ? 10 : lane < 8 ? 14 : 12
      const delta = (hi - lo) / ((1 << bits) - 1)
      for (let i = 0; i < remap.length; i++) {
        if (remap[i] < n) data[remap[i] * 12 + lane] = Math.round((values[i * k + j] - lo) / (delta || 1))
      }
      min.push(lo)
      extent.push(delta)
      lane++
    }
  }
  meshes[name] = { n, ni: indices.length, min, extent }
  files.set(name + '.v', enc.encodeVertexBuffer(new Uint8Array(data.buffer), n, 24))
  files.set(
    name + '.i',
    enc.encodeIndexBuffer(
      new Uint8Array(indices.buffer, indices.byteOffset, indices.byteLength),
      indices.length,
      4,
    ),
  )
}
const layout = readJSON(game + 'cards/grove.json')
for (const variant of new Set([...Object.values(layout.variants), 'cedar', 'bough', 'distant', 'islet'])) {
  for (const part of ['wood', 'leaves']) {
    const name = variant + '_' + part
    const primitive = (await io.read(game + 'trees/' + name + '.glb'))
      .getRoot()
      .listMeshes()[0]
      .listPrimitives()[0]
    const attrs = ['POSITION', 'NORMAL', 'TEXCOORD_0', 'COLOR_0'].map((s) => {
      const attr = primitive.getAttribute(s)
      const a = attr.getArray()
      const field = attr.getNormalized()
        ? Float32Array.from(a, (v) => v / (a instanceof Uint16Array ? 65535 : 255))
        : a
      return [field, attr.getElementSize()]
    })
    const idx = Uint32Array.from(primitive.getIndices().getArray())
    if (part === 'wood' && idx.length > 8000) {
      const [lod] = simp.simplify(idx, attrs[0][0], 3, Math.floor((idx.length * 0.23) / 3) * 3, 0.011, [
        'Permissive',
      ])
      mesh(name + '-far', lod, attrs)
    }
    mesh(name, idx, attrs)
  }
}
for (const file of list(src)
  .filter((f) => f.endsWith('.mesh'))
  .sort()) {
  const b = read(src + '/' + file),
    name = file.slice(0, -5)
  const vertices = b.readUInt32LE(0),
    indices = b.readUInt32LE(4)
  let offset = b.byteOffset + 8
  const attrs = [3, 3, 2, 4].map((k) => {
    const a = new Float32Array(b.buffer, offset, k * vertices)
    offset += a.byteLength
    return [a, k]
  })
  let triangles = new Uint32Array(b.buffer, offset, indices)
  // Never touch the frond the visitor brushes. On the surrounding leaves use
  // object-space error bounds, and never prune small separate droplets.
  const bound = name.startsWith('fern-1-')
    ? 0.0011
    : name.startsWith('rosette-')
      ? name.endsWith('-0')
        ? 0.0011
        : 0.0031
      : name.startsWith('sorrel')
        ? 0.0016
        : 0
  if (bound) {
    const [smaller, error] = simp.simplify(
      triangles,
      attrs[0][0],
      3,
      Math.floor((indices * 0.24) / 3) * 3,
      bound,
      ['ErrorAbsolute'],
    )
    if (error > bound + 0.00001) throw Error('Simplification exceeded tolerance for ' + name)
    triangles = smaller
  }
  mesh(name, triangles, attrs)
}
const [card, ferns, sprigs] = ['card', 'ferns', 'sprigs'].map((n) => readJSON(src + '/' + n + '.json'))
pack('plants', { meshes, layout, card, ferns, sprigs }, files)

const fields = new Map()
for (const name of ['lamina', 'transmission', 'leaf', 'terrain', 'beams', 'grade']) {
  fields.set(name, read(src + '/' + name + '.rgba'))
}
fields.set('air', read(game + 'cards/air.bin'))
fields.set('bounce', read(game + 'textures/bounce.bin'))
// Bevy uses the E5B9G9R9 shared exponent encoding. Expand to linear 8-bit texture channels.
const path = globSync(
  (process.env.CARGO_HOME || homedir() + '/.cargo') +
    '/registry/src/*/bevy_core_pipeline-0.20.1/src/tonemapping/luts/tony_mc_mapface.ktx2',
)[0]
const ktx = read(path)
if (ktx.readUInt32LE(12) !== 123 || ktx.readUInt32LE(20) !== 48 || ktx.readUInt32LE(44) !== 2)
  throw new Error('Unexpected Bevy LUT encoding')
const start = Number(ktx.readBigUInt64LE(80))
const table = zstdDecompressSync(ktx.subarray(start, start + Number(ktx.readBigUInt64LE(88))))
const rgb = Buffer.alloc(48 ** 3 * 4)
for (let j = 0; j < table.length; j += 4) {
  const sample = table.readUInt32LE(j)
  const scale = 255 * 2 ** ((sample >>> 27) - 24)
  for (let c = 0; c < 3; c++) rgb[j + c] = Math.min(255, Math.round(((sample >>> (c * 9)) & 511) * scale))
  rgb[j + 3] = 255
}
fields.set('tony', rgb)
for (const [key, raw] of fields) {
  const planar = Buffer.alloc(raw.length)
  for (let i = 0; i < raw.length; i++)
    planar[(i % 4) * (raw.length / 4) + (i >> 2)] = raw[i] - (raw[i - 4] ?? 0)
  fields.set(key, planar)
}
pack('fields', { predictor: 'planar-delta' }, fields)
for (const name of ['moss', 'bark']) {
  await sharp(game + 'textures/' + name + '.png')
    .webp({ quality: 95, effort: 5 })
    .toFile(out + name + '.webp')
}
for (const name of [
  'bird',
  'canopy',
  'leaves',
  'drop',
  'step0',
  'step1',
  'step2',
  'step3',
  'fern',
  'height',
]) {
  copyFileSync(game + 'sounds/' + name + '.ogg', out + name + '.ogg')
}
