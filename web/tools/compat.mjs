// A disconnected file:// launch, without network, a server or extra files.
import { chromium, webkit, firefox } from 'playwright'
import { out } from './chrome.mjs'
import assert from 'node:assert/strict'
import { writeFileSync } from 'node:fs'
const file = new URL('../../output/last-stop/Anemoia.html', import.meta.url)
for (const engine of process.argv.slice(2).length ? process.argv.slice(2) : ['chrome']) {
  const type = { chrome: chromium, webkit, firefox }[engine]
  const b = await type.launch(
    engine === 'chrome' ? { channel: 'chrome', headless: true } : { headless: true },
  )
  const ctx = await b.newContext({ viewport: { width: 1192, height: 745 }, offline: true })
  try {
    const p = await ctx.newPage(),
      errors = [],
      network = []
    p.on('request', (req) => {
      if (/^https?:/.test(req.url())) network.push(req.url())
    })
    p.on('pageerror', (e) => errors.push(e.message))
    p.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 1000))
      if (m.type() === 'error' || m.type() === 'warning') console.log(engine, m.text().slice(0, 640))
    })
    await p.goto(file.href + '?qa&freeze')
    const supported = await p.evaluate(() => {
      const gl = document.querySelector('canvas').getContext('webgl2')
      return [
        navigator.userAgent,
        gl?.getParameter(gl.VERSION),
        gl?.getParameter(gl.RENDERER),
        document.getElementById('status').textContent,
      ]
    })
    console.log(supported)
    if (!supported[1]) throw Error('No WebGL 2 device')
    await p.waitForSelector('body[data-settled=true]', { timeout: 45000 })
    await p.keyboard.press('r')
    await p.waitForFunction(() => window.grove.status().sound, null, { timeout: 11000 })
    const samples = []
    for (const t of [0, 9, 29.6, 34.15, 35.1, 40, 44.98]) {
      const [stat, image, glError] = await p.evaluate((t) => {
        const g = window.grove
        g.tick(Math.round(120 * (t - g.status().now)))
        g.cut()
        for (let i = 0; i < 4; i++) g.draw()
        const gl = g.renderer.getContext()
        return [g.status(), gl.canvas.toDataURL().split(',')[1], gl.getError()]
      }, t)
      writeFileSync(
        out + 'offline-' + engine + '-' + Math.round(t * 10) + '.png',
        Buffer.from(image, 'base64'),
      )
      samples.push(stat)
      assert.equal(glError, 0)
    }
    assert.deepEqual(errors, [])
    assert.deepEqual(network, [])
    assert.equal(samples.at(-1).phase, 'greeting')
    assert.equal(samples.at(-1).entries, 1)
    assert.equal(samples.at(-1).sound, true)
    const remaining = await p.locator('script[id^="asset:"]').count()
    assert.equal(remaining, 0)
    const report = { engine, version: b.version(), supported, errors, network, remaining, samples }
    writeFileSync(out + 'offline-' + engine + '.json', JSON.stringify(report, null, 2))
    console.log('PASS', engine, b.version(), 'audio, WebGL, walk, portal and cast. No HTTP requests.')
  } catch (e) {
    console.error('FAIL', engine, e.message.slice(0, 720))
    process.exitCode = 1
  } finally {
    await b.close()
  }
}
