// Set GROVE_URL to a local, self-contained Expedition preview, then run
// node tools/expedition/guardians.mjs from web/. No persistent profile is used.
import { browser, url } from '../chrome.mjs'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'
import assert from 'node:assert/strict'

const preview = new URL(url)
assert(preview.protocol === 'file:' && !preview.hostname, 'Set GROVE_URL to the local research HTML file URI')
preview.search = '?expedition&qa'
preview.hash = ''
const storage = 'anemoia.expedition.v1'
const views = ['shoulder', 'first', 'overhead']
const sizes = [
  [1920, 1200],
  [1080, 1920],
]
const warmup = 72
const intervals = 360
const start = new Date().toISOString()
const dir = fileURLToPath(
  new URL(
    '../../../output/anemoia-review/browser/guardians-' + start.replaceAll(':', '-') + '/',
    import.meta.url,
  ),
)
mkdirSync(dir, { recursive: true })
console.log(dir)
const write = (file, data) => writeFileSync(join(dir, file), JSON.stringify(data, null, 2) + '\n')
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex')
function embedded() {
  const html = readFileSync(fileURLToPath(preview))
  const tag = '<script id="asset:./grove/expedition.wasm" type="application/wasm">'
  const offset = html.indexOf(tag)
  assert(offset >= 0, 'Expedition WASM missing in preview')
  const end = html.indexOf('</script>', offset)
  assert(end > offset)
  const encoded = html.toString('ascii', offset + tag.length, end)
  return { encoded, htmlHash: hash(html), wasmHash: hash(Buffer.from(encoded, 'base64')) }
}

// Evaluate in a blank browser tab. Only the unlocked stage, selected stage
// and rank are seeded. All progress through the first two fights is earned.
async function encounters(encoded) {
  const bytes = Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0))
  const { instance } = await WebAssembly.instantiate(bytes)
  const api = instance.exports
  if (api.size() !== 68) throw Error('Expected the 68-word Expedition kernel')
  const fixtures = []
  for (let stage = 0; stage < 8; stage++) {
    const w = new Uint32Array(api.memory.buffer, api.init(), api.size())
    w[0] = w[2] = w[21] = stage
    if (!api.advance(1, 0)) throw Error('Could not start stage ' + stage)
    let ticks = 0
    while (w[20] === 1 && w[24] < 2 && ticks < 60 * 420) {
      if (!api.advance(0, 1)) throw Error('Invalid fixture at stage ' + stage)
      ticks++
    }
    const max = api.advance(0, 0)
    if (
      !max ||
      w[20] !== 1 ||
      w[24] !== 2 ||
      w[32] !== max ||
      w[33] ||
      w[34] ||
      w[22] ||
      w[23] !== 1 ||
      w[54] ||
      w[19] ||
      w[11 + stage] !== 2 ||
      w[27] !== 2
    )
      throw Error('Failed to enter guardian fight at stage ' + stage)
    fixtures.push({ stage, ticks, words: [...w] })
  }
  return fixtures
}

// The game resumes from hold via its regular UI. Leave rAF, the automatic
// quality controller, camera, animation, combat and local saves running.
async function sample({ stage, view, warmup, intervals, storage, words }) {
  const state = () => window.expedition.status()
  const next = () => new Promise((resolve) => requestAnimationFrame(resolve))
  const canvas = document.querySelector('#world')
  const gl = canvas.getContext('webgl2')
  const ext = gl.getExtension('WEBGL_debug_renderer_info')
  const gpu = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
  for (let i = 0; i < view; i++) document.querySelector('[data-action="10"]').click()
  let previous = await next()
  const held = state()
  if (held.mode !== 2 || held.view !== view || held.busy || held.notice || held.stage !== stage)
    throw Error('Encounter did not restore in the requested camera')
  document.querySelector('[data-action="1"]').click()
  // The kernel serializes immediately on resume, before the next simulation tick.
  if (JSON.stringify(words) !== localStorage.getItem(storage)) throw Error('Starting state drifted')
  // HP and hit counts are live typed-array views into WASM memory.
  const before = structuredClone(state())
  const warm = []
  const frames = []
  const first = performance.now()
  let start
  for (let i = 0; i < warmup + intervals; i++) {
    const t = await next()
    const s = state()
    const active =
      s.mode === 1 &&
      s.wave === 2 &&
      s.foe > 0 &&
      s.stage === stage &&
      s.view === view &&
      s.speed === 1 &&
      !s.busy &&
      !s.notice &&
      !document.hidden
    const row = {
      dt: t - previous,
      t,
      frame: s.frames,
      size: s.size,
      quality: s.quality,
      triangles: s.triangles,
      draws: s.calls,
      active,
      mode: s.mode,
      wave: s.wave,
      foe: s.foe,
      beat: s.beat,
    }
    if (i < warmup) warm.push(row)
    else frames.push(row)
    previous = t
    if (i === warmup - 1) start = performance.now()
  }
  const end = performance.now()
  return {
    gpu,
    agent: navigator.userAgent,
    dpr: devicePixelRatio,
    warmMs: start - first,
    wallMs: end - start,
    gl: gl.getError(),
    contextLost: gl.isContextLost(),
    before,
    warm,
    frames,
    after: state(),
  }
}

function summarize(data, width, height) {
  const { before, warm, frames, wallMs } = data
  const all = [...warm, ...frames]
  const sizes = [...new Set(frames.map((f) => f.size.join('×')))]
  const fullSize = sizes.length === 1 && sizes[0] === width + '×' + height
  const active = all.every((f) => f.active)
  const rendered = all.every(
    (f, i) => f.frame === before.frames + i + 1 && f.draws > 0 && f.triangles > 0 && f.dt > 0,
  )
  const times = frames.map((f) => f.dt).sort((a, b) => a - b)
  const p = (v) => times[Math.floor((times.length - 1) * v)]
  const fps = (1000 * times.length) / wallMs
  const rafFps = (1000 * times.length) / times.reduce((a, b) => a + b)
  const valid =
    active &&
    rendered &&
    !data.gl &&
    !data.contextLost &&
    !data.errors.length &&
    frames.length === intervals &&
    warm.length === warmup
  const budget = valid && fullSize && fps >= 0.98 * 60 && p(0.95) <= 1100 / 60 && p(0.99) <= 1500 / 60
  return {
    boss: before.boss,
    sizes,
    fullSize,
    active,
    rendered,
    valid,
    budget,
    fps,
    rafFps,
    p50: p(0.5),
    p95: p(0.95),
    p99: p(0.99),
    max: p(1),
    wallMs,
    frames: times.length,
    quality: [...new Set(frames.map((f) => f.quality))],
    foe: [before.foe, data.after.foe],
    gpu: data.gpu,
  }
}

const { encoded, htmlHash, wasmHash } = embedded()
const report = [],
  errors = []
const checks = {
  start,
  htmlHash,
  wasmHash,
  warmup,
  intervals,
  views,
  sizes,
  expected: 8 * views.length * sizes.length,
  target: { fps: 60, minWallFps: 58.8, maxP95ms: 1100 / 60, maxP99ms: 25 },
  report,
  errors,
}
const b = await browser()
async function run(fixture, view, width, height) {
  const { stage, words } = fixture
  const name = 'boss' + (stage + 1) + '-' + width + 'x' + height + '-' + views[view]
  const page = await b.newPage({ viewport: { width, height }, deviceScaleFactor: 1 })
  const issues = []
  page.on('pageerror', (e) => issues.push(e.message))
  page.on('console', (m) => {
    if (m.type() === 'error') issues.push(m.text())
  })
  try {
    await page.addInitScript(({ storage, words }) => localStorage.setItem(storage, JSON.stringify(words)), {
      storage,
      words,
    })
    await page.goto(preview.href)
    await page.waitForFunction(
      () =>
        document.body.dataset.settled && getComputedStyle(document.querySelector('#loading')).opacity === '0',
      null,
      { timeout: 60000 },
    )
    const data = await page.evaluate(sample, { stage, view, warmup, intervals, storage, words })
    // Keep readback and PNG encoding out of both the warm-up and timed sequence.
    await page.screenshot({ path: join(dir, name + '.png') })
    const screenshot = await page.evaluate(() => window.expedition.status())
    const result = { ...data, errors: issues, screenshot }
    write(name + '.json', result)
    const row = { name, stage, view: views[view], ...summarize(result, width, height) }
    report.push(row)
    if (!row.valid) errors.push({ name, issues, active: row.active, rendered: row.rendered, gl: data.gl })
    console.log(
      name,
      row.sizes.join('/'),
      row.fps.toFixed(2),
      'fps',
      row.p95.toFixed(2),
      'ms p95',
      row.p99.toFixed(2),
      'ms p99',
      row.valid ? (row.budget ? 'PASS' : 'MISS') : 'INVALID',
    )
  } catch (e) {
    errors.push({ name, message: e.message, issues })
    console.error(name, e.message)
  } finally {
    await page.close()
    write('checks.json', checks)
  }
}

try {
  const blank = await b.newPage()
  const fixtures = await blank.evaluate(encounters, encoded)
  await blank.close()
  write('fixtures.json', fixtures)
  for (const fixture of fixtures)
    for (const [width, height] of sizes)
      for (let view = 0; view < views.length; view++) await run(fixture, view, width, height)
  const unchanged = hash(readFileSync(fileURLToPath(preview))) === htmlHash
  if (!unchanged) errors.push({ message: 'The preview changed during the run' })
  checks.end = new Date().toISOString()
  checks.passed = report.filter((r) => r.budget).length
  console.log(checks.passed + '/' + checks.expected, 'at full resolution within the 60 FPS budget')
  if (errors.length || checks.passed !== checks.expected) process.exitCode = 1
} finally {
  write('checks.json', checks)
  await b.close()
}
