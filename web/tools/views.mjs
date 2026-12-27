import { browser, page, out, url } from './chrome.mjs'
import { writeFileSync, mkdirSync } from 'node:fs'
const [key, w, h, list] = process.argv.slice(2)
const root = out + key + '/'
mkdirSync(root, { recursive: true })
const b = await browser()
try {
  const p = await page(b, Number(w), Number(h))
  await p.goto(url + '?qa&freeze')
  await p.waitForSelector('body[data-settled="true"]', { timeout: 60000 })
  for (const [name, [x, y, z, yaw, pitch, focus, aperture = 2, t = 12.2, now = t + 32.6]] of Object.entries(
    JSON.parse(list),
  )) {
    const image = await p.evaluate(
      ([p, t, now]) => {
        const lab = window.grove
        lab.sample(p, t, now)
        for (let i = 0; i < 9; i++) lab.draw()
        return document.querySelector('canvas').toDataURL('image/png').split(',')[1]
      },
      [[x, y, z, yaw, pitch, focus, aperture], t, now],
    )
    writeFileSync(root + name + '.png', Buffer.from(image, 'base64'))
  }
} finally {
  await b.close()
}
