import { browser, page, out, url } from './chrome.mjs'
import { mkdirSync, writeFileSync } from 'node:fs'
const [name = 'sequence', w = '1080', h = '1920', sets = '', extra = ''] = process.argv.slice(2)
const root = out + name + '/'
mkdirSync(root, { recursive: true })
const b = await browser()
try {
  const p = await page(b, Number(w), Number(h))
  await p.goto(url + '?qa&record&tour&' + extra)
  await p.waitForSelector('body[data-settled="true"]', { timeout: 60000 })
  const moments =
    sets === ''
      ? [
          0, 5.2, 9.5, 13, 18, 20, 22.5, 24, 25.5, 27, 29, 32, 33.04, 33.45, 33.8, 34.16, 34.7, 35.1, 35.56,
          35.96, 36.58, 37.25, 37.95, 38.7, 39.3, 40, 40.85, 41.52, 42.31, 43, 43.7, 44.8,
        ]
      : sets.split(',').map(Number)
  const stats = []
  for (const t of moments) {
    const [s, image] = await p.evaluate((t) => {
      const lab = window.grove
      const d = Math.round(120 * (t - lab.status().now))
      if (d < 0) throw Error('Time must advance')
      if (d > 15) {
        lab.tick(d - 15)
        lab.cut()
      }
      for (let i = 0; i < Math.min(15, d); i += 3) {
        lab.tick(Math.min(3, d - i))
        lab.draw()
      }
      lab.draw()
      return [lab.status(), document.querySelector('canvas').toDataURL('image/png').split(',')[1]]
    }, t)
    stats.push(s)
    writeFileSync(
      root +
        Math.round(t * 100)
          .toString()
          .padStart(4, '0') +
        '.png',
      Buffer.from(image, 'base64'),
    )
  }
  writeFileSync(root + 'flight.json', JSON.stringify(stats, null, 2))
} finally {
  await b.close()
}
