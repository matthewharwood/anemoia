import { fileURLToPath } from 'node:url'
import sharp from 'sharp'
import { mkdirSync, copyFileSync } from 'node:fs'
const root = fileURLToPath(new URL('../../', import.meta.url))
const dst = root + 'web/public/stop/'
mkdirSync(dst, { recursive: true })
for (const [atlas, tiles] of Object.entries({
  materials: ['oak', 'velvet', 'linen', 'brass'],
  finishes: ['grain', 'pores', 'silk', 'nacre'],
})) {
  const src = root + 'art/encounter/' + atlas + '.png'
  const { width, height } = await sharp(src).metadata()
  const w = Math.floor(width / 2),
    h = Math.floor(height / 2)
  for (const [i, name] of tiles.entries()) {
    const scan = sharp(src).extract({
      left: (i % 2) * w + 3,
      top: Math.floor(i / 2) * h + 3,
      width: w - 6,
      height: h - 6,
    })
    await scan.webp({ quality: 94 }).toFile(dst + name + '.webp')
  }
}
for (const id of [3, 4, 5, 6]) copyFileSync(root + 'atlas/sound/' + id + '.mp3', dst + id + '.mp3')
for (const id of [1, 2, 3])
  copyFileSync(root + 'assets/sounds/room' + id + '.ogg', dst + 'wood' + id + '.ogg')
