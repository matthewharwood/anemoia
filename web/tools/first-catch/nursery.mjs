// Make editable fern and clover prototypes straight from the Grove's asset
// archive. Geometry is shared between instances in the Blender rehearsal.
import { Document, NodeIO } from '@gltf-transform/core'
import { MeshoptDecoder } from 'meshoptimizer/decoder'
import { gunzipSync } from 'node:zlib'
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
const root = fileURLToPath(new URL('../../../', import.meta.url))
const dir = root + 'tmp/first-catch/animated/'
mkdirSync(dir, { recursive: true })
const raw = gunzipSync(readFileSync(root + 'web/public/grove/plants.bin'))
const off = 4 + raw.readUInt32LE(0)
const manifest = JSON.parse(raw.subarray(4, off))
const { ferns, sprigs } = manifest
if (manifest.predictor) throw Error('Unexpected predictor on vertex data')
const bytes = (key) => {
  const [a, n] = manifest.files[key]
  return raw.subarray(off + a, off + a + n)
}
writeFileSync(dir + 'forest.json', JSON.stringify({ ferns, sprigs }))
await MeshoptDecoder.ready
const doc = new Document(),
  buf = doc.createBuffer(),
  scene = doc.createScene()
const accessor = (type, v) => doc.createAccessor().setType(type).setArray(v).setBuffer(buf)
for (const [name, { n, ni, min, extent }] of Object.entries(manifest.meshes)) {
  if (!/^(?:fern-[01]-(?:tissue|water)|rosette-\d-1|sorrel-\d(?:-0)?)$/.test(name)) continue
  const packed = new Uint8Array(n * 24)
  MeshoptDecoder.decodeVertexBuffer(packed, n, 24, bytes(name + '.v'))
  const index = n > 65535 ? new Uint32Array(ni) : new Uint16Array(ni)
  MeshoptDecoder.decodeIndexBuffer(
    new Uint8Array(index.buffer),
    ni,
    index.BYTES_PER_ELEMENT,
    bytes(name + '.i'),
  )
  const w = new Uint16Array(packed.buffer),
    p = new Float32Array(n * 3)
  for (let i = 0; i < n; i++) for (let j = 0; j < 3; j++) p[3 * i + j] = min[j] + w[i * 12 + j] * extent[j]
  const primitive = doc
    .createPrimitive()
    .setIndices(accessor('SCALAR', index))
    .setAttribute('POSITION', accessor('VEC3', p))
  scene.addChild(doc.createNode(name).setMesh(doc.createMesh(name).addPrimitive(primitive)))
}
await new NodeIO().write(dir + 'Plants.glb', doc)
console.log(
  'Plants',
  scene.listChildren().map((x) => x.getName()),
)
