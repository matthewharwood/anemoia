import * as T from 'three'
import { FullScreenQuad } from 'three/addons/postprocessing/Pass.js'
import type { Walk } from '../game/walk.ts'
import { guide, type Lesson, type Pick } from '../game/lesson.ts'
import { box, type Pixel, type Picking } from '../game/picking.ts'
import { clamp, smooth } from '../game/math.ts'
import speech from '../../../assets/encounters/first-catch/speech.json' with { type: 'json' }

type Ctx = CanvasRenderingContext2D
const ivory = '#fff7dd',
  brass = '#ffde93',
  sage = '#a7f5cb',
  rose = '#ffb4b8'
const wood = 'Wood, "PP Woodland", Baskerville, Georgia, serif'
const mark = 'Mark, "PP Fraktion Mono", Menlo, monospace'
const tau = 2 * Math.PI
function disc(g: Ctx, x: number, y: number, r: number, fill?: string, stroke?: string, width = 1) {
  g.beginPath()
  g.arc(x, y, r, 0, tau)
  if (fill) {
    g.fillStyle = fill
    g.fill()
  }
  if (stroke) {
    g.strokeStyle = stroke
    g.lineWidth = width
    g.stroke()
  }
}
function path(g: Ctx, data: string, fill?: string, stroke?: string, w = 1) {
  const p = new Path2D(data)
  if (fill) {
    g.fillStyle = fill
    g.fill(p)
  }
  if (stroke) {
    g.lineWidth = w
    g.strokeStyle = stroke
    g.stroke(p)
  }
}
function star(g: Ctx, x: number, y: number, r: number, fill: string) {
  g.save()
  g.translate(x, y)
  g.scale(r, r)
  path(g, 'M0 -1 Q.1 -.12 .81 0 Q.1 .12 0 1 Q-.1 .12 -.81 0 Q-.1 -.12 0 -1', fill)
  g.restore()
}
function jar(g: Ctx, full: boolean, gift: boolean) {
  const band = gift ? sage : rose
  path(
    g,
    'M-6 -9 Q-6 -7 -8 -5 Q-9 -4 -9 0 V10 Q-9 13 -5 13 H5 Q9 13 9 10 V0 Q9 -4 8 -5 Q6 -7 6 -9Z',
    '#fff7dd1a',
    ivory,
    1.26,
  )
  path(g, 'M-7 -12H7 V-9H-7Z M-5 10H5', undefined, brass, 1.33)
  path(g, 'M-6 -9 C-15 -14 -16 -6 -6 -8 C1 -15 3 -8 -6 -8 M-7 -8L-12 -1 M-6 -8L-5 -3', band, band, 1.37)
  if (full) {
    path(g, 'M0 3Q-8 -4 -6 2 Q-6 5 -3 5 Q-5 9 0 5 Q5 9 3 5 Q6 5 6 2 Q8 -4 0 3', '#ffb654', brass, 0.65)
    disc(g, -4, 1, 0.94, ivory)
    disc(g, 4, 1, 0.94, ivory)
  } else star(g, 4, -1, 2.19, ivory)
}

function pocket(g: Ctx, item: Lesson['item'], message: string, active: boolean) {
  const selected = item === 'selected',
    full = item === 'occupied',
    gift = item === 'mint'
  g.save()
  const fog = g.createLinearGradient(0, 0, 0, 135)
  fog.addColorStop(0, '#10190fa9')
  fog.addColorStop(1, '#0e160f00')
  g.fillStyle = fog
  g.shadowColor = '#0b1009b9'
  g.shadowBlur = 13
  g.shadowOffsetY = 3
  const x = 93,
    y = 66
  disc(g, x - 48, y, 18, '#172122d1', '#fff0c789', 0.8)
  disc(g, x + 48, y, 18, '#172122c1', '#fff0c77a', 0.8)
  disc(g, x, y, 25, '#121e20e8', selected || active ? brass : ivory, 1.2)
  g.shadowBlur = 0
  g.shadowOffsetY = 0
  path(g, 'M63 66L69 66M117 66L123 66', undefined, brass, 0.92)
  g.save()
  g.translate(x - 48, y)
  disc(g, -1, -2, 6.3, '#dda3ba22', ivory, 1.15)
  disc(g, -1, -2, 4.7, undefined, '#f8c090bb', 0.67)
  path(g, 'M3.4 3L8 9M-4 -2Q-3 -5 0 -5', undefined, ivory, 1.2)
  g.restore()
  star(g, x + 48, y, 3.4, '#fff1cf82')
  if (selected || active) {
    disc(g, x, y, 28, undefined, selected ? brass : '#fff1d1ad', 0.88)
    star(g, x, y - 28, 4.5, brass)
    star(g, x, y + 28, 4.5, brass)
  }
  g.translate(x, y)
  jar(g, full, gift)
  g.restore()
  if (message) {
    g.shadowBlur = 11
    g.shadowColor = '#100a06'
    g.shadowOffsetY = 1
    g.fillStyle = ivory
    g.font = '16px ' + wood
    g.textAlign = 'center'
    g.lineWidth = 2.25
    g.strokeStyle = '#17241585'
    g.strokeText(message, x, 116)
    g.fillText(message, x, 116)
  }
}

function subtitle(g: Ctx, name: string, text: string, w: number) {
  const gradient = g.createLinearGradient(0, 0, 0, 157)
  gradient.addColorStop(0, 'rgba(10,14,10,0)')
  gradient.addColorStop(0.54, 'rgba(10,15,10,.45)')
  gradient.addColorStop(1, 'rgba(9,15,10,.49)')
  g.fillStyle = gradient
  g.fillRect(0, 0, w, 162)
  g.textAlign = 'center'
  g.shadowColor = '#100d0a'
  g.shadowOffsetY = 2
  g.shadowBlur = 8
  g.font = '20px ' + wood
  let rows = [text]
  if (g.measureText(text).width > w - 62) {
    const divider = text.match(/[.?!] /)
    const i =
      divider?.index !== undefined
        ? divider.index + 2
        : text.lastIndexOf(' ', Math.ceil(text.length * 0.65)) + 1
    rows = [text.slice(0, i).trim(), text.slice(i)]
  }
  const top = rows.length > 1 ? 64 : 82
  g.save()
  g.fillStyle = brass
  g.font = '10px ' + mark
  g.letterSpacing = '2.3px'
  const actor = name.toUpperCase()
  g.fillText(actor, w / 2 + 1, top - 1)
  const r = g.measureText(actor).width * 0.5 + 11
  star(g, w / 2 - r, top - 5, 2.5, brass)
  star(g, w / 2 + r, top - 5, 2.5, brass)
  g.restore()
  g.fillStyle = ivory
  for (let i = 0; i < rows.length; i++) {
    g.lineWidth = 2.8
    g.strokeStyle = '#1b170f61'
    g.strokeText(rows[i], w * 0.5, top + 27 + i * 24, w - 43)
    g.fillText(rows[i], w * 0.5, top + 27 + i * 24, w - 43)
  }
}

function pointer(g: Ctx, arrow: boolean, dot: boolean) {
  g.save()
  g.translate(38, 38)
  g.shadowColor = '#241714ee'
  g.shadowBlur = 6
  g.shadowOffsetY = 1.3
  if (arrow) {
    path(g, 'M0 0L5.5 21.5L9.4 14L17.5 12Z', ivory, '#3b2d21', 1.2)
    path(g, 'M4.4 6.2L8.4 12.1L6.2 15Z', '#d3a35b')
  } else if (dot) disc(g, 0, 0, 2.28, ivory, '#302d1b', 0.9)
  else {
    disc(g, 0, 0, 22, undefined, ivory, 1.18)
    star(g, 0, -22, 3.68, brass)
    star(g, 0, 22, 3.68, brass)
  }
  g.restore()
}

/** Separate, cached sRGB plates keep pointer travel and fades cheap. Only
 * one small texture changes at the start of a spoken line or item swap. */
class Plate {
  private canvas = document.createElement('canvas')
  private map = new T.CanvasTexture(this.canvas)
  private stamp = ''
  private uniform = { sheet: { value: this.map }, alpha: { value: 1 }, rect: { value: new T.Vector4() } }
  private quad = new FullScreenQuad(
    new T.ShaderMaterial({
      transparent: true,
      depthTest: false,
      depthWrite: false,
      uniforms: this.uniform,
      vertexShader: `varying vec2 st;uniform vec4 rect;
   void main(){st=uv;gl_Position=vec4(rect.xy+uv*rect.zw,0.,1.);}`,
      fragmentShader: `varying vec2 st;uniform float alpha;uniform sampler2D sheet;
   void main(){if(max(st.x,st.y)>1.)discard;vec4 p=texture2D(sheet,st);gl_FragColor=vec4(p.rgb,p.a*alpha);}`,
    }),
  )
  constructor() {
    this.map.minFilter = T.LinearFilter
    this.map.generateMipmaps = false
  }
  clear() {
    this.stamp = ''
  }
  cache(key: string, w: number, h: number, paint: (g: Ctx) => void) {
    if (this.stamp === key) return
    this.stamp = key
    const d = Math.min(3.2, 4096 / w)
    const width = Math.ceil(w * d),
      height = Math.ceil(h * d)
    // WebGL2's immutable texture storage cannot be resized with TexSubImage.
    // Release its storage before changing the caption surface on rotation.
    if (width !== this.canvas.width || height !== this.canvas.height) this.map.dispose()
    this.canvas.width = width
    this.canvas.height = height
    const g = this.canvas.getContext('2d')!
    g.scale(d, d)
    g.lineCap = 'round'
    g.lineJoin = 'round'
    paint(g)
    this.map.needsUpdate = true
  }
  show(r: T.WebGLRenderer, x: number, y: number, w: number, h: number, alpha: number) {
    if (alpha < 0.002) return
    this.uniform.alpha.value = alpha
    this.uniform.rect.value.set(
      (x * 2) / innerWidth - 1,
      1 - ((y + h) * 2) / innerHeight,
      (w * 2) / innerWidth,
      (h * 2) / innerHeight,
    )
    this.quad.render(r)
  }
}

export class Pocket {
  private pocket = new Plate()
  private talk = new Plate()
  private arrow = new Plate()
  private ripple = new Plate()
  private title = new Plate()
  private spots = new Map<Pick, Pixel>()
  private picks: Picking
  private captions = true
  private fonts: Promise<void>
  constructor(picks: Picking) {
    this.picks = picks
    this.ripple.cache('ring', 76, 76, (g) => pointer(g, false, false))
    this.fonts = Promise.allSettled([document.fonts.load('18px Wood'), document.fonts.load('10px Mark')])
      .then(() => {
        for (const p of [this.pocket, this.talk, this.title]) p.clear()
      })
    this.setCC(!new URLSearchParams(location.search).has('clean'))
  }
  private caption(actor: string, text: string, width: number, height: number, scale: number) {
    const size = width / scale
    this.talk.cache(actor + '-' + text + width + '-' + height, size, 161, (g) =>
      subtitle(g, actor, text, size),
    )
  }
  async warm(r: T.WebGLRenderer) {
    this.ripple.show(r, 0, 0, 62, 62, 0.1)
    if (!this.captions) return
    // The first full-size text raster and upload used to land mid-greeting.
    // Use the final viewport even though the warm-up canvas is only 240 × 160.
    await this.fonts
    const { actor, text } = speech[0]
    this.caption(actor, text, innerWidth, innerHeight, box(innerWidth, innerHeight).scale)
    this.talk.show(r, -2, -2, 1, 1, 1)
  }
  reset() {
    this.spots.clear()
  }
  setCC(enabled = !this.captions) {
    this.captions = enabled
    const button = document.getElementById('cc')!
    button.setAttribute('aria-pressed', String(enabled))
    button.querySelector('b')!.textContent = enabled ? 'On' : 'Off'
  }
  draw(r: T.WebGLRenderer, w: Walk, l: Lesson) {
    const picks = this.picks,
      width = innerWidth,
      height = innerHeight
    picks.refresh(width, height)
    const lock = !!document.pointerLockElement
    const hover = picks.hit(picks.pointer)
    r.domElement.classList.toggle('target', !!hover && !w.replay)
    const { scale } = box(width, height)
    const saved = r.autoClear
    r.autoClear = false
    const now = w.now,
      line = l.speech
    if (line.text && this.captions) {
      const a = Math.min(smooth(0, 0.096, line.at), smooth(0, 0.13, line.duration - line.at))
      this.caption(line.actor, line.text, width, height, scale)
      this.talk.show(r, 0, height - 161 * scale, width, 161 * scale, a)
    }
    if (l.item !== 'clear') {
      const age = l.age,
        key = l.item
      const full = key === 'occupied',
        mint = key === 'mint'
      const hoverPocket = hover?.target.id === 'pocket'
      const naming =
        picks.until > now
          ? picks.hint
          : full
            ? 'Copper butterfly'
            : mint
              ? 'Empty jar'
              : key === 'selected'
                ? 'Jar selected'
                : 'Borrowed jar'
      const label =
        (l.stage !== 'returning' && age < 3.1) || hoverPocket || picks.until > now || key === 'rose'
          ? naming
          : ''
      const opening = key === 'rose' || mint
      // When the filled item is already in hand the visitor needs
      // a clear view of Venn's eyes and her receiving hand.
      const handoff = w.replay ? 1 - smooth(78.36, 80.25, now) : 1
      const a =
        (opening ? smooth(0, 0.33, age) : 1) *
        (l.stage === 'returning' ? 1 - smooth(0.46, 1.41, age) : 1) *
        (full ? handoff : 1)
      this.pocket.cache([key, label, hoverPocket].join('/'), 189, 135, (g) =>
        pocket(g, key, label, hoverPocket),
      )
      this.pocket.show(r, 0, (-12 + 12 * a) * scale, 189 * scale, 135 * scale, a)
    }
    const dot = (x: number, y: number, z: number, a: number, tip: boolean) => {
      const s = z * scale
      if (tip) this.arrow.cache(String(lock), 76, 76, (g) => pointer(g, !lock, lock))
      ;(tip ? this.arrow : this.ripple).show(r, x - 38 * s, y - 38 * s, 76 * s, 76 * s, a)
    }
    const click = (p: Pixel, d: number) => {
      if (d >= 0 && d < 0.597)
        dot(p.x, p.y, 0.32 + 0.87 * smooth(0, 0.583, d), 1 - smooth(0.136, 0.597, d), false)
    }
    if (w.replay) {
      for (const cue of guide) {
        const d = now - cue.at
        if (d < -1.715 || d > 0.78) continue
        const found = picks.find(cue.id)
        if (found) this.spots.set(cue.id, { x: found.x, y: found.y })
        const tip = this.spots.get(cue.id)
        if (!tip) continue
        const move = 1 - smooth(-1.58, -0.267, d)
        const x = tip.x + (cue.id === 'pocket' ? 96 : 54) * scale * move
        const y = tip.y + scale * (67 * move + 9 * Math.sin(move * 3.14))
        const alpha = smooth(-1.715, -1.17, d) * (1 - smooth(0.238, 0.751, d))
        click(tip, d)
        dot(x, y, 1 - 0.185 * Math.exp(-152 * d * d), alpha, true)
      }
    } else {
      if (lock) dot(width * 0.5, height * 0.5, 1, 1, true)
      if (picks.clicked) click(picks.clicked, now - picks.clicked.at)
      const id = hover?.target.id
      const words = {
        follow: 'Follow butterfly',
        jar: 'Take jar',
        gift: 'Take empty jar',
        butterfly: 'Catch butterfly',
        collector: 'Give jar',
        pocket: '',
      }
      if (id && id !== 'pocket' && hover) {
        const text = words[id]
        this.title.cache(text, 160, 38, (g) => {
          g.textAlign = 'center'
          g.shadowColor = '#180d00'
          g.shadowBlur = 7
          g.font = '17px ' + wood
          g.fillStyle = ivory
          g.lineWidth = 3
          g.strokeStyle = '#130f0b9c'
          g.strokeText(text, 80, 25)
          g.fillText(text, 80, 25)
        })
        this.title.show(
          r,
          clamp(hover.x - 80 * scale, 0, width - 160 * scale),
          Math.max(0, hover.y - hover.ry - 40 * scale),
          160 * scale,
          38 * scale,
          1,
        )
      }
    }
    r.autoClear = saved
  }
}
