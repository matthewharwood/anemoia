// Force the driver to complete work. Counting unrestricted requestAnimationFrame
// callbacks alone can measure command submission many frames ahead of display.
import { browser, page, url, out } from './chrome.mjs'
import { writeFileSync } from 'node:fs'
const [name = 'gpu', w = '1920', h = '1080', extra = '', count = '32'] = process.argv.slice(2)
const b = await browser()
try {
  const p = await page(b, Number(w), Number(h))
  await p.goto(url + '?qa&record&tour&' + extra)
  await p.waitForSelector('body[data-settled=true]')
  const samples = await p.evaluate(async (n) => {
    const lab = window.grove
    const gl = lab.renderer.getContext()
    const ext = gl.getExtension('EXT_disjoint_timer_query_webgl2')
    const pix = new Uint8Array(4)
    const finish = () => gl.readPixels(23, 19, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pix)
    const samples = []
    for (const t of [0, 9, 21, 29, 33, 34.57, 36, 39, 44]) {
      lab.tick(Math.round((t - lab.status().now) * 120))
      lab.cut()
      const start = performance.now()
      lab.draw()
      finish()
      const first = performance.now() - start
      for (let i = 0; i < 4; i++) lab.draw()
      finish()
      const query = gl.createQuery()
      const then = performance.now()
      if (ext) gl.beginQuery(ext.TIME_ELAPSED_EXT, query)
      for (let i = 0; i < n; i++) {
        lab.tick(1)
        lab.draw()
      }
      if (ext) gl.endQuery(ext.TIME_ELAPSED_EXT)
      finish()
      const cost = (performance.now() - then) / n
      let gpu = null
      if (ext) {
        for (let i = 0; i < 8 && !gl.getQueryParameter(query, gl.QUERY_RESULT_AVAILABLE); i++)
          await new Promise(requestAnimationFrame)
        if (gl.getQueryParameter(query, gl.QUERY_RESULT_AVAILABLE) && !gl.getParameter(ext.GPU_DISJOINT_EXT))
          gpu = gl.getQueryParameter(query, gl.QUERY_RESULT) / n / 1e6
        gl.deleteQuery(query)
      }
      const { triangles, passes, phase, quality, size } = lab.status()
      samples.push({
        t,
        quality,
        pixels: size.join('x'),
        phase,
        triangles,
        passes,
        ms: +cost.toFixed(2),
        fps: Math.floor(1000 / cost),
        first: +first.toFixed(1),
        timer: gpu?.toFixed(2),
        sample: pix.join('.'),
      })
    }
    return samples
  }, Number(count))
  writeFileSync(out + name + '.json', JSON.stringify(samples))
  console.table(samples)
} finally {
  await b.close()
}
