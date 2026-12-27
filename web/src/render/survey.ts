import type { Walk } from '../game/walk.ts'
import { stop, site, stairsEnd, doorway } from '../game/site.ts'
import { tau } from '../game/math.ts'
import type { Volume } from '../game/volume.ts'

const paper = '#fff6dd',
  mute = '#afbbac',
  live = '#77efd3',
  ready = '#ffbd86'
function outline(c: CanvasRenderingContext2D, v: Volume, margin: number) {
  c.beginPath()
  if (v.shape === 'box') {
    const w = v.half[0] + margin,
      h = v.half[2] + margin
    c.rect(-w, -h, 2 * w, 2 * h)
  } else c.arc(0, 0, v.radius + margin, 0, tau)
}
function state(inside: boolean, fired: boolean, enabled: boolean) {
  if (!enabled) return ['Waiting', mute] as const
  return inside
    ? (['Inside', live] as const)
    : fired
      ? (['Exited', mute] as const)
      : (['Ready', ready] as const)
}

/** F4, an unprojected view of the same gate instances as the wireframes.
 * Nothing is allocated or drawn on the regular play path. Units are metres. */
export function survey() {
  const canvas = document.createElement('canvas')
  canvas.id = 'survey'
  canvas.width = 496
  canvas.height = 664
  canvas.setAttribute('aria-label', 'Live map of encounter volumes and foot placements')
  document.getElementById('stage')!.appendChild(canvas)
  const c = canvas.getContext('2d')!
  let last = -10
  return (walk: Walk, visible: boolean) => {
    if (canvas.hidden === visible) {
      canvas.hidden = !visible
      last = -10
    }
    if (!visible || Math.abs(walk.now - last) < 1 / 15) return
    last = walk.now
    const [px, py, pz] = stop.local(...walk.eye)
    const gates = [walk.bell, walk.gate, walk.aisle]
    c.setTransform(2, 0, 0, 2, 0, 0)
    c.clearRect(0, 0, 248, 332)
    c.textAlign = 'left'
    c.font = 'italic 20px Georgia'
    c.fillStyle = paper
    c.fillText('The Last Stop', 14, 25)
    c.font = '11px ui-monospace,monospace'
    c.textAlign = 'right'
    c.fillStyle = ready
    c.fillText(walk.time < 0 ? 'Waiting' : walk.time.toFixed(1) + ' s', 234, 23)
    c.save()
    c.beginPath()
    c.rect(12, 35, 224, 196)
    c.clip()
    const meter = Math.min(9.8, 107 / (Math.abs(px) + 0.5), 95 / (Math.abs(pz - 6.4) + 1))
    c.translate(124, 133 - 6.4 * meter)
    c.scale(meter, meter)
    c.lineWidth = 0.6 / meter
    c.strokeStyle = '#e4f9e71a'
    c.beginPath()
    for (let i = -42; i < 46; i++) {
      c.moveTo(i, -42)
      c.lineTo(i, 45)
      c.moveTo(-42, i)
      c.lineTo(42, i)
    }
    c.stroke()
    const circle = (x: number, z: number, r: number, fill: string) => {
      c.fillStyle = fill
      c.beginPath()
      c.arc(x, z, r, 0, tau)
      c.fill()
    }
    for (const [x, z, r] of walk.land.trunks) {
      const [u, , v] = stop.local(x, 0, z)
      circle(u, v, r, '#92b08b41')
    }
    c.strokeStyle = '#fbeace86'
    c.fillStyle = '#f1d9af2e'
    c.beginPath()
    c.ellipse(0, 0, site.width / 2, 2.54, 0, 0, tau)
    c.fill()
    c.stroke()
    c.beginPath()
    for (let i = 0; i <= 84; i++) {
      const a = i * 0.21,
        r = 0.105 * a
      c.lineTo(-0.55 + r * Math.cos(a), r * Math.sin(a))
    }
    c.stroke()
    for (let z = doorway.thresholdZ; z < stairsEnd - 0.01; z += doorway.tread)
      c.strokeRect(-0.94, z, 1.88, doorway.tread)
    const rows = gates.map((g, i) => {
      const v = g.volume,
        moving = i === 2
      const x = v.center[0] + (moving ? walk.meeting[0] : 0)
      const z = v.center[2] + (moving ? walk.meeting[2] : 0)
      const [label, color] = state(g.inside, g.fired, !moving || walk.phase === 'greeting')
      if (!moving || walk.time >= 0) {
        c.save()
        c.translate(x, z)
        if (v.shape === 'box') c.rotate((-v.yawDegrees * Math.PI) / 180)
        c.strokeStyle = color + 'aa'
        c.setLineDash([2 / meter, 2 / meter])
        outline(c, v, v.margin)
        c.stroke()
        c.lineWidth = 1.4 / meter
        c.strokeStyle = color
        c.fillStyle = color + '14'
        c.setLineDash([])
        outline(c, v, 0)
        c.fill()
        c.stroke()
        c.restore()
      }
      const shape = v.shape === 'box' ? 2 * v.half[0] + ' × ' + 2 * v.half[2] : 'r ' + v.radius
      return { id: v.id.split('.').at(-1)!, label, color, shape }
    })
    if (walk.time >= 0) {
      for (const [i, track] of walk.tracks.entries()) {
        const color = i ? '#ffaecb' : '#b2d7ff'
        for (const foot of [...track.contacts, ...track.sidesteps]) {
          circle(foot.x, foot.z, 1.14 / meter, color + (foot.at <= walk.time ? 'ff' : '73'))
        }
        const actor = track.sample(walk.time)
        circle(actor.x, actor.z, 3.1 / meter, color)
      }
    }
    c.translate(px, pz)
    c.rotate(walk.yaw + stop.yaw)
    c.scale(1 / meter, 1 / meter)
    c.beginPath()
    c.moveTo(0, -8)
    c.lineTo(4, 4)
    c.lineTo(0, 2)
    c.lineTo(-4, 4)
    c.closePath()
    c.fillStyle = paper
    c.fill()
    c.strokeStyle = '#0d2018'
    c.lineWidth = 1
    c.stroke()
    c.restore()
    c.textAlign = 'left'
    c.font = '11px ui-monospace,monospace'
    for (const [i, r] of rows.entries()) {
      const y = 250 + i * 18
      c.fillStyle = r.color
      c.fillText('●', 14, y)
      c.fillStyle = paper
      c.fillText(r.id, 31, y)
      c.fillStyle = mute
      c.fillText(r.shape + ' m', 88, y)
      c.textAlign = 'right'
      c.fillStyle = r.color
      c.fillText(r.label, 234, y)
      c.textAlign = 'left'
    }
    c.strokeStyle = '#e4f9e72e'
    c.beginPath()
    c.moveTo(14, 298)
    c.lineTo(234, 298)
    c.stroke()
    c.fillStyle = mute
    c.fillText('XYZ  ' + [px, py, pz].map((x) => x.toFixed(2)).join('  ') + ' m', 14, 317)
  }
}
