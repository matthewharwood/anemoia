// Accelerate simulation time between windows of live rendering. Measure
// resident resources after resizing mid-dissolve and after leaving the cabin.
import { browser, page, out, url } from './chrome.mjs'
import assert from 'node:assert/strict'
import { writeFileSync } from 'node:fs'
const b = await browser()
try {
  const p = await page(b, 1220, 780),
    errors = []
  p.on('pageerror', (e) => errors.push(e.message))
  p.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text().slice(0, 300))
  })
  await p.goto(url + '?qa&record&tour')
  await p.waitForSelector('body[data-settled=true]', { timeout: 60000 })
  const results = []
  const checkpoint = async (time, forward = 0) => {
    const s = await p.evaluate(
      ([time, forward]) => {
        const lab = window.grove
        const motion = { forward }
        const frames = Math.round((time - lab.status().now) * 120)
        if (frames < 0) throw Error('Clock ran backwards')
        if (frames > 6) lab.tick(frames - 6, motion)
        for (let i = 0; i < Math.min(6, frames); i += 2) {
          lab.tick(Math.min(2, frames - i), motion)
          lab.draw()
        }
        lab.draw()
        const gl = lab.renderer.getContext(),
          check = new Uint8Array(4)
        gl.readPixels(
          lab.renderer.domElement.width >> 1,
          lab.renderer.domElement.height >> 1,
          1,
          1,
          gl.RGBA,
          gl.UNSIGNED_BYTE,
          check,
        )
        const { eye, size, phase, entries, aisle, programs } = lab.status()
        return {
          eye,
          size,
          phase,
          entries,
          aisle,
          programs,
          ...lab.details().memory,
          gl: gl.getError(),
          center: [...check],
        }
      },
      [time, forward],
    )
    assert.equal(s.gl, 0)
    assert.ok(Math.max(...s.center.slice(0, 3)) > 8)
    return s
  }
  for (let i = 0; i < 8; i++) {
    await p.evaluate(() => window.grove.reset(true))
    const start = await checkpoint(0)
    assert.equal(start.entries, 0)
    assert.equal(start.aisle, false)
    const before = await checkpoint(31)
    assert.equal(before.entries, 0)
    const flash = await checkpoint(33.45)
    assert.equal(flash.phase, 'opening')
    const width = i % 2 ? 1220 : 580,
      height = i % 2 ? 780 : 960
    await p.setViewportSize({ width, height })
    await p.waitForFunction((w) => window.grove.status().size[0] === w, width)
    const across = await checkpoint(34.38)
    assert.equal(across.entries, 1)
    const last = await checkpoint(45.1)
    assert.equal(last.phase, 'greeting')
    assert.equal(last.aisle, false)
    const inside = await checkpoint(52.2, 1)
    assert.equal(inside.aisle, true)
    assert.ok(inside.eye[0] > 11.7)
    const retreat = await checkpoint(60.25, -1)
    assert.ok(retreat.eye[0] < 2.5)
    assert.equal(retreat.entries, 1)
    const { geometries, textures, programs } = retreat
    console.log(i + 1, width, height, geometries, textures, programs)
    results.push({ start, before, flash, across, last, inside, retreat })
  }
  writeFileSync(out + 'revisit.json', JSON.stringify(results, null, 2))
  for (const key of ['textures', 'geometries', 'programs']) {
    const sampled = results.slice(2).map((row) => row.retreat[key])
    assert.equal(Math.max(...sampled), Math.min(...sampled), 'Resource count increased for ' + key)
  }
  assert.deepEqual(errors, [])
  console.log('PASS • Eight entries, resets, live resizes, cabin visits and returns')
} finally {
  await b.close()
}
