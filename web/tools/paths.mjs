// Inspect spatial continuity at the meeting and the accessible cabin,
// including deliberate side entries and an interrupted run to the fork.
import { browser, page, out, url } from './chrome.mjs'
import assert from 'node:assert/strict'
import { mkdirSync, writeFileSync } from 'node:fs'
const b = await browser()
const folder = out + 'paths/'
mkdirSync(folder, { recursive: true })
try {
  const p = await page(b, 1120, 730)
  await p.goto(url + '?qa&tour&record')
  await p.waitForSelector('body[data-settled=true]')
  const snapshot = async (name, ticks, motion = {}) => {
    const [s, image] = await p.evaluate(
      ([ticks, motion]) => {
        const lab = window.grove
        lab.cut()
        if (ticks > 12) lab.tick(ticks - 12, motion)
        for (let i = 0; i < Math.min(12, ticks); i += 2) {
          lab.tick(Math.min(2, ticks - i), motion)
          lab.draw()
        }
        lab.draw()
        return [lab.status(), document.querySelector('canvas').toDataURL().split(',')[1]]
      },
      [ticks, motion],
    )
    writeFileSync(folder + name + '.png', Buffer.from(image, 'base64'))
    console.log(
      name,
      s.phase,
      s.eye.map((v) => v.toFixed(2)).join(' '),
      s.time.toFixed(2),
      s.focus.toFixed(2),
    )
    return s
  }
  let s = await snapshot('a0', 5412)
  assert.equal(s.phase, 'greeting')
  const walk = { forward: 1 }
  for (let i = 0; i < 13; i++) {
    s = await snapshot(
      'b' + String(i).padStart(2, '0'),
      [38, 34, 32, 22, 27, 40, 70, 86, 63, 47, 66, 78, 128][i],
      walk,
    )
    assert.equal(s.entries, 1)
  }
  assert.ok(s.eye[0] > 11.8 && s.aisle)
  await p.evaluate(() => window.grove.walk.turn(0, -0.649))
  s = await snapshot('c0', 90)
  assert.ok(s.focus > 0.39 && s.focus < 1.16, 'Autofocus missed the table at ' + s.focus + ' metres')
  await p.evaluate(() => window.grove.walk.turn(Math.PI, 0.585))
  await snapshot('c1', 80)
  for (let i = 0; i < 4; i++) await snapshot('c' + (2 + i), 151, walk)
  for (const side of [-1, 1]) {
    await p.evaluate((dir) => {
      const g = window.grove,
        angle = Math.PI * 0.247 * dir
      const u = Math.sin(angle) * 4.687,
        v = 4.95 + Math.cos(angle) * 4.687
      const x = 12.4 - v,
        z = -5.75 + u
      const yaw = Math.atan2(v, u)
      g.sample([x, 1.478, z, yaw, 0.071, 5.15, 1.78], -1, 18)
    }, side)
    for (let k = 0; k < 5; k++) {
      s = await snapshot((side === -1 ? 'd' : 'e') + k, [186, 161, 505, 264, 408][k], k === 0 ? walk : {})
      assert.equal(s.entries, 1)
    }
    assert.equal(s.phase, 'greeting')
  }
  assert.equal(await p.evaluate(() => window.grove.renderer.getContext().getError()), 0)
} finally {
  await b.close()
}
