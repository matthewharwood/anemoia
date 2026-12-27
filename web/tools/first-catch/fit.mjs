// Test the opening in local space, not just screen overlap. Measure each
// wing, the body and the legs against the inside of the turned glass.
import { browser, url, out } from '../chrome.mjs'
import { mkdirSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const b = await browser()
const folder = out + 'lesson/'
mkdirSync(folder, { recursive: true })
try {
  for (const [width, height] of [
    [540, 960],
    [1280, 800],
  ]) {
    const p = await b.newPage({ viewport: { width, height } })
    await p.goto(url + '?record&tour&qa')
    await p.waitForFunction(() => document.body.dataset.settled === 'true')
    const stats = await p.evaluate(() => {
      const gl = window.grove,
        jar = gl.objects.rose,
        wing = gl.encounter.moth.root
      const body = []
      wing.traverse((o) => {
        if (o.isMesh) body.push(o)
      })
      const pt = jar.position.clone()
      const bore = [
        [0, 45.4],
        [29, 45.4],
        [34.8, 45.1],
        [37.1, 44],
        [43, 40],
        [46.6, 38.1],
        [51, 37],
        [64, 36.96],
        [68, 36.77],
        [72, 36.47],
        [74.7, 36.54],
        [75.84, 37.12],
        [76.12, 38],
      ]
      function profile(h) {
        if (h <= 29) return 45.4
        for (let j = 2; j < bore.length; j++) {
          const [ax, ar] = bore[j - 1],
            [bx, br] = bore[j]
          if (h <= bx) return ar + ((br - ar) * (h - ax)) / (bx - ax)
        }
        return Infinity
      }
      let worst = { gap: Infinity },
        crosses,
        n = 0,
        minFloor = Infinity,
        latest,
        clashed = 0
      let before = Infinity
      const byTime = [],
        contacts = []
      gl.tick(120 * 69)
      for (let i = 0; i <= 120 * 25; i++) {
        if (i) gl.tick(1)
        gl.pose()
        gl.scene.updateMatrixWorld()
        const toJar = jar.matrixWorld.clone().invert()
        const center = pt.copy(gl.objects.insect).applyMatrix4(toJar).multiplyScalar(1000).toArray()
        const at = gl.walk.now
        if (before > 76 && center[1] <= 76) crosses = at
        before = center[1]
        let min = Infinity,
          max = -Infinity,
          gap = Infinity,
          culprit
        for (const m of body) {
          const transform = toJar.clone().multiply(m.matrixWorld)
          const attr = m.geometry.attributes.position
          for (let k = 0; k < attr.count; k++) {
            pt.fromBufferAttribute(attr, k).applyMatrix4(transform).multiplyScalar(1000)
            min = Math.min(min, pt.y)
            max = Math.max(max, pt.y)
            if (pt.y > 76.12) continue
            ++n
            const ease = profile(pt.y) - Math.hypot(pt.x, pt.z)
            if (ease < gap) {
              gap = ease
              culprit = m.name
            }
            if (ease < 0) clashed++
          }
        }
        if (gap < worst.gap) worst = { gap, at, culprit, center }
        if (max >= 76.12) latest = at
        minFloor = Math.min(minFloor, min + 69.8)
        if (i < 120 && i % 4 === 0) byTime.push({ at, center, min, max, gap, culprit })
        if (gap < 0) contacts.push({ at, gap, culprit })
      }
      return {
        worst,
        n,
        crosses,
        latest,
        minFloor,
        byTime,
        clashed,
        contacts,
        meshes: body.map((m) => m.name),
      }
    })
    const { byTime, contacts, ...summary } = stats
    console.log(width, JSON.stringify(summary))
    writeFileSync(folder + 'fit-' + width + '.json', JSON.stringify(stats, null, 2))
    if (!process.env.INSPECT) {
      assert(stats.n > 1000000 && stats.crosses > 69 && stats.latest < 70.35 && stats.minFloor > 0)
      assert.equal(stats.clashed, 0)
    }
    await p.close()
  }
} finally {
  await b.close()
}
