import * as T from 'three'
import type { SpatialGate, Volume } from '../game/volume.ts'
import { tau } from '../game/math.ts'

function cage(v: Volume, margin: number) {
  if (v.shape === 'box') {
    const box = new T.BoxGeometry(...v.half.map((s) => 2 * (s + margin)))
    const edges = new T.EdgesGeometry(box)
    box.dispose()
    return edges
  }
  // Outline the actual caps. A few meridians leave the action readable
  // from inside a volume, with no diagonal triangle edges across the view.
  const p: number[] = [],
    r = v.radius + margin
  const ring = (y: number, radius: number, vertical = false) => {
    const point = (a: number) => {
      const x = radius * Math.cos(a),
        z = radius * Math.sin(a)
      if (vertical) p.push(x, z, y)
      else p.push(x, y, z)
    }
    for (let j = 0; j < 64; j++) {
      point((j * tau) / 64)
      point(((j + 1) * tau) / 64)
    }
  }
  if (v.shape === 'cylinder') {
    const h = v.halfHeight + margin
    ring(-h, r)
    ring(h, r)
    for (let j = 0; j < 8; j++) {
      const a = ((j + 0.5) * tau) / 8
      const x = r * Math.cos(a),
        z = r * Math.sin(a)
      p.push(x, -h, z, x, h, z)
    }
  } else {
    ring(0, r)
    ring(0, r, true)
    for (let j = 0; j < 64; j++)
      for (const k of [j, j + 1]) p.push(0, Math.cos((k * tau) / 64) * r, Math.sin((k * tau) / 64) * r)
  }
  return new T.BufferGeometry().setAttribute('position', new T.Float32BufferAttribute(p, 3))
}

const inside = new T.Color(0.083, 2.015, 1.38),
  entered = new T.Color(0.326, 0.543, 0.444),
  armed = new T.Color(2.29, 0.424, 0.115)
/** Only allocated when the artist toggles volume inspection (F4).
 * The faint outer cage is the exit margin. The inner edge is entry. */
export function volumeGuide(gate: SpatialGate) {
  const root = new T.Group(),
    v = gate.volume
  root.position.fromArray(v.center)
  root.name = v.id
  if (v.shape === 'box') root.rotation.y = (v.yawDegrees * Math.PI) / 180
  for (const margin of v.margin ? [v.margin, 0] : [0]) {
    const lines = new T.LineSegments(
      cage(v, margin),
      new T.LineBasicMaterial({
        color: new T.Color(1.18, 1.23, 0.91),
        depthWrite: false,
        transparent: true,
        opacity: margin ? 0.32 : 0.76,
        depthTest: false,
      }),
    )
    if (!margin)
      lines.onBeforeRender = () => {
        lines.material.color.copy(gate.inside ? inside : gate.fired ? entered : armed)
      }
    lines.renderOrder = 20
    root.add(lines)
  }
  return root
}
