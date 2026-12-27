// Play the single camera route through the real 120 Hz simulation. Render
// the requested inspection frames, leaving previous takes intact.
import { browser, url } from '../chrome.mjs'
import { fileURLToPath } from 'node:url'
import { mkdirSync, writeFileSync } from 'node:fs'
const work = fileURLToPath(new URL('../../../tmp/first-catch/', import.meta.url))
const [folder, dim, ...times] = process.argv.slice(2)
const [width, height] = dim.split('x').map(Number)
const b = await browser()
try {
  const p = await b.newPage({ viewport: { width, height } })
  mkdirSync(work + folder, { recursive: true })
  const errors = []
  p.on('pageerror', (e) => {
    errors.push(e.message)
    console.error(e.message.slice(0, 550))
  })
  p.on('console', (m) => {
    if (m.type() === 'error' || m.text().includes('GL_INVALID')) {
      errors.push(m.text())
      if (errors.length < 4) console.log(m.text().slice(-1200))
    }
  })
  await p.goto(url + '?qa&tour&record')
  await p.waitForFunction(
    () =>
      document.body.dataset.settled === 'true' ||
      document.getElementById('status')?.textContent.includes('Error'),
    null,
    { timeout: 18000 },
  )
  const stamps = []
  for (const item of times) {
    const time = Number(item)
    const state = await p.evaluate(
      ({ time, samples }) => {
        const l = window.grove
        let steps = Math.round((time - l.walk.now) * 120)
        if (steps < 0) {
          l.reset(true)
          steps = Math.round(time * 120)
        }
        l.tick(steps)
        for (let k = 0; k < samples; k++) l.draw()
        const s = l.status(),
          cam = l.camera,
          objs = l.objects
        const uv = (v) =>
          v
            .clone()
            .project(cam)
            .toArray()
            .slice(0, 2)
            .map((z) => +z.toFixed(3))
        const to = (v) => v.toArray().map((z) => +z.toFixed(3))
        return {
          t: s.now,
          phase: s.phase,
          stage: s.lesson,
          eye: s.eye,
          face: [s.yaw, s.pitch],
          target: s.targets,
          rose: uv(objs.rose.position),
          full: to(objs.rose.position),
          mint: uv(objs.mint.position),
          wing: uv(objs.insect),
          bug: to(objs.insect),
          right: uv(objs.right.root.position),
          foot: objs.legs.steps,
          said: s.line,
        }
      },
      { time, samples: Number(process.env.SAMPLES || 8) },
    )
    stamps.push(state)
    await p.screenshot({ path: work + folder + '/' + item + '.jpg', quality: 96 })
    if (errors.length) break
  }
  writeFileSync(work + folder + '/inspect.json', JSON.stringify(stamps, null, 2))
  console.log(
    times.length,
    'frames',
    errors.length,
    'errors',
    await p.evaluate(() => window.grove.lesson.record.map((e) => e.event + ':' + e.at.toFixed(2))),
  )
  if (errors.length) process.exitCode = 1
} finally {
  await b.close()
}
