// Exercise placement and destinations without touching an open document.
import fs from 'node:fs'
import vm from 'node:vm'
import assert from 'node:assert/strict'
const path = new URL('../../../output/reels/112/first-catch/figma/', import.meta.url)
const js = fs.readFileSync(new URL('code.js', path), 'utf8')
const book = JSON.parse(fs.readFileSync(new URL('layout.json', path)))
const ntext = book.pages.flatMap((p) => p.nodes).filter((n) => n.t === 't').length
for (const mode of ['modern', 'legacy', 'text', 'fail']) {
  let id = 1
  const currentPage = {
    id: '12:1',
    children: [{ id: '1:9', type: 'FRAME', name: 'Original', x: 0, width: 1440 }],
    flowStartingPoints: [{ nodeId: '1:9', name: 'Original' }],
  }
  const finish = []
  function create(type) {
    const data = {}
    const node = {
      type,
      id: '12:' + ++id,
      children: [],
      width: 0,
      height: 0,
      appendChild(n) {
        this.children.push(n)
      },
      resize(w, h) {
        this.width = w
        this.height = h
      },
      getPluginData: (key) => data[key],
      setPluginData: (k, v) => {
        data[k] = v
      },
      remove() {
        this.removed = true
        currentPage.children = currentPage.children.filter((f) => f !== this)
      },
      setRangeHyperlink(i, j, x) {
        this.href = x
      },
      getRangeHyperlink() {
        return this.href
      },
    }
    if (mode === 'modern' || mode === 'fail') {
      node.createInteractionAsync = async (r) => {
        if (mode === 'fail' && id > 5) throw Error('forced failure')
        node.actions = [r]
      }
      node.getInteractionsAsync = async () => node.actions
    } else if (mode === 'legacy') {
      node.setReactionsAsync = async (r) => {
        node.reactions = r
      }
    }
    if (type === 'FRAME') currentPage.children.push(node)
    return node
  }
  const figma = {
    currentPage,
    viewport: { scrollAndZoomIntoView() {} },
    listAvailableFontsAsync: async () =>
      Object.values(book.fonts).map(([family, style]) => ({ fontName: { family, style } })),
    createFrame: () => create('FRAME'),
    createText: () => create('TEXT'),
    createRectangle: () => create('RECTANGLE'),
    loadFontAsync: async () => {},
    base64Decode: (s) => Buffer.from(s, 'base64'),
    createImage: (b) => {
      assert.deepEqual([b[0], b[1]], [255, 216])
      return { hash: b.length + '' }
    },
    closePlugin: (m) => finish.push(m),
    showUI: (html) => finish.push(html),
  }
  await vm.runInNewContext(js, { figma })
  if (mode === 'fail') {
    assert.match(finish[0], /forced failure/)
    assert.equal(currentPage.children.length, 1)
    assert.equal(currentPage.flowStartingPoints.length, 1)
    continue
  }
  assert.match(finish[0], /14 frames/)
  assert.match(finish[0], /71 links/)
  assert.equal(currentPage.children.length, 15)
  assert.equal(currentPage.flowStartingPoints.length, 2)
  assert.equal(currentPage.flowStartingPoints[0].name, 'Original')
  const children = currentPage.children.slice(1)
  const all = children.flatMap((n) => n.children)
  assert.equal(all.filter((n) => n.type === 'TEXT').length, ntext)
  const known = new Set(children.map((n) => n.id))
  const destination = (o) => {
    const q = o.href || o.actions?.[0]?.actions?.[0] || o.reactions?.[0]?.actions?.[0]
    return q?.value || q?.url || q?.destinationId
  }
  let count = 0
  for (let i = 0; i < 14; i++) {
    const want = book.pages[i].links.map((l) => (typeof l.to === 'string' ? l.to : children[l.to - 1].id))
    const got = children[i].children.map(destination).filter(Boolean)
    assert.deepEqual(got.sort(), want.sort(), String(i + 1))
    count += got.length
    for (const dest of got) assert.ok(known.has(dest) || dest.startsWith('https://drive.google.com/'))
  }
  assert.equal(count, 71)
  await vm.runInNewContext(js, { figma })
  assert.match(finish[1], /already on this page/)
  assert.equal(currentPage.children.length, 15)
  assert.equal(currentPage.flowStartingPoints.length, 2)
  console.log(
    mode,
    known.size,
    'frames,',
    ntext,
    'text layers,',
    count,
    'targets. Rerun preserved the existing nodes.',
  )
}
console.log('Import and rollback checks passed.')
