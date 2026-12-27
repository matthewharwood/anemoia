import { chromium } from 'playwright'
import { fileURLToPath } from 'node:url'
import { mkdirSync } from 'node:fs'
export const out = fileURLToPath(new URL('../playtest/', import.meta.url))
mkdirSync(out, { recursive: true })
export const url = process.env.GROVE_URL ?? 'http://127.0.0.1:5173/'
export async function browser() {
  const args = [
    '--enable-gpu',
    '--ignore-gpu-blocklist',
    '--no-first-run',
    ...(process.platform === 'darwin' ? ['--use-angle=metal'] : []),
    '--disable-background-timer-throttling',
    '--disable-renderer-backgrounding',
    '--disable-backgrounding-occluded-windows',
  ]
  if (process.env.UNLIMITED) args.push('--disable-frame-rate-limit', '--disable-gpu-vsync')
  return chromium.launch({ channel: 'chrome', headless: true, args })
}
export async function page(b, width, height) {
  const page = await b.newPage({ viewport: { width, height }, deviceScaleFactor: 1 })
  page.on('pageerror', (e) => console.error(e))
  page.on('console', (msg) => {
    if (msg.type() !== 'debug') console.log(msg.text().slice(0, 1800))
  })
  return page
}
