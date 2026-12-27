import definition from '../../../assets/encounters/grove.json' with { type: 'json' }
import { Frame, type Point } from './math.ts'
import { validateVolume, type Volume } from './volume.ts'
export const site = {
  ...definition,
  approach: definition.approach as Volume,
  wayfinder: definition.wayfinder as Volume,
  aisle: definition.aisle as Volume,
}
// The pose before arrival is the nominal approach from the local +Z side.
export function frontMark(v: Volume): [number, number] {
  let along
  if (v.shape === 'box') {
    const a = (v.yawDegrees * Math.PI) / 180
    along = Math.min(v.half[0] / Math.abs(Math.sin(a)), v.half[2] / Math.abs(Math.cos(a)))
  } else along = v.radius
  return [v.center[0], v.center[2] + along]
}
export const stop = new Frame(site.origin as Point, (site.yawDegrees * Math.PI) / 180)
export const doorway = site.shell
export const beats = site.beats
validateVolume(site.wayfinder)
validateVolume(site.aisle)
if (new Set([site.wayfinder.id, site.approach.id, site.aisle.id]).size !== 3)
  throw Error('Duplicate volume id')
validateVolume(site.approach)
if (!(
  beats.listen === 0 &&
  beats.listen < beats.spark &&
  beats.spark < beats.open &&
  beats.open < beats.rise &&
  beats.rise < beats.clear &&
  beats.clear < beats.stride &&
  beats.stride < beats.arrive &&
  beats.arrive < beats.settled
))
  throw Error('Invalid passenger cues')
export const treadHeight = doorway.landingY / (doorway.steps + 1)
export const stairsEnd = doorway.thresholdZ + doorway.tread * doorway.steps
export function stairFloor(z: number) {
  return Math.max(
    0,
    doorway.landingY - treadHeight * Math.max(0, Math.floor((z - doorway.thresholdZ) / doorway.tread) + 1),
  )
}

/** Approximate focus surfaces used by the same stepped sight test as the
 * source grove. Keep foliage from stealing focus through a closed wall.
 * All lengths are shell-local and the test is called at 12 Hz. */
export function carriageSurface(x: number, y: number, z: number, t: number) {
  const a = Math.abs(x)
  if (a > 3.7 || z > stairsEnd + 0.06 || z < -2.8 || y < -0.02 || y > 5.45) return false
  const bore = Math.hypot(x, y - doorway.centerY)
  if (t > beats.open) {
    if (a < 0.95 && z > doorway.thresholdZ) return y <= stairFloor(z)
    if (z > -0.86 && z < doorway.thresholdZ && bore <= doorway.radius) {
      if (z < -0.713 || bore > 1.272 || y < doorway.landingY) return true
      // Tea, flowers, pendant.
      if (z < 0.22 && Math.hypot(x, z + 0.262) < 0.45 && y < 1.544) return true
      if (Math.hypot(x, z + 0.242) < 0.156 && y < 1.895) return true
      if (Math.hypot(x, z - 0.68) < 0.237 && y > 2.598) return true
      // Books, clock and facing seats.
      if (a > 0.955 && z < 0.452 && y < 2.127) return true
      if (a > 0.449 && y < 1.68 && z > 0.56 && z < 1.35) return true
      return false
    }
  }
  const shell = (x + 0.646) ** 2 / 8.13 + (y - 2.413) ** 2 / 5.662 + (z + 0.014) ** 2 / 6.42
  const neck = (x - 2.674) ** 2 / 0.471 + (y - 1.95) ** 2 / 4.8 + (z - 0.152) ** 2 / 0.93
  return shell < 1 || neck < 1 || (y < 0.63 && (x * x) / 10.22 + (z * z) / 7.16 < 1)
}
