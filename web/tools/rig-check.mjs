// Validate the GLB vertices after skinning, independently of the planner tests.
import { browser, page, out, url } from './chrome.mjs'
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
const site = JSON.parse(readFileSync(new URL('../../assets/encounters/grove.json', import.meta.url), 'utf8'))
const b = await browser()
try {
  const p = await page(b, 780, 620)
  await p.goto(url + '?freeze&qa&pose=3.43,1.44,-5.75,1.57,0&time=12&t=44.6')
  await p.waitForSelector('body[data-settled="true"]', { timeout: 60000 })
  const data = await p.evaluate((site) => {
    const lab = window.grove
    const { walk, encounter, camera } = lab
    const inv = encounter.root.matrixWorld.clone().invert()
    const { landingY, thresholdZ, tread, steps } = site.shell
    const rise = landingY / (steps + 1)
    const floor = (z) =>
      landingY - rise * Math.min(steps + 1, Math.max(0, 1 + Math.floor((z - thresholdZ) / tread)))
    const results = []
    for (const [k, actor] of encounter.cast.entries()) {
      const mesh = actor.root.getObjectByProperty('isSkinnedMesh', true)
      const pos = mesh.geometry.attributes.position
      const h = actor.side < 0 ? 1.885 : 1.718
      const sole = [[], []],
        hands = [[], []],
        pockets = [[], []]
      for (let i = 0; i < pos.count; i++) {
        const x = pos.getX(i) / h,
          y = pos.getY(i) / h,
          s = x < 0 ? 0 : 1
        if (y < 0.054) sole[s].push(i)
        if (y < 0.535 && Math.abs(x) > 0.22) hands[s].push(i)
        if (y > 0.307 && y < 0.62 && Math.abs(x) > 0.057 && Math.abs(x) < 0.144) pockets[s].push(i)
      }
      if ([...sole, ...hands, ...pockets].some((indices) => !indices.length))
        throw Error('Empty contact region in ' + actor.root.name)
      const q = mesh.position.clone()
      const model = mesh.matrixWorld.clone()
      const get = (i) => mesh.getVertexPosition(i, q).applyMatrix4(model)
      const samples = []
      for (let n = 0; n <= 200; n++) {
        const t = 2 + n / 20
        const pose = walk.tracks[k].sample(t)
        encounter.update(camera, t + 32.6, t, 720, walk.tracks)
        encounter.root.updateMatrixWorld(true)
        model.multiplyMatrices(inv, mesh.matrixWorld)
        const row = { t }
        for (const s of [0, 1]) {
          const foot = s === 0 ? pose.right : pose.left
          let contact = 2,
            deep = 2,
            lowest = 2
          for (const i of sole[s]) {
            const v = get(i)
            const y = v.y
            lowest = Math.min(y, lowest)
            const dy = y - floor(v.z)
            if (Math.abs(foot.z - v.z) < 0.22 && Math.abs(foot.x - v.x) < 0.17) deep = Math.min(deep, dy)
            contact = Math.min(contact, dy)
          }
          const cell = 0.04,
            hash = (x, y, z) =>
              Math.round(x / cell) + Math.round(y / cell) * 127 + Math.round(z / cell) * 65536
          const grid = new Map()
          for (const j of pockets[s]) {
            const { x, y, z } = get(j)
            const key = hash(x, y, z)
            if (!grid.has(key)) grid.set(key, [])
            grid.get(key).push([x, y, z])
          }
          let hit = 0,
            gap = 1
          for (const i of hands[s]) {
            const { x, y, z } = get(i)
            let nn = 0.05 ** 2
            const key = hash(x, y, z)
            for (let a = -1; a <= 1; a++)
              for (let b = -1; b <= 1; b++)
                for (let c = -1; c <= 1; c++) {
                  const pts = grid.get(key + a + b * 127 + c * 65536)
                  if (pts)
                    for (const [xx, yy, zz] of pts)
                      nn = Math.min(nn, (x - xx) ** 2 + (y - yy) ** 2 + (z - zz) ** 2)
                }
            gap = Math.min(gap, Math.sqrt(nn))
            if (nn < 0.009 ** 2) hit++
          }
          const mm = (v) => Math.round(v * 1000)
          row[s] = {
            stance: foot.lift < 0.0001,
            min: mm(contact),
            deep: mm(deep),
            sole: mm(lowest - foot.y),
            hand: mm(gap),
            near: Math.round((100 * hit) / hands[s].length),
          }
        }
        samples.push(row)
      }
      results.push({ name: actor.root.name, samples })
    }
    return results
  }, site)
  writeFileSync(out + 'rig.json', JSON.stringify(data))
  assert.deepEqual(
    data.map((d) => d.name),
    ['Venn', 'Nella'],
  )
  for (const { name, samples } of data) {
    for (const [label, lo, hi] of [
      ['seat', 2, 2.6],
      ['rise', 2.6, 4],
      ['walk', 4, 5],
      ['steps', 5, 6.8],
      ['moss', 6.8, 10.6],
      ['idle', 10.6, 12.1],
    ]) {
      const rows = samples
        .filter((s) => s.t >= lo && s.t < hi)
        .flatMap((s) => [0, 1].map((i) => ({ ...s[i], side: i, t: s.t })))
      const worst = (key, dir = 1, filter = () => true) => {
        const r = rows.filter(filter).sort((a, b) => dir * (a[key] - b[key]))[0]
        return r ? r[key] + '@' + r.t + (r.side === 0 ? 'R' : 'L') : '-'
      }
      console.log(
        name,
        label,
        'low',
        worst('min'),
        'plant',
        worst('sole', -1, (r) => r.stance),
        'near',
        worst('near', -1),
        'gap',
        worst('hand'),
      )
      assert.ok(rows.length > 0)
      for (const r of rows) {
        const at = name + ' ' + (r.side === 0 ? 'right' : 'left') + ' ' + label + ' at ' + r.t + 's'
        if (r.stance)
          assert.ok(Math.abs(r.sole) <= 2, at + ' sole misses its planted height by ' + r.sole + 'mm')
        if (r.t < 6.4) assert.ok(r.min >= -3, at + ' boot intersects a stair by ' + -r.min + 'mm')
        assert.ok(r.hand >= 3 && r.near < 4, at + ' hand too close to pocket')
      }
    }
  }
} finally {
  await b.close()
}
