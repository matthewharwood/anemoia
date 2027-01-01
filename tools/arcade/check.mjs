// Run with node tools/arcade/check.mjs or add --stage before promoting candidates.
// Both renderers load the same rigid Blender exports. The geometry budgets
// complement the per-renderer frame timings.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const legs = ['ForeL', 'ForeR', 'HindL', 'HindR']
const wings = ['WingL', 'WingR']
const segments = Array.from({ length: 6 }, (_, n) => 'Segment' + (n + 1))
const pivots = [legs, legs, [...wings, 'Tail'], segments, wings, wings, [...legs, 'Crown'], [...legs, 'Tail']]
const root = new URL(
  process.argv.includes('--stage') ? '../../output/anemoia-review/bosses/' : '../../assets/arcade/',
  import.meta.url,
)

function parse(bytes) {
  assert.equal(bytes.toString('ascii', 0, 4), 'glTF', 'GLB header')
  assert.equal(bytes.readUInt32LE(4), 2, 'GLB version')
  assert.equal(bytes.readUInt32LE(8), bytes.length, 'GLB file length')
  assert.equal(bytes.toString('ascii', 16, 20), 'JSON', 'JSON chunk')
  const end = 20 + bytes.readUInt32LE(12)
  const gltf = JSON.parse(bytes.toString('utf8', 20, end))
  assert.equal(bytes.readUInt32LE(end + 4), 0x004e4942, 'BIN chunk')
  const bin = bytes.subarray(end + 8)
  assert.equal(bin.length, bytes.readUInt32LE(end), 'BIN length')
  assert.equal(gltf.buffers.length, 1, 'one embedded buffer')
  assert(!('uri' in gltf.buffers[0]), 'external buffer')
  const size = gltf.buffers[0].byteLength
  assert(size > 0 && bin.length >= size && bin.length - size < 4, 'buffer length')
  for (const image of gltf.images ?? []) {
    assert(!('uri' in image), 'external image')
    assert.equal(image.mimeType, 'image/png', 'expected embedded PNG')
    const view = gltf.bufferViews[image.bufferView]
    const start = view.byteOffset ?? 0
    assert(view.buffer === 0 && start >= 0 && start + view.byteLength <= size, 'image bounds')
    assert.equal(bin.toString('hex', start, start + 8), '89504e470d0a1a0a', 'PNG signature')
    assert.equal(bin.toString('ascii', start + 12, start + 16), 'IHDR')
    for (const offset of [16, 20]) {
      const n = bin.readUInt32BE(start + offset)
      assert(n > 0 && n <= 1024, 'unexpected texture resolution')
    }
  }
  for (const texture of gltf.textures ?? []) {
    assert(gltf.images?.[texture.source], 'texture has no embedded image')
  }
  for (const material of gltf.materials) {
    const pbr = material.pbrMetallicRoughness
    for (const tex of [pbr?.baseColorTexture, pbr?.metallicRoughnessTexture]) {
      if (tex) assert(gltf.textures?.[tex.index], 'invalid texture index')
    }
  }
  assert(!gltf.skins?.length && !gltf.cameras?.length, 'unexpected rig or camera')
  for (const ext of gltf.extensionsUsed ?? []) {
    assert.equal(ext, 'KHR_materials_emissive_strength', 'unexpected extension ' + ext)
  }
  return { gltf, bin: bin.subarray(0, size) }
}

// Blender exports float coordinates, normalized recess colours and unsigned
// indices. Read either interleaved or tightly packed buffer views.
function accessor(gltf, bin, id, type = 'VEC3') {
  const a = gltf.accessors[id]
  assert(a && !a.sparse && a.count > 0 && Number.isInteger(a.count), 'invalid accessor ' + id)
  assert.equal(a.type, type, 'accessor ' + id)
  const index = type === 'SCALAR'
  const color = type === 'VEC4'
  const bytes = { 5121: 1, 5123: 2, 5125: 4, 5126: 4 }[a.componentType]
  assert(bytes, 'component width ' + id)
  if (index) assert(a.componentType !== 5126, 'unsigned indices')
  else if (color) assert(a.normalized && bytes <= 2, 'normalized RGB or RGBA')
  else assert.equal(a.componentType, 5126, 'float coordinates')
  const width = bytes * { VEC2: 2, VEC3: 3, VEC4: 4, SCALAR: 1 }[type]
  const view = gltf.bufferViews[a.bufferView]
  assert.equal(view.buffer, 0, 'embedded geometry')
  const start = view.byteOffset ?? 0
  const offset = a.byteOffset ?? 0
  const stride = view.byteStride ?? width
  assert(start >= 0 && start + view.byteLength <= bin.length, 'buffer view outside BIN')
  assert(offset >= 0 && stride >= width && offset + stride * (a.count - 1) + width <= view.byteLength,
    'accessor outside buffer view ' + id)
  return {
    count: a.count,
    get(i, axis = 0) {
      const at = start + offset + stride * i
      if (index || color) return bin.readUIntLE(at + bytes * axis, bytes)
      return bin.readFloatLE(at + 4 * axis)
    },
  }
}

function inspect(bytes, required) {
  const { gltf, bin } = parse(bytes)
  const { scenes, nodes, meshes, materials } = gltf
  assert.equal(gltf.scene, 0, 'default scene')
  assert.equal(scenes.length, 1, 'one scene')
  assert.equal(scenes[0].nodes.length, 1, 'one root')
  const root = scenes[0].nodes[0]
  assert.equal(nodes[root].name, 'Body', 'root pivot')
  const names = new Set()
  const low = [Infinity, Infinity, Infinity]
  const high = [-Infinity, -Infinity, -Infinity]
  let triangles = 0
  let draws = 0

  function visit(id, parent) {
    const node = nodes[id]
    assert(node.name && !names.has(node.name), 'missing or repeated pivot ' + node.name)
    names.add(node.name)
    assert(!node.matrix && !node.scale && !node.rotation, 'expected bind pose for ' + node.name)
    const shift = parent.map((x, j) => x + (node.translation?.[j] ?? 0))
    const mesh = meshes[node.mesh]
    assert(mesh?.primitives.length, 'missing geometry at ' + node.name)
    for (const prim of mesh.primitives) {
      assert(materials[prim.material], 'missing material at ' + node.name)
      assert.equal(prim.mode ?? 4, 4, 'expected triangles')
      const pos = accessor(gltf, bin, prim.attributes.POSITION)
      const norm = accessor(gltf, bin, prim.attributes.NORMAL)
      const indices = accessor(gltf, bin, prim.indices, 'SCALAR')
      if (gltf.textures?.length) {
        const uv = accessor(gltf, bin, prim.attributes.TEXCOORD_0, 'VEC2')
        const color = accessor(gltf, bin, prim.attributes.COLOR_0, 'VEC4')
        assert.equal(pos.count, uv.count, 'UV count')
        assert.equal(pos.count, color.count, 'vertex colour count')
        for (let i = 0; i < uv.count; i++) {
          assert(Number.isFinite(uv.get(i, 0)) && Number.isFinite(uv.get(i, 1)), 'non-finite UV')
        }
      }
      assert.equal(pos.count, norm.count, 'normal count')
      assert.equal(indices.count % 3, 0, 'triangle indices')
      for (let i = 0; i < indices.count; i++) {
        assert(indices.get(i) < pos.count, 'vertex index out of range at ' + node.name)
      }
      for (let i = 0; i < pos.count; i++) {
        for (let axis = 0; axis < 3; axis++) {
          const x = pos.get(i, axis) + shift[axis]
          assert(Number.isFinite(x) && Number.isFinite(norm.get(i, axis)), 'non-finite vertex')
          low[axis] = Math.min(low[axis], x)
          high[axis] = Math.max(high[axis], x)
        }
      }
      triangles += indices.count / 3
      draws++
    }
    for (const child of node.children ?? []) visit(child, shift)
  }

  visit(root, [0, 0, 0])
  assert.equal(names.size, nodes.length, 'unreachable nodes')
  for (const name of ['Head', ...required]) assert(names.has(name), 'missing pivot ' + name)
  const extent = high.map((x, i) => x - low[i])
  assert(extent.every(x => x > 0 && x <= 4), 'invalid dimensions ' + extent)
  assert([0, 2].every(i => Math.abs((low[i] + high[i]) / 2) < 0.001), 'off-centre geometry')
  assert(Math.abs(low[1]) < 0.001 && high[1] <= 2.301, 'origin or height outside arena')
  assert(triangles <= 60000, triangles + ' triangles exceed 60000')
  assert(materials.length <= 10, materials.length + ' materials exceed 10')
  assert(draws <= 55, draws + ' primitives exceed 55')
  return { triangles, draws, materials: materials.length, pivots: names.size,
    metres: extent.map(x => x.toFixed(3)).join(' × ') }
}

const reports = []
for (const [index, required] of pivots.entries()) {
  const file = 'boss' + (index + 1) + '.glb'
  try {
    const bytes = readFileSync(new URL(file, root))
    reports.push({ file, ...inspect(bytes, required) })
  } catch (error) {
    console.error(file + ' — ' + (error.code === 'ENOENT' ? 'missing' : error.message))
    process.exitCode = 1
  }
}
console.table(reports)
console.log(reports.length + ' of ' + pivots.length + ' boss assets passed')
