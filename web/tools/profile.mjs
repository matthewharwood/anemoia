import { browser, page, url } from './chrome.mjs'
const b = await browser()
try {
  const p = await page(b, 1920, 1080)
  await p.goto(url + '?qa&record&tour')
  await p.waitForSelector('body[data-settled=true]')
  const samples = await p.evaluate(() => {
    const { grove, draw, tick, renderer, status } = window.grove
    const gl = renderer.getContext()
    const extra = gl.getExtension('EXT_disjoint_timer_query_webgl2')
    let cats = {}
    const tally = function (o, g, s) {
      const n = Math.min(g.index?.count ?? g.attributes.position.count, g.drawRange.count) / 3
      const count = g.isInstancedBufferGeometry ? g.instanceCount : o.isInstancedMesh ? o.count : 1
      const name = s
        ? 'shadow'
        : o.name
            .split('-')
            .slice(0, 2)
            .join('-')
            .replace(/.*wood.*/, 'wood')
            .replace(/.*leaves.*/, 'leaves')
            .replace(/.*rosette.*/, 'fronds')
            .replace(/.*sorrel.*/, 'sorrel')
      const tag = s
        ? name
        : o.name.startsWith('grass')
          ? name
          : o.name.startsWith('fern-')
            ? name
            : o.parent === grove.root
              ? name
              : 'visitors'
      cats[tag] = (cats[tag] ?? 0) + Math.round(n * count)
    }
    grove.root.parent.traverse((o) => {
      if (!o.isMesh) return
      const before = o.onBeforeRender,
        shadow = o.onBeforeShadow
      o.onBeforeRender = (...args) => {
        before.apply(o, args)
        tally(o, args[3], false)
      }
      o.onBeforeShadow = (...args) => {
        shadow.apply(o, args)
        tally(o, args[4], true)
      }
    })
    return [0, 9, 19, 28, 34, 37, 44].map((t) => {
      tick(Math.round((t - status().now) * 120))
      cats = {}
      draw()
      return { time: t, total: status().triangles, ...cats, driver: !!extra }
    })
  })
  console.table(samples)
} finally {
  await b.close()
}
