// Run against the Vite URL or point GROVE_URL at the portable file URL.
// Each visit uses its own disposable browser context, never the player's profile.
import { browser, url } from '../chrome.mjs'
import assert from 'node:assert/strict'
import { mkdirSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'

const base = new URL(url)
base.search = '?expedition&qa'
const mode = process.argv[2] ?? 'play'
const dest =
  process.env.EXPEDITION_OUT ||
  fileURLToPath(new URL('../../../output/anemoia-review/browser/', import.meta.url))
const dir = join(dest, mode + '-' + Date.now())
mkdirSync(dir, { recursive: true })
console.log(dir)
const storage = 'anemoia.expedition.v1'
const b = await browser()
const errors = []
const report = []
function store() {
  writeFileSync(join(dir, 'checks.json'), JSON.stringify({ mode, errors, report }, null, 2) + '\n')
}
async function open(width, height, touch = false) {
  const p = await b.newPage({ viewport: { width, height }, hasTouch: touch, deviceScaleFactor: 1 })
  p.on('pageerror', (e) => errors.push(e.message))
  p.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text())
  })
  await p.goto(base.href)
  await ready(p)
  return p
}
const ready = (p) => p.waitForSelector('body[data-settled]', { timeout: 60000 })
const state = (p) => p.evaluate(() => window.expedition.status())
const shot = (p, name) => p.screenshot({ path: join(dir, name + '.png') })
const run = (p, mode) =>
  p.waitForFunction((m) => {
    const s = window.expedition.status()
    return s.mode === m && !s.busy
  }, mode)

async function controls() {
  const p = await open(1280, 800)
  const press = (key) => p.keyboard.press(key)
  const text = (id) => p.locator('#' + id).textContent()
  const lift = p.locator('[data-action="7"]')
  await shot(p, 'camp')
  assert.equal((await state(p)).cups, false)
  assert.doesNotMatch(await text('history'), /quills/)
  await p.locator('#family').click()
  assert.match(await text('scout'), /Scout targeting/)
  assert.match(await text('habit'), /Guardian trait/)
  assert.match(await text('mastery'), /\+2 damage/)
  assert.doesNotMatch(await text('journal'), /quills/)
  await press('Escape')
  await press('Space')
  await press('x')
  assert.equal((await state(p)).reason, 3)
  assert.equal(await text('event'), 'Returned early')
  assert.match(await text('state'), /0 runs cleared/)
  assert.equal(await text('earn'), 'No reward')
  assert.equal(await p.locator('[data-action="1"] span').textContent(), 'Back to camp')
  await shot(p, 'early')
  await press('Space')
  await press('l')
  assert.equal((await state(p)).lead, 1)
  await press('r')
  assert.equal((await state(p)).limit, 3)
  await press('r')
  assert.equal((await state(p)).limit, 0)
  await press('r')
  await press('t')
  await press('t')
  await press('Space')
  await press('j')
  await p.waitForFunction(() => {
    const s = window.expedition.status()
    return s.ripples > 0 && s.foe === 0
  })
  await press('Space')
  const crossing = await state(p)
  assert.equal(crossing.mode, 2)
  assert.equal(crossing.foe, 0)
  assert.equal(await lift.isDisabled(), true)
  assert.match(await text('scout'), /lead/)
  assert.match(await text('habit'), /Guardian trait/)
  assert.equal(crossing.events.length, 3)
  assert(crossing.events.every((event, i, all) => !i || event.id < all[i - 1].id))
  await press('e')
  assert.equal((await state(p)).kept, 0)
  assert.equal((await state(p)).shield, crossing.shield)
  await shot(p, 'reading')
  await press('Escape')
  await press('Space')
  await p.waitForFunction(() => {
    const s = window.expedition.status()
    return s.ripples > 0 && s.foe > 0
  })
  await press('Space')
  const held = await state(p)
  assert.equal(held.mode, 2)
  assert.equal(held.wheel, 0)
  assert.equal(await lift.isEnabled(), true)
  await press('e')
  assert.equal((await state(p)).shield, held.shield + 12 * held.ripples)
  assert.equal((await state(p)).kept, 1)
  await press('1')
  await press('x')
  assert.equal((await state(p)).reason, 3)
  assert.match(await text('state'), /0 runs cleared/)
  assert.equal(await text('earn'), '+2 pending')
  assert.equal(await text('wheel'), 'Cup lifted for guard')
  assert.equal((await state(p)).seen, 1)
  await press('Space')
  assert.equal((await state(p)).seen, 1)
  await press('l')
  await press('l')
  assert.equal((await state(p)).lead, 0)
  for (let i = 0; i < 8; i++) {
    await run(p, 0)
    assert.equal((await state(p)).stage, i)
    if (i === 1) {
      await press('a')
      await run(p, 0)
      assert.equal((await state(p)).stage, 0)
      await p.waitForFunction(() => window.expedition.status().cups)
      await shot(p, 'gift-revisit')
      await press('d')
      await run(p, 0)
      await p.waitForFunction(() => !window.expedition.status().cups)
    }
    if (i) await press('c')
    await press('Space')
    await p.waitForFunction(() => {
      const s = window.expedition.status()
      return s.wave === 2 && s.pulse >= 20
    })
    await shot(p, 'guardian-' + (i + 1))
    await run(p, 3)
    const end = await state(p)
    assert.equal(end.reason, 1)
    assert.equal(end.pending, 15 * (i + 1))
    await press('g')
    assert.equal((await state(p)).gifted, true)
    assert.equal((await state(p)).kept, 2)
    assert.match(await text('wheel'), /^Gift given · /)
    await p.waitForFunction(() => window.expedition.status().cups)
    if (!i) await shot(p, 'gift')
    await press('Space')
    await run(p, 0)
    assert.equal((await state(p)).brass, end.brass + end.pending)
    assert.deepEqual((await state(p)).receipt, {
      origin: end.place,
      outcome: 1,
      runs: 1,
      finds: 3,
      reward: end.pending,
      cup: 2,
    })
    await press('u')
    assert.equal((await state(p)).rank, i + 1)
    report.push({ boss: end.boss, pending: end.pending, seen: end.seen, hp: [...end.hp], view: end.view })
    console.log(report.at(-1))
    store()
  }
  const receipt = (await state(p)).receipt
  await press('Space')
  await p.reload()
  await ready(p)
  const restored = await state(p)
  assert.equal(restored.gifts, 255)
  assert.equal(restored.mode, 2)
  assert.equal(restored.cups, true)
  assert.deepEqual(restored.receipt, receipt)
  await press('j')
  assert.equal(await text('origin'), receipt.origin + ' · Run complete')
  assert.equal(await text('tally'), '1 run · 3 finds · 120 brass · Rain gifted')
  await shot(p, 'receipt')
  await press('Escape')
  await press('x')
  assert.equal(await text('wheel'), 'Gift given on an earlier visit')
  assert.equal(await text('event'), 'Returned early')
  assert.deepEqual((await state(p)).receipt, receipt)
  await press('Space')
  assert.equal((await state(p)).receipt.outcome, 3)
  report.push({
    crossingLiftBlocked: true,
    heldLift: true,
    noReward: true,
    earlyReward: true,
    giftRevisit: true,
    receipt,
    restore: true,
  })
  await p.close()
}

async function phone() {
  const p = await open(390, 844, true)
  const tap = (n) => p.locator('[data-action="' + n + '"]').tap()
  await shot(p, 'phone')
  for (let view = 1; view <= 2; view++) {
    await tap(10)
    assert.equal((await state(p)).view, view)
    await p.waitForTimeout(350)
    await shot(p, 'phone-' + view)
  }
  await tap(1)
  await tap(14)
  assert.equal((await state(p)).path, 1)
  await tap(14)
  assert.equal((await state(p)).path, 2)
  await shot(p, 'phone-route')
  await tap(1)
  assert.equal((await state(p)).mode, 2)
  await p.evaluate((key) => localStorage.setItem(key, '{invalid'), storage)
  await p.reload()
  await ready(p)
  await tap(1)
  assert.match((await state(p)).notice, /without saving/)
  assert.equal(await p.evaluate((key) => localStorage.getItem(key), storage), '{invalid')
  report.push({ touch: true, invalidSave: 'preserved' })
  await tap(11)
  await p.locator('#journal a').tap()
  await p.waitForURL((u) => !u.searchParams.has('expedition'))
  await ready(p)
  assert.equal(await p.locator('#expedition').count(), 0)
  await p.locator('#help').tap()
  await shot(p, 'help')
  await p.locator('#venture').tap()
  await p.waitForURL((u) => u.searchParams.has('expedition'))
  await ready(p)
  assert.equal(await p.locator('#foeName').textContent(), 'Bristleback')
  report.push({ firstCatchRoundTrip: true })
  await p.close()
}

// Inject a transient failure into this disposable context only. A portable
// preview also exercises the no-query default used when double-clicking it.
async function retry() {
  const context = await b.newContext({ viewport: { width: 1280, height: 800 } })
  const p = await context.newPage()
  p.on('pageerror', (e) => errors.push(e.message))
  await p.addInitScript(() => {
    const fetch = window.fetch
    window.fetch = (resource, ...args) => {
      const url = resource.url ?? String(resource)
      const standalone =
        url.startsWith('blob:') &&
        document.getElementById('asset:./arcade/boss1.glb') &&
        !document.getElementById('asset:./arcade/cups.glb')
      if (standalone || url.endsWith('/arcade/cups.glb')) {
        window.fetch = fetch
        return Promise.reject(new Error('Test interrupted the first scene load'))
      }
      return fetch(resource, ...args)
    }
  })
  const target = new URL(base)
  if (base.protocol === 'file:') target.search = ''
  await p.goto(target.href)
  const retry = p.locator('#retry-expedition')
  await retry.waitFor()
  await p.keyboard.press('l')
  assert.equal(await p.locator('#expedition').count(), 0)
  await shot(p, 'retry')
  await retry.click()
  await ready(p)
  assert.equal(await p.locator('#foeName').textContent(), 'Bristleback')
  assert.match(await p.locator('[data-action="2"]').textContent(), /Venn/)
  report.push({ loadFailure: 'retried', inputLocked: true, opened: target.search || 'default' })
  // Restore a party one tick before the first lethal blow. Use the game's
  // own fresh trip format, truncated to the original 48-word save layout.
  await p.keyboard.press('Space')
  await p.keyboard.press('Space')
  await p.evaluate((key) => {
    const words = JSON.parse(localStorage.getItem(key))
    words.splice(28, 3, 1, 0, 0)
    words[33] = 48
    words[34] = 3
    words.length = 48
    localStorage.setItem(key, JSON.stringify(words))
  }, storage)
  // A fresh tab in the same context avoids injecting the fetch failure twice.
  const q = await p.context().newPage()
  q.on('pageerror', (e) => errors.push(e.message))
  await q.goto(base.href)
  await ready(q)
  assert.equal((await state(q)).mode, 2)
  assert.equal((await state(q)).receipt, null)
  await q.keyboard.press('Space')
  await run(q, 3)
  assert.equal((await state(q)).reason, 4)
  assert.equal(await q.locator('#event').textContent(), 'Party exhausted')
  assert.match(await q.locator('#state').textContent(), /0 runs cleared/)
  assert.equal(await q.locator('#earn').textContent(), 'No reward')
  await shot(q, 'defeat')
  await q.keyboard.press('Space')
  assert.equal((await state(q)).receipt.outcome, 4)
  assert.equal(await q.evaluate((key) => JSON.parse(localStorage.getItem(key)).length, storage), 68)
  await q.evaluate((key) => {
    const words = JSON.parse(localStorage.getItem(key))
    localStorage.setItem(key, JSON.stringify(words.slice(0, 54)))
  }, storage)
  await q.reload()
  await ready(q)
  const older = await state(q)
  assert.equal(older.receipt.outcome, 4)
  assert.equal(older.path, 0)
  assert.equal(older.events.length, 0)
  await q.keyboard.press('Space')
  assert.equal(await q.evaluate((key) => JSON.parse(localStorage.getItem(key)).length, storage), 68)
  report.push({ defeatFixture: true, zeroRuns: true, noReward: true, migrated: '48 and 54 to 68 words' })
  const bad = await q.evaluate((key) => {
    const w = JSON.parse(localStorage.getItem(key))
    w[20] = 3
    w[26] = 360
    w[40] = 1
    const record = JSON.stringify(w)
    localStorage.setItem(key, record)
    return record
  }, storage)
  await q.reload()
  await ready(q)
  assert.match((await state(q)).notice, /without saving/)
  await q.keyboard.press('Space')
  assert.equal((await state(q)).brass, 0)
  assert.equal(await q.evaluate((key) => localStorage.getItem(key), storage), bad)
  report.push({ inconsistentClaim: 'preserved without credit' })
  await p.context().close()
}

async function paths() {
  const p = await open(1280, 800)
  const press = (key) => p.keyboard.press(key)
  const text = (id) => p.locator('#' + id).textContent()
  await press('t')
  await press('t')
  for (const path of [1, 2]) {
    const before = await state(p)
    assert.equal(before.stage, 0)
    await press('Space')
    assert.equal((await state(p)).path, 0)
    await press('b')
    if (path === 2) await p.locator('[data-action="14"]').click()
    const picked = await state(p)
    assert.equal(picked.path, path)
    assert.equal(picked.mode, 1)
    assert.equal(picked.brass, before.brass)
    await p.waitForFunction(() => window.expedition.status().wave === 2)
    await press('Space')
    const entry = await state(p)
    const effect = entry.events.find((e) => e.code === (path === 1 ? 6 : 7))
    assert(effect, 'Missing guardian entry effect')
    if (path === 1) {
      assert(effect.amount > 0 && effect.amount <= 18)
      assert.match(await text('history'), /Spring/)
    } else {
      assert.equal(effect.amount, 20)
      assert.equal(entry.shield, 20)
      assert.match(await text('history'), /Lantern/)
    }
    await press('b')
    assert.equal((await state(p)).path, entry.path)
    await shot(p, 'path-' + path)
    await press('Space')
    await run(p, 3)
    await press('j')
    assert.match(await text('habit'), /quills/)
    assert.equal((await state(p)).seen, path * 3)
    if (path === 2) {
      assert.match(await text('mastery'), /Active/)
      await shot(p, 'bestiary')
    }
    await press('Escape')
    await press('Space')
    await run(p, 0)
    assert.equal((await state(p)).brass, before.brass + 15)
    report.push({ path, effect, seen: path * 3, guardianLocked: true })
    await press('a')
    await run(p, 0)
  }
  await press('Space')
  await p.waitForFunction(() => window.expedition.status().events.some((e) => e.code === 1))
  assert((await state(p)).events.some((e) => e.code === 1 && e.amount === 11))
  await press('x')
  assert.equal((await state(p)).seen, 6)
  await p.close()
}

async function impacts() {
  const p = await open(1280, 800)
  const press = (key) => p.keyboard.press(key)
  const history = p.locator('#history')
  async function check(name, code, spent, loss, expected) {
    await p.waitForFunction(
      ([kind, amount]) =>
        window.expedition.status().events.some((e) => e.code === kind && e.amount === amount),
      [code, loss],
    )
    await press('Space')
    const s = await state(p)
    assert.equal(s.mode, 2)
    const impact = s.events.find((e) => e.code === code && e.amount === loss)
    assert.equal(impact.guardSpent, spent)
    assert.equal(impact.actor, 0)
    assert((await history.textContent()).includes(expected))
    await shot(p, name)
    report.push({ name, impact, expected, shield: s.shield })
  }
  await press('Space')
  await check('partial', 14, 7, 5, 'Guard −7 · Venn −5 HP')
  await p.reload()
  await ready(p)
  assert((await history.textContent()).includes('Guard −7 · Venn −5 HP'))
  await press('b')
  await press('b')
  await press('t')
  await press('Space')
  await check('covered', 14, 20, 0, 'Guard −20 · Venn safe')
  await press('Space')
  await run(p, 3)
  await press('Space')
  await run(p, 0)
  assert.equal((await state(p)).stage, 1)
  await press('Space')
  await check('surge', 15, 7, 23, 'Surge · guard −7 · Venn −23 HP')
  await p.close()
}

async function benchmark(width, height) {
  const p = await open(width, height)
  await p.keyboard.press('r')
  await p.keyboard.press('t')
  await p.keyboard.press('Space')
  for (const view of ['shoulder', 'first', 'overhead']) {
    if (view !== 'shoulder') await p.keyboard.press('c')
    const result = await p.evaluate(async () => {
      const gl = document.querySelector('canvas').getContext('webgl2')
      const ext = gl.getExtension('WEBGL_debug_renderer_info')
      const gpu = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : 'unknown'
      const next = () => new Promise((resolve) => requestAnimationFrame(resolve))
      for (let i = 0; i < 72; i++) await next()
      const frames = []
      let prev = await next()
      const start = performance.now()
      for (let i = 0; i < 360; i++) {
        const t = await next()
        const s = window.expedition.status()
        frames.push([t - prev, s.size.join('×'), s.triangles, s.calls, s.quality, s.wave, s.mode])
        prev = t
      }
      return { wall: performance.now() - start, gpu, frames, gl: gl.getError(), agent: navigator.userAgent }
    })
    const name = width + '-' + view
    writeFileSync(join(dir, name + '.json'), JSON.stringify(result))
    const times = result.frames.map((f) => f[0]).sort((a, b) => a - b)
    const p95 = times[Math.floor((times.length - 1) * 0.95)]
    const p99 = times[Math.floor((times.length - 1) * 0.99)]
    const fps = (times.length * 1000) / result.wall
    const sizes = [...new Set(result.frames.map((f) => f[1]))]
    const budget = fps >= 0.98 * 60 && p95 <= 1100 / 60 && p99 <= 1500 / 60
    report.push({ name, sizes, fps, p95, p99, budget, frames: times.length, gpu: result.gpu })
    console.log(report.at(-1))
    store()
    assert.equal(result.gl, 0)
    if (process.env.TARGET_FPS === '60') assert(budget, 'Missed 60 FPS target for ' + name)
    await shot(p, name)
  }
  await p.close()
}
try {
  if (mode === 'bench') {
    await benchmark(1920, 1200)
    await benchmark(1080, 1920)
  } else if (mode === 'retry') await retry()
  else if (mode === 'impacts') await impacts()
  else if (mode === 'paths') await paths()
  else if (mode === 'phone') await phone()
  else {
    await controls()
    await phone()
  }
  assert.deepEqual(errors, [])
} finally {
  store()
  if (errors.length) console.error(errors)
  await b.close()
}
