import { browser, url } from '../chrome.mjs'
import assert from 'node:assert/strict'
const b = await browser()
try {
  const page = await b.newPage({ viewport: { width: 740, height: 800 } })
  await page.goto(url + '?qa&tour&record')
  await page.waitForFunction(() => document.body.dataset.settled === 'true')
  let delta = await page.evaluate(() => {
    let g = window.grove,
      ps = g.renderer.info.programs
    const start = ps.length
    let report = [{ time: 0, n: start }]
    for (let t of [
      1, 3.8, 8, 11, 17, 23, 27, 31.3, 33.56, 36, 39.52, 42, 44.3, 47.8, 51.43, 53.1, 54.9, 58, 67, 69.3,
      71.4, 77, 81.44, 84, 87, 90, 92,
    ]) {
      let was = ps.length
      g.tick(Math.round((t - g.walk.now) * 120))
      g.draw()
      if (ps.length > was)
        report.push({
          time: t,
          n: ps.length,
          details: ps.slice(was).map((j) => [j.name, j.cacheKey.slice(0, 51)]),
        })
    }
    return report
  })
  console.log(JSON.stringify(delta))
  assert.equal(delta.length, 1, 'New programs compiled during play')
} finally {
  await b.close()
}
