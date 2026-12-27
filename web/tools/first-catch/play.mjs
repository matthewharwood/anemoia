// Exercise the pointer handlers rather than changing inventory in the test.
// The only accelerated part is the passage of game time.
import { browser, out, url } from '../chrome.mjs'
import assert from 'node:assert/strict'
import { mkdirSync, writeFileSync } from 'node:fs'
const b = await browser()
const errors = []
const mode = process.argv[2] ?? 'both'
const dest = out + 'lesson/'
mkdirSync(dest, { recursive: true })
async function run(touch) {
  const width = touch ? 390 : 1170,
    height = touch ? 844 : 730,
    label = touch ? 'phone' : 'mouse'
  const p = await b.newPage({ viewport: { width, height }, hasTouch: touch, isMobile: touch })
  const log = []
  p.on('console', (m) => {
    if (m.type() === 'error' || m.text().includes('GL_INVALID')) errors.push(m.text().slice(0, 320))
  })
  p.on('pageerror', (e) => errors.push(e.message))
  await p.goto(url + '?record&qa')
  await p.waitForFunction(() => document.body.dataset.settled === 'true', null, { timeout: 32000 })
  async function tick(seconds, name) {
    const s = await p.evaluate(
      ({ seconds, name }) => {
        const l = window.grove
        l.tick(Math.round(seconds * 120))
        for (let k = 0; k < (name ? 6 : 1); k++) l.draw()
        const w = l.walk,
          state = l.lesson,
          o = l.objects
        return {
          t: w.now,
          tracking: w.replay,
          eye: w.eye,
          yaw: w.yaw,
          pitch: w.pitch,
          phase: w.phase,
          stage: state.stage,
          spots: l.picks.points,
          trip: state.headingTo,
          record: state.record,
          rose: o.rose.visible,
          mint: o.mint.visible,
          item: state.item,
          inside: o.rose.position.distanceTo(o.insect),
          targets: o.targets,
          grasp: state.receiving,
        }
      },
      { seconds, name },
    )
    if (name) {
      log.push({ name, ...s })
      console.log(
        label,
        name,
        s.stage,
        s.eye
          .concat(s.yaw, s.pitch)
          .map((v) => v.toFixed(2))
          .join(' '),
        s.spots.map((j) => j.id + ' ' + Math.round(j.x) + ',' + Math.round(j.y)).join(' '),
        s.trip ? 'approaching' : '',
      )
      writeFileSync(dest + label + '.json', JSON.stringify(log, null, 2))
      await p.screenshot({ path: dest + label + '-' + name + '.jpg', quality: 94 })
    }
    return s
  }
  const press = (x, y) => (touch ? p.touchscreen.tap(x, y) : p.mouse.click(x, y))
  async function choose(state, id, index = 0) {
    const spot = state.spots.filter(
      (s) => s.id === id && s.x >= 0 && s.y >= 0 && s.x < width && s.y < height,
    )[index]
    assert.ok(spot, 'Missing ' + id)
    await press(spot.x, spot.y)
  }
  async function drag(x, y, dx, dy) {
    if (!touch) {
      await p.mouse.move(x, y)
      await p.mouse.down()
      await p.mouse.move(x + dx, y + dy, { steps: 8 })
      await p.mouse.up()
      return
    }
    const dev = await p.context().newCDPSession(p)
    for (let n = 0; n <= 8; n++)
      await dev.send('Input.dispatchTouchEvent', {
        type: n ? 'touchMove' : 'touchStart',
        touchPoints: [{ x: x + (n / 8) * dx, y: y + (n / 8) * dy }],
      })
    await dev.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
    await dev.detach()
  }
  async function face(pt) {
    const s = await tick(0)
    const dx = pt[0] - s.eye[0],
      dz = pt[2] - s.eye[2]
    const d = Math.atan2(dx, -dz) - s.yaw
    let yaw = Math.atan2(Math.sin(d), Math.cos(d)),
      pitch = Math.atan2(pt[1] - s.eye[1], Math.hypot(dx, dz)) - s.pitch
    const k = (touch ? 2.16 : 1.84) / Math.min(width, height)
    while (Math.hypot(yaw, pitch) > 0.027) {
      const fx = Math.max(-width * 0.422, Math.min(width * 0.422, yaw / k))
      const fy = Math.max(-height * 0.63, Math.min(height * 0.63, -pitch / k))
      await drag(fx > 0 ? width * 0.5 : width * 0.94, fy > 0 ? height * 0.17 : height * 0.83, fx, fy)
      yaw -= fx * k
      pitch += fy * k
    }
  }
  await drag(width * 0.81, height * 0.042, 0, height * 0.89)
  let a = await tick(1.3, 'feet')
  assert.ok(a.pitch < -1.48 && !a.trip)
  await p.keyboard.press('h')
  await tick(0)
  await press(width * 0.53, height * 0.735)
  a = await tick(2.1, 'walk')
  assert.ok(a.eye[2] < -0.38)
  if (!touch) {
    // Finish with genuine pointer inputs all the way from the first fern.
    // No replay clock supplies the greeting or the initial approach.
    await p.keyboard.press('h')
    a = await tick(0.44, 'guide')
    await choose(a, 'follow')
    a = await tick(10, 'arrival')
    assert(!a.tracking && a.eye[0] > 3 && a.eye[0] < 4)
    a = await tick(18, 'offer')
  } else {
    // A phone can take over at the handoff within the guided take.
    await p.keyboard.press('r')
    a = await tick(51.88, 'offer')
  }
  assert.equal(a.stage, 'offered')
  await choose(a, 'jar')
  a = await tick(1, 'take')
  assert.ok(!a.tracking)
  assert.equal(a.stage, 'receiving')
  // Keep the two hands together when an accidental drag or a held
  // movement key overlaps the transfer. Look is free after contact.
  await drag(width * 0.62, height * 0.62, width * 0.31, -height * 0.3)
  await p.evaluate(() => window.grove.tick(27, { forward: -1, side: 1, look: 2, tilt: 0.4 }))
  const stable = await tick(0, 'contact')
  assert.equal(stable.stage, 'receiving')
  assert.ok(
    Math.abs(stable.yaw - a.yaw) < 0.002 && Math.abs(stable.pitch - a.pitch) < 0.002,
    'Lost sight of the handoff',
  )
  assert.ok(Math.hypot(stable.eye[0] - a.eye[0], stable.eye[2] - a.eye[2]) < 0.003, 'Walked out of reach')
  await press(width * 0.49, height * 0.52)
  a = await tick(22, 'wait')
  assert.equal(a.item, 'rose')
  assert.equal(a.stage, 'borrowed')
  await drag(width * 0.63, height * 0.41, width * 0.06, height * 0.04)
  const free = await tick(0)
  assert.ok(Math.abs(free.yaw - stable.yaw) > 0.05, 'The contact lasted past the handoff')
  await drag(width * 0.69, height * 0.45, -width * 0.06, -height * 0.04)
  a = await tick(0.2, 'ready')
  assert.equal(a.rose, false)
  await choose(a, 'pocket')
  a = await tick(0.68, 'active')
  assert.equal(a.item, 'selected')
  assert.equal(a.rose, false)
  if (touch) {
    a = await tick(91, 'free')
    assert.equal(a.stage, 'equipped')
    await face(a.targets[0].position)
    a = await tick(0.5, 'perch')
  }
  await choose(a, 'butterfly')
  for (const n of [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]) {
    a = await tick(0.94, 'seek' + n)
    if (a.stage === 'filled') break
  }
  assert.equal(a.stage, 'filled')
  assert.ok(a.inside < 0.03 && a.rose)
  a = await tick(47, 'kept')
  assert.ok(a.inside < 0.03 && a.rose)
  await face(a.targets[0].position)
  a = await tick(0.4, 'turn')
  await choose(a, 'collector', touch ? 0 : 2)
  for (const n of [1, 2, 3, 4, 5, 6, 7, 8, 9]) {
    a = await tick(1.1, 'return' + n)
    if (a.stage === 'reward') break
  }
  assert.equal(a.stage, 'reward')
  a = await tick(33, 'both')
  assert.equal(a.item, 'clear')
  assert.ok(a.inside < 0.03 && a.rose && a.mint)
  if (!a.spots.some((s) => s.x > 0 && s.y > 0 && s.x < width && s.y < height)) {
    await face(a.targets[0].position)
    a = await tick(0.2, 'faceGift')
  }
  await choose(a, 'gift')
  a = await tick(1.18, 'accept')
  a = await tick(3.3, 'mine')
  assert.equal(a.stage, 'complete')
  assert.ok(a.inside < 0.03 && a.rose && a.mint)
  await press(width * 0.5, height * 0.48)
  a = await tick(49, 'complete')
  assert.equal(a.item, 'mint')
  assert.equal(a.mint, false)
  assert.deepEqual(
    a.record.map((t) => t.event),
    ['greet', 'jar', 'settled', 'pocket', 'butterfly', 'settled', 'collector', 'settled', 'gift', 'settled'],
  )
  assert.deepEqual(errors, [])
  await p.close()
}
try {
  if (mode !== 'touch') await run(false)
  if (mode !== 'mouse') await run(true)
  console.log('First Catch input checks passed.')
} finally {
  if (errors.length) console.log(errors)
  await b.close()
}
