// Capture the source game's own camera poses (24 Hz indices from tools/checkpoints.py).
import { page, browser, url, out } from './chrome.mjs'
import { mkdirSync, writeFileSync } from 'node:fs'
const [name = 'grade', ...ids] = process.argv.slice(2)
const folder = out + name + '/'
mkdirSync(folder, { recursive: true })
const b = await browser()
try {
  const p = await page(b, 720, 1280)
  await p.goto(url + '?qa&record&tour')
  await p.waitForSelector('body[data-settled="true"]', { timeout: 45000 })
  for (const id of ids.map(Number)) {
    const jpg = await p.evaluate((id) => {
      const lab = window.grove
      lab.tick(Math.round(id * 5 - lab.status().now * 120))
      lab.cut()
      for (let i = 0; i < 10; i++) lab.draw()
      return lab.renderer.domElement.toDataURL('image/png').split(',')[1]
    }, id)
    writeFileSync(folder + 'ref-' + String(id).padStart(3, '0') + '.png', Buffer.from(jpg, 'base64'))
  }
} finally {
  await b.close()
}
