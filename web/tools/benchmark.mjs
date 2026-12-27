import { browser, page, out, url } from './chrome.mjs'
import { writeFileSync } from 'node:fs'
const [name = 'grove', w = '1920', h = '1080', extra = '', seconds = '94'] = process.argv.slice(2)
const b = await browser()
try {
  const p = await page(b, Number(w), Number(h))
  await p.goto(url + '?qa&' + extra)
  await p.waitForSelector('body[data-settled="true"]', { timeout: 60000 })
  await p.keyboard.press('r')
  const raw = await p.evaluate(async (n) => {
    const gl = document.querySelector('canvas').getContext('webgl2')
    const gpu = gl.getExtension('WEBGL_debug_renderer_info')
    const meta = {
      gpu: gpu ? gl.getParameter(gpu.UNMASKED_RENDERER_WEBGL) : 'unavailable',
      load: performance.now(),
      agent: navigator.userAgent,
    }
    let last = 0,
      first = 0
    const frames = []
    await new Promise((resolve) => {
      const sample = (t) => {
        const s = window.grove.status()
        if (last) frames.push([s.now, t - last, s.triangles, s.passes, s.phase, s.size])
        if (!last) first = performance.now()
        last = t
        if (s.now < n) requestAnimationFrame(sample)
        else resolve()
      }
      requestAnimationFrame(sample)
    })
    return {
      meta: { ...meta, wallMs: performance.now() - first },
      frames,
      end: window.grove.status(),
      gl: gl.getError(),
    }
  }, Number(seconds))
  writeFileSync(out + name + '.json', JSON.stringify(raw))
  console.log(raw.meta, raw.end)
  function metrics(frames) {
    const ms = frames.map((x) => x[1]).sort((a, b) => a - b)
    const p = (a) => ms[Math.floor((ms.length - 1) * a)]?.toFixed(2)
    const fps = (1000 * ms.length) / ms.reduce((a, b) => a + b, 0)
    const average = (i) => Math.round(frames.reduce((a, x) => a + x[i], 0) / frames.length)
    return {
      n: ms.length,
      fps: fps.toFixed(1),
      p50: p(0.5),
      p95: p(0.95),
      p99: p(0.99),
      max: p(1),
      tri: average(2),
      draws: average(3),
    }
  }
  const bins = [
    ['All', 0, 1000],
    ['Grove', 0, 6],
    ['Frond', 6, 15],
    ['Turn', 15, 26],
    ['Snail', 26, 32.7],
    ['Seal', 32.7, 36.4],
    ['Steps', 36.4, 43],
    ['Greet', 43, 50],
    ['Borrow', 50, 57.2],
    ['Follow', 57.2, 68.5],
    ['Catch', 68.5, 73.3],
    ['Return', 73.3, 84],
    ['Reward', 84, 1000],
  ]
  console.table(
    Object.fromEntries(
      bins
        .filter(([, lo]) => lo < Number(seconds))
        .map(([name, lo, hi]) => [name, metrics(raw.frames.filter((x) => x[0] >= lo && x[0] < hi))]),
    ),
  )
  const sizes = Array.from(new Set(raw.frames.map((f) => f[5].join('×'))))
  const wallFps = (1000 * raw.frames.length) / raw.meta.wallMs
  console.log('Canvas sizes', sizes, 'wall fps', wallFps.toFixed(2))
  if (raw.gl !== 0) throw Error('WebGL error ' + raw.gl)
  if (Number(seconds) >= 45 && (raw.end.phase !== 'greeting' || raw.end.entries !== 1))
    throw Error('The camera missed the encounter')
  if (Number(seconds) >= 93 && raw.end.lesson !== 'complete') throw Error('The reward was missed')
  if (process.env.TARGET_FPS) {
    const target = Number(process.env.TARGET_FPS)
    const all = metrics(raw.frames)
    if (wallFps < target * 0.98 || Number(all.p95) > 1100 / target || Number(all.p99) > 1500 / target)
      throw Error('Missed frame budget for ' + target + ' fps')
  }
} finally {
  await b.close()
}
