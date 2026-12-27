import * as T from 'three'
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'
import type { Point } from '../game/math.ts'

export const surface = (
  color: T.ColorRepresentation,
  roughness = 0.65,
  metalness = 0,
  map: T.Texture | null = null,
) =>
  new T.MeshStandardMaterial({
    color,
    roughness,
    metalness,
    map,
    side: T.DoubleSide,
    envMapIntensity: metalness ? 0.5 : 0.18,
  })
export const point = (p: Point) => new T.Vector3(...p)
const vertical = new T.Vector3(0, 1, 0)
export const zero: Point = [0, 0, 0]
/** Bake static transforms and merge repeated hardware by finish. Scene nodes are
 * reserved for things that really move (stair treads, cloth, the shell, the cast). */
export class Shop {
  parts = new Map<T.Material, T.BufferGeometry[]>()
  frame = new T.Matrix4()
  place(at: Point = zero, rotation: Point = zero) {
    this.frame.makeRotationFromEuler(new T.Euler(...rotation, 'YXZ')).setPosition(...at)
  }
  add(raw: T.BufferGeometry, mat: T.Material, at: Point = zero, rotation: Point = zero) {
    const g = raw.index ? raw.toNonIndexed() : raw
    const m = new T.Matrix4().makeRotationFromEuler(new T.Euler(...rotation, 'YXZ')).setPosition(...at)
    g.applyMatrix4(m.premultiply(this.frame))
    if (!this.parts.has(mat)) this.parts.set(mat, [])
    this.parts.get(mat)!.push(g)
  }
  box(mat: T.Material, size: Point, at: Point, round = 0, rotation: Point = zero) {
    const g = round ? new RoundedBoxGeometry(...size, 2, round) : new T.BoxGeometry(...size)
    this.add(g, mat, at, rotation)
  }
  bead(mat: T.Material, at: Point, r: Point, rotation: Point = zero, segments = 16) {
    this.add(
      new T.SphereGeometry(1, segments, Math.max(6, Math.round(segments * 0.6))).scale(...r),
      mat,
      at,
      rotation,
    )
  }
  wheel(mat: T.Material, at: Point, r: number, d: number, rotation: Point = zero) {
    this.add(new T.TorusGeometry(r, d, 8, 40), mat, at, rotation)
  }
  rod(mat: T.Material, from: Point, to: Point, r: number, top = r, n = 12) {
    const a = point(from),
      b = point(to)
    const g = new T.CylinderGeometry(top, r, a.distanceTo(b), n)
    const direction = b.clone().sub(a).normalize()
    g.applyQuaternion(new T.Quaternion().setFromUnitVectors(vertical, direction))
    this.add(g, mat, a.lerp(b, 0.5).toArray())
  }
  curve(mat: T.Material, path: Point[], r: number, n = 32, sides = 8) {
    const curve = new T.CatmullRomCurve3(path.map(point), false)
    this.add(new T.TubeGeometry(curve, n, r, sides), mat)
  }
  lathe(mat: T.Material, at: Point, profile: number[][], n = 28) {
    this.add(
      new T.LatheGeometry(
        profile.map(([u, v]) => new T.Vector2(u, v)),
        n,
      ),
      mat,
      at,
    )
  }
  finish(name: string, shadows = true) {
    const group = new T.Group()
    group.name = name
    for (const [mat, geos] of this.parts) {
      const merged = mergeGeometries(geos)
      const m = new T.Mesh(merged, mat)
      m.name = name + ' · ' + mat.type
      m.castShadow = shadows && !mat.transparent && !(mat instanceof T.MeshBasicMaterial)
      m.receiveShadow = shadows
      group.add(m)
      for (const g of geos) g.dispose()
    }
    this.parts.clear()
    return group
  }
}
