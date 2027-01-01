// Build after Vite. Use only production game assets, never a recording,
// source art, original sculpts, private URLs or absolute filesystem paths.
import { mkdirSync, readFileSync, readdirSync, writeFileSync, statSync } from 'node:fs'
import { extname, resolve, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const root = fileURLToPath(new URL('../dist/', import.meta.url))
const target = process.argv.slice(2).find((arg) => arg !== '--expedition')
const output = target
  ? resolve(target)
  : fileURLToPath(new URL('../../output/first-catch/Anemoia.html', import.meta.url))
const mime = {
  '.bin': 'application/octet-stream',
  '.webp': 'image/webp',
  '.glb': 'model/gltf-binary',
  '.ogg': 'audio/ogg',
  '.mp3': 'audio/mpeg',
  '.wasm': 'application/wasm',
}
const text = (name) => readFileSync(root + name, 'utf8')
let html = text('index.html')
// Use a marked copy only when explicitly requested for an Expedition preview.
if (process.argv.includes('--expedition')) html = html.replace('<body>', '<body data-expedition>')
let blocks = [],
  scripts = 0,
  styles = 0
for (const group of ['grove', 'stop', 'arcade']) {
  for (const name of readdirSync(root + group).sort()) {
    if (name.startsWith('.')) continue
    const type = mime[extname(name)],
      path = './' + group + '/' + name
    if (!type || !/^[A-Za-z0-9_.-]+$/.test(name)) throw Error('Unexpected asset ' + path)
    const data = readFileSync(root + path).toString('base64')
    blocks.push('<script id="asset:' + path + '" type="' + type + '">' + data + '</script>')
  }
}
const notice = text('NOTICES.txt').replaceAll('--', '—')
html = html
  .replace(/<link\b[^>]*rel="stylesheet"[^>]*href="([^"]+)"[^>]*>/g, (_, path) => {
    styles++
    return '<style>' + text(path).replace(/<\/style/gi, '<\\/style') + '</style>'
  })
  .replace(/<script\b[^>]*type="module"[^>]*src="([^"]+)"[^>]*>\s*<\/script>/g, (_, path) => {
    scripts++
    return '<script type="module">' + text(path).replace(/<\/script/gi, '<\\/script') + '</script>'
  })
  .replace('</body>', () => blocks.join('\n') + '\n<!--\n' + notice + '\n-->\n</body>')
if (styles !== 1 || scripts !== 1 || /\bsrc="\.\/assets\//.test(html))
  throw Error('Check the Vite output layout')
mkdirSync(dirname(output), { recursive: true })
writeFileSync(output, html)
console.log(output, blocks.length, 'embedded assets,', (statSync(output).size / 1e6).toFixed(1), 'MB')
