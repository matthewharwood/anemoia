import { browser, page, out, url } from './chrome.mjs'
const [name = 'grove', pose = '', w = '720', h = '1280', extra = ''] = process.argv.slice(2)
const b = await browser()
try {
  const p = await page(b, Number(w), Number(h))
  await p.goto(url + '?freeze&pose=' + pose + '&' + extra)
  try {
    await p.waitForSelector('body[data-settled="true"]', { timeout: 45000 })
  } catch (e) {
    console.log(await p.locator('body').innerText())
    throw e
  }
  await p.screenshot({ path: out + name + '.png', animations: 'disabled' })
} finally {
  await b.close()
}
