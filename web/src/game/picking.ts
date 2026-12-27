import * as T from 'three'
import { clamp, type Point } from './math.ts'
import type { Walk } from './walk.ts'
import type { Lesson, Pick, Target } from './lesson.ts'
import type { Collection } from '../encounter/collection.ts'

export type Pixel = { x: number; y: number }
type Hotspot = Pixel & { rx: number; ry: number; target: Target }
export const box = (w: number, h: number) => {
  const scale = clamp(Math.min(w / 438, h / 736), 0.83, 3.5)
  const x = scale * 21,
    y = scale * 30
  return { x, y, scale, slot: { x: x + scale * 72, y: y + scale * 36 } }
}

/** All pointer coordinates are CSS pixels. The same projected object
 * supplies the cursor location, the input hit area and the QA trace. */
export class Picking {
  private camera: T.PerspectiveCamera
  private walk: Walk
  private state: Lesson
  private objects: Collection
  private readonly ray = new T.Raycaster()
  private spots: Hotspot[] = []
  private point = new T.Vector3()
  pointer?: Pixel
  clicked?: Pixel & { at: number }
  hint = ''
  until = 0
  constructor(camera: T.PerspectiveCamera, walk: Walk, state: Lesson, objects: Collection) {
    this.camera = camera
    this.walk = walk
    this.state = state
    this.objects = objects
  }
  reset() {
    this.pointer = this.clicked = undefined
    this.spots.length = 0
    this.until = 0
  }
  refresh(w: number, h: number) {
    this.spots.length = 0
    const { scale, slot } = box(w, h)
    for (const [index, target] of this.objects.targets.entries()) {
      const p = this.point.fromArray(target.position).applyMatrix4(this.camera.matrixWorldInverse)
      const depth = -p.z
      if (depth < 0.063 || depth > 8) continue
      const fx = (h * 0.5 * this.camera.projectionMatrix.elements[5]) / depth
      p.applyMatrix4(this.camera.projectionMatrix)
      if (Math.max(Math.abs(p.x), Math.abs(p.y)) > 1.14) continue
      const actor = target.id === 'collector' && index > 0
      const bug = target.id === 'butterfly' || target.id === 'follow'
      const rx = Math.max(23 * scale, fx * (actor ? 0.236 : bug ? 0.059 : 0.065))
      const ry = Math.max(23 * scale, fx * (actor ? 0.37 : bug ? 0.047 : 0.091))
      this.spots.push({ x: (1 + p.x) * 0.5 * w, y: (1 - p.y) * 0.5 * h, rx, ry, target })
    }
    if (this.state.wants === 'pocket') {
      this.spots.push({
        ...slot,
        rx: 29 * scale,
        ry: 30 * scale,
        target: { id: 'pocket', position: [0, 0, 0] },
      })
    }
    if (document.pointerLockElement) this.pointer = { x: w * 0.5, y: h * 0.5 }
  }
  find(id: Pick) {
    return this.spots.find((s) => s.target.id === id)
  }
  get points() {
    return this.spots.map(({ x, y, rx, ry, target }) => ({ id: target.id, x, y, rx, ry }))
  }
  hit(where?: Pixel) {
    if (where === undefined) return
    const { x, y } = where
    return this.spots.find((s) => ((x - s.x) / s.rx) ** 2 + ((y - s.y) / s.ry) ** 2 <= 1)
  }
  hover(x: number, y: number) {
    this.pointer = { x, y }
  }
  shortcut(pocket: boolean) {
    const s = this.spots.find((o) => !pocket || o.target.id === 'pocket')
    if (s) this.choose(s.x, s.y)
    else this.notice(pocket ? 'No jar to select' : 'Look towards the object')
  }
  private notice(text: string) {
    this.hint = text
    this.until = this.walk.now + 2.1
  }
  private hintPocket(x: number, y: number) {
    if (this.state.item === 'clear') return false
    const { scale, slot } = box(innerWidth, innerHeight)
    if (Math.abs(y - slot.y) > 29 * scale || Math.abs(x - slot.x) > 77 * scale) return false
    const d = (x - slot.x) / scale
    this.notice(
      d < -26
        ? 'Viewing glass'
        : d > 26
          ? 'Empty pocket'
          : this.state.selected
            ? 'Jar selected'
            : this.state.item === 'occupied'
              ? 'Copper butterfly'
              : 'Empty jar',
    )
    return true
  }
  choose(x: number, y: number) {
    const locked = !!document.pointerLockElement
    if (locked) {
      x = innerWidth * 0.5
      y = innerHeight * 0.5
    }
    this.pointer = { x, y }
    if (this.state.busy) return false
    const found = this.hit(this.pointer)
    if (found) {
      this.clicked = { x, y, at: this.walk.now }
      this.until = 0
      const goal = found.target.id === 'collector' ? this.objects.targets[0] : found.target
      return this.state.select(goal)
    }
    if (this.hintPocket(x, y)) return true
    const ground = this.landmark(x, y)
    if (ground) {
      this.clicked = { x, y, at: this.walk.now }
      this.state.move(ground)
      return true
    }
    return false
  }
  // Ray-sample the same heightfield as the terrain and walking solver.
  // Project the sky onto a short step only when a clear route is visible.
  private landmark(x: number, y: number): Point | undefined {
    const walk = this.walk
    this.ray.setFromCamera(new T.Vector2((x / innerWidth) * 2 - 1, 1 - (y / innerHeight) * 2), this.camera)
    const ray = this.ray.ray
    if (ray.direction.y > 0.145) return
    for (let d = 0.32; d <= 8; d += 0.07) {
      const p = ray.at(d, this.point)
      const trunk = walk.land.trunks.some(
        ([a, b, r]) => (p.x - a) ** 2 + (p.z - b) ** 2 < (r * 1.17 + 0.293) ** 2,
      )
      if (p.y <= walk.land.height(p.x, p.z) + 0.039 || trunk || d >= 7.93) {
        ray.at(Math.max(0.16, d - (trunk ? 0.19 : 0.016)), p)
        return [p.x, walk.land.height(p.x, p.z), p.z]
      }
    }
  }
}
