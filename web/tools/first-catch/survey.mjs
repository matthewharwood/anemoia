import { NodeIO } from '@gltf-transform/core'
import { fileURLToPath } from 'node:url'
const base = fileURLToPath(new URL('../../../tmp/first-catch/', import.meta.url))
for (const name of process.argv.slice(2)) {
  const doc = await new NodeIO().read(base + name + '.glb')
  const prim = doc.getRoot().listMeshes()[0].listPrimitives()[0],
    pos = prim.getAttribute('POSITION')
  console.log(name, pos.getCount(), pos.getMin([]), pos.getMax([]))
  const mm = (v) => (v * 1000).toFixed()
  for (let i = 0; i <= 40; i++) {
    const y = i / 40 - 0.5,
      pp = []
    for (let k = 0; k < pos.getCount(); k++) {
      const v = pos.getElement(k, [])
      if (Math.abs(y - v[1]) < 0.0124) pp.push(v)
    }
    if (!pp.length) continue
    let dim = +(name === 'hand' ? 2 : 0)
    pp.sort((a, b) => a[dim] - b[dim])
    const g = []
    for (let p of pp) {
      if (!g.length || p[dim] - g.at(-1).at(-1)[dim] > 0.014) g.push([])
      g.at(-1).push(p)
    }
    console.log(
      mm(y),
      g
        .map((a) =>
          [0, 2]
            .map((i) => mm(Math.min(...a.map((p) => p[i]))) + ':' + mm(Math.max(...a.map((p) => p[i]))))
            .join(' '),
        )
        .join(' | '),
    )
  }
}
