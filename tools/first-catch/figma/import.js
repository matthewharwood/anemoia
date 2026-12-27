// Run with the book constant written by tools/first-catch/book.py.
// Appends to the current page. Never update existing artwork in place.
const name = '112   /   First Catch   /   '
const slug = 'firstCatch112v1'
const ink = (hex) => ({
  r: parseInt(hex.slice(0, 2), 16) / 255,
  g: parseInt(hex.slice(2, 4), 16) / 255,
  b: parseInt(hex.slice(4), 16) / 255,
})
const fill = (hex) => [{ type: 'SOLID', color: ink(hex) }]
const compact = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, '')
const digits = (i) => (i < 10 ? '0' : '') + i
const nodes = [],
  fonts = {},
  art = {}
const guard = (ok, msg) => {
  if (!ok) throw Error(msg)
}
let titles = 0,
  paintings = 0,
  routes = 0,
  viaText = 0
async function typefaces() {
  const all = (await figma.listAvailableFontsAsync()).map((x) => x.fontName)
  for (const key of Object.keys(book.fonts)) {
    const [family, style] = book.fonts[key]
    const wanted = compact(family + style)
    const m =
      all.find((x) => compact(x.family + x.style) === wanted) ||
      all.find((x) => compact(x.family) === wanted && x.style === 'Regular')
    guard(m, 'Install ' + family + ' ' + style + ' to use this edition.')
    await figma.loadFontAsync(m)
    fonts[key] = m
  }
}
function rect(frame, o) {
  const r = figma.createRectangle()
  frame.appendChild(r)
  r.name = o.name
  r.resize(o.w, o.h)
  r.x = o.x
  r.y = o.y
  return r
}
function draw(f, o) {
  if (o.t === 't') {
    const n = figma.createText()
    f.appendChild(n)
    n.fontName = fonts[o.font]
    n.fontSize = o.size
    n.lineHeight = { unit: 'PIXELS', value: o.line }
    n.characters = o.s
    n.name = o.name
    n.textAlignHorizontal = o.align.toUpperCase()
    n.textAutoResize = 'WIDTH_AND_HEIGHT'
    if (n.width > o.w - 1) n.fontSize = (o.size * (o.w - 2)) / n.width
    n.textAutoResize = 'HEIGHT'
    n.resize(o.w, o.h)
    n.fills = fill(o.col)
    n.x = o.x
    n.y = o.y
    guard(n.height < o.h + 4, 'Text overflow on ' + f.name + ' / ' + o.name)
    titles++
  } else {
    const n = rect(f, o)
    if (o.t === 'i') {
      n.fills = [{ type: 'IMAGE', imageHash: art[o.key], scaleMode: 'FILL' }]
      paintings++
    } else n.fills = fill(o.col)
  }
}
async function jump(frame, link) {
  const ext = typeof link.to === 'string',
    dest = ext ? link.to : nodes[link.to - 1].id
  guard(
    ext
      ? /^https:\/\/drive\.google\.com\/file\/d\/[a-zA-Z0-9_-]+\/view$/.test(dest)
      : dest && dest !== frame.id,
    'Unexpected link',
  )
  if (
    typeof frame.createInteractionAsync === 'function' ||
    typeof frame.setReactionsAsync === 'function'
  ) {
    const hit = rect(frame, link)
    hit.name = 'Go to / ' + link.name
    hit.fills = [{ type: 'SOLID', color: ink('ffffff'), opacity: 0.001 }]
    const trigger = { type: 'ON_CLICK' }
    let result
    if (typeof hit.createInteractionAsync === 'function') {
      const action = ext
        ? { type: 'OPEN_URL', url: dest, openInNewTab: true }
        : { type: 'NAVIGATE_TO', destinationId: dest, transition: null }
      await hit.createInteractionAsync({ trigger, actions: [action] })
      result = (await hit.getInteractionsAsync())[0]
    } else {
      const action = ext
        ? { type: 'URL', url: dest, openInNewTab: true }
        : { type: 'NODE', navigation: 'NAVIGATE', destinationId: dest, transition: null }
      await hit.setReactionsAsync([{ trigger, actions: [action] }])
      result = hit.reactions[0]
    }
    const a = result && result.actions[0]
    guard(
      a && result.trigger.type === 'ON_CLICK' && (ext ? a.url === dest : a.destinationId === dest),
      'Bad interaction at ' + link.name,
    )
  } else {
    const text = frame.children.find(
      (n) =>
        n.type === 'TEXT' &&
        n.x + n.width / 2 >= link.x &&
        n.x + n.width / 2 < link.x + link.w &&
        n.y + n.height / 2 >= link.y &&
        n.y + n.height / 2 < link.y + link.h,
    )
    guard(text, 'No link anchor on ' + frame.name + ' / ' + link.name)
    text.setRangeHyperlink(0, text.characters.length, { type: ext ? 'URL' : 'NODE', value: dest })
    const href = text.getRangeHyperlink(0, text.characters.length)
    guard(href && href.value === dest, 'Missing text navigation at ' + link.name)
    viaText++
  }
  routes++
}
async function install() {
  const pg = figma.currentPage
  const prior = pg.children.filter((n) => n.type === 'FRAME' && n.name.indexOf(name) === 0)
  if (prior.length) {
    const complete =
      prior.length === book.pages.length &&
      book.pages.every((b) =>
        prior.some(
          (n) => n.name === name + digits(b.n) + '   /   ' + b.title && n.getPluginData(slug) === 'done',
        ),
      )
    guard(complete, 'A different edition occupies this page. No edits made.')
    pg.selection = [prior[0]]
    figma.viewport.scrollAndZoomIntoView(prior.slice(0, 2))
    figma.closePlugin('First Catch is already on this page.')
    return
  }
  await typefaces()
  for (const id of Object.keys(book.art))
    art[id] = figma.createImage(figma.base64Decode(book.art[id])).hash
  const flows = pg.flowStartingPoints.slice()
  const ref = pg.children.find((n) => n.type === 'FRAME' && /the fern snail/i.test(n.name))
  const y = ref ? ref.y : 0
  const x = pg.children.reduce((max, n) => Math.max(max, Math.round(n.x + n.width + 220)), 0)
  try {
    for (const b of book.pages) {
      const f = figma.createFrame()
      nodes.push(f)
      f.name = name + digits(b.n) + '   /   ' + b.title
      f.setPluginData(slug, 'adding')
      f.resize(1440, 900)
      f.x = x + ((b.n - 1) % 4) * 1552
      f.y = y + Math.floor((b.n - 1) / 4) * 1012
      f.fills = fill(b.bg)
      f.clipsContent = true
      for (const o of b.nodes) draw(f, o)
    }
    for (const b of book.pages) for (const l of b.links) await jump(nodes[b.n - 1], l)
    guard(nodes.length === 14 && routes === 71, 'Incomplete book')
    pg.flowStartingPoints = flows.concat([{ nodeId: nodes[0].id, name: '112   /   First Catch' }])
    guard(pg.flowStartingPoints.length === flows.length + 1, 'Flow was not saved')
    for (const f of nodes) f.setPluginData(slug, 'done')
    pg.selection = [nodes[0]]
    figma.viewport.scrollAndZoomIntoView(nodes.slice(0, 2))
    const summary =
      nodes.length +
      ' frames   ·   ' +
      paintings +
      ' pictures   ·   ' +
      titles +
      ' text layers   ·   ' +
      routes +
      ' links'
    figma.showUI(
      '<body style="font:15px/1.6 system-ui;background:#102f2c;color:#fef9ee;padding:16px;margin:0"><span style="color:#f0c783">ANEMOIA   /   112</span><h2 style="font:36px Georgia;margin:12px 0">First Catch</h2>' +
        summary +
        '<p>Page ' +
        pg.id +
        ' &nbsp; · &nbsp; Cover ' +
        nodes[0].id +
        ' &nbsp; · &nbsp; Index ' +
        nodes[1].id +
        '</p>' +
        (viaText ? 'Select the linked text in this edition.' : 'Select the cover and press Present.') +
        '</body>',
      { title: 'First Catch', width: 510, height: 244 },
    )
  } catch (e) {
    if (pg.flowStartingPoints.some((a) => nodes.some((f) => f.id === a.nodeId)))
      pg.flowStartingPoints = flows
    for (const f of nodes) if (!f.removed) f.remove()
    throw e
  }
}
install().catch((e) => figma.closePlugin('First Catch · ' + String(e.message || e)))
