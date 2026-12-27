// Export the opening as thin shutter bands in the standalone Bevy
// edition. The browser evaluates the same test continuously on the GPU.
// The permanent hull owns every face outside the sill and iris.
import { prune } from '@gltf-transform/functions'
const clamp = (t) => Math.max(0, Math.min(1, t))
const smooth = (a, b, t) => {
  let v = clamp((t - a) / (b - a))
  return v * v * (3 - 2 * v)
}
export async function bands(doc, site) {
  const root = doc.getRoot(),
    buf = root.listBuffers()[0]
  const node = root.listNodes().find((n) => n.getName() === 'LastStop')
  const body = node.getMesh().listPrimitives()[0],
    material = body.getMaterial()
  const indices = body.getIndices().getArray()
  const verts = body.getAttribute('POSITION').getArray()
  const { shell, beats, width } = site
  const step = 1 / 30,
    planes = new Map()
  function peel(x, y, z) {
    if (z <= 0.86 || Math.abs(x) > shell.radius + 0.1 || y > shell.centerY + shell.radius + 0.1 || y < -0.137)
      return 0
    const q = y - shell.centerY,
      d = Math.hypot(x, q),
      a = Math.atan2(q, x)
    if (d > shell.radius && (Math.abs(x) > 0.922 || y > 0.749 || y < -0.116)) return 0
    for (let i = 1; i <= 65; i++) {
      const t = step * i,
        open = smooth(beats.spark, beats.open, t),
        retract = smooth(1.54, 2.101, t)
      const organic =
        Math.sin(a * 9 + 2.3 * t) * 0.032 +
        Math.sin(a * 17 - t * 2.5) * 0.023 +
        Math.sin(35 * a + t * 3.9) * 0.012
      const iris = d - shell.radius * open - organic * 4 * open * (1 - open)
      const hem = 0.744 - retract * 0.86 + 0.033 * Math.sin(x * 21 + t * 4) * (1 - retract)
      const threshold = Math.max(Math.abs(x) - 0.922 * Math.sqrt(retract), y - 0.749, hem - y)
      if (Math.min(iris, threshold + 0.18 * (1 - retract)) < 0) return i
    }
    return 0
  }
  for (let j = 0; j < indices.length; j += 3) {
    const tri = [indices[j], indices[j + 1], indices[j + 2]]
    const v = (i) => (width * (verts[tri[0] * 3 + i] + verts[tri[1] * 3 + i] + verts[tri[2] * 3 + i])) / 3
    const slice = peel(v(0), v(1) - 0.06, v(2))
    if (!planes.has(slice)) planes.set(slice, [])
    planes.get(slice).push(...tri)
  }
  const original = node.getMesh()
  node.setMesh(null)
  let count = 0
  for (const [index, part] of planes) {
    const name = index ? 'Membrane ' + index : 'Living hull'
    const p = doc.createPrimitive().setMaterial(material)
    const ids = Array.from(new Set(part))
    const lookup = new Map(ids.map((id, i) => [id, i]))
    const a = doc.createAccessor('', buf).setType('SCALAR')
    const Ix = ids.length > 65530 ? Uint32Array : Uint16Array
    p.setIndices(a.setArray(Ix.from(part, (k) => lookup.get(k))))
    for (const semantic of body.listSemantics()) {
      const l = body.getAttribute(semantic),
        data = l.getArray(),
        size = l.getElementSize()
      const tmp = new data.constructor(size * ids.length)
      for (const [i, key] of ids.entries()) tmp.set(data.subarray(size * key, size * key + size), i * size)
      p.setAttribute(
        semantic,
        doc.createAccessor('', buf).setType(l.getType()).setNormalized(l.getNormalized()).setArray(tmp),
      )
    }
    node.addChild(doc.createNode(name).setMesh(doc.createMesh(name).addPrimitive(p)))
    count += part.length
  }
  if (count !== indices.length || planes.size < 20 || planes.get(0).length < 0.68 * count)
    throw Error('Invalid hull split')
  original.dispose()
  await doc.transform(prune({ keepLeaves: true }))
  console.log(
    'Hull stays',
    planes.get(0).length / 3,
    'of',
    count / 3,
    'triangles,',
    planes.size - 1,
    'aperture rings.',
  )
}
