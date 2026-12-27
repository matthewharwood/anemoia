import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import test from 'node:test'
import { gunzipSync } from 'node:zlib'
import { restore } from '../src/game/archive.ts'
import { Land } from '../src/game/land.ts'
import { Walk, cameraPath, still, type Motion, type Sound } from '../src/game/walk.ts'
import type { Sweep } from '../src/game/volume.ts'
import { site, stop } from '../src/game/site.ts'
function asset(path: string) {
  return readFileSync(new URL(path, import.meta.url))
}
function unpack(name: string) {
  const b = gunzipSync(asset('../public/grove/' + name + '.bin'))
  const start = 4 + b.readUInt32LE(0)
  const meta = JSON.parse(b.toString('utf8', 4, start))
  const bytes = (key: string) => {
    const [off, n] = meta.files[key]
    const data = new Uint8Array(b.subarray(start + off, start + off + n))
    return meta.predictor === 'planar-delta' ? restore(data) : data
  }
  return { meta, bytes }
}
const { instance } = await WebAssembly.instantiate(asset('../public/grove/volumes.wasm'))
const { meta } = unpack('plants')
const ground = new Land(unpack('fields').bytes('terrain'), meta.layout.trunks)
const path = cameraPath(
  asset('../../assets/camera.csv') + '\n' + asset('../../assets/encounters/approach.csv'),
)
function start() {
  const cues: Sound[] = []
  const walk = new Walk(
    ground,
    instance.exports.sweep as Sweep,
    path,
    meta.card.entry.at,
    meta.ferns.anchor,
    (s) => cues.push(s),
  )
  const run = (seconds: number, input: Partial<Motion> = {}) => {
    const motion = { ...still(), ...input }
    for (let i = 0; i < Math.round(120 * seconds); i++) walk.step(1 / 120, motion)
  }
  return { walk, cues, run }
}
test('the open grove, fork and both actors are reached on foot, once, with real baked terrain', () => {
  const { walk, run, cues } = start()
  run(4, { forward: 1 })
  run(0.32)
  assert.equal(walk.phase, 'waiting')
  assert.ok(Math.abs(walk.eye[2] + 5.8) < 0.05)
  walk.turn(Math.PI / 2, 0.19)
  run(2, { forward: 1 })
  assert.equal(walk.entries, 0)
  run(1, { forward: 1 })
  assert.equal(walk.entries, 1)
  assert.ok(walk.eye[0] > 3.23 && walk.eye[0] < 3.6)
  assert.equal(walk.phase, 'opening')
  run(12, { forward: 1 })
  assert.equal(walk.phase, 'greeting')
  assert.ok(walk.eye[0] < 3.6)
  assert.equal(cues.filter((s) => s === 'spark').length, 1)
  assert.equal(cues.filter((s) => s === 'wood').length, 12)
  assert.ok(cues.includes('moss'))
  run(1.5, { forward: -1 })
  assert.equal(walk.gate.inside, false)
  run(1.5, { forward: 1 })
  run(0.2)
  assert.equal(walk.gate.inside, true)
  assert.equal(walk.entries, 1)
  walk.reset()
  assert.equal(walk.gate.fired, false)
})
test('the native take reaches the same volume and releases control without rewinding', () => {
  const { walk, run } = start()
  walk.reset(true)
  run(15)
  assert.ok(Math.abs(walk.eye[0] - 0.399) < 1e-5)
  assert.equal(walk.entries, 0)
  run(17)
  assert.equal(walk.entries, 0)
  run(1)
  assert.equal(walk.entries, 1)
  run(12.2)
  assert.equal(walk.phase, 'greeting')
  assert.equal(walk.replay, false)
  assert.ok(Math.abs(walk.eye[0] - 3.429) < 0.005)
  walk.reset(true)
  run(8)
  const prev = walk.eye
  run(0.01, { side: 0.5 })
  assert.equal(walk.replay, false)
  assert.ok(Math.hypot(walk.eye[0] - prev[0], walk.eye[2] - prev[2]) < 0.02)
})
test('no walking through an unopened shell, and the empty carriage is explorable', () => {
  const { walk, run } = start()
  walk.inspect([5, 1.46, -5.75, Math.PI / 2, 0], -1, 0)
  run(0.1)
  run(2.75, { forward: 1, speed: 3.2 })
  const before = stop.local(...walk.eye)
  assert.ok(before[2] >= 3.9)
  run(11)
  assert.equal(walk.phase, 'greeting')
  run(4.5, { forward: 1 })
  run(0.35)
  const inside = stop.local(...walk.eye)
  assert.ok(inside[2] < 0.55 && inside[2] > 0.35, JSON.stringify(inside))
  assert.ok(inside[1] > site.shell.landingY + 1.3)
  run(3, { forward: -1 })
  run(0.5)
  assert.ok(stop.local(...walk.eye)[2] > 4)
})

test('the two-person greeting leaves a walkable aisle on the next deliberate step', () => {
  const { walk, run, cues } = start()
  walk.reset(true)
  run(45.21)
  assert.equal(walk.phase, 'greeting')
  assert.equal(walk.aisle.fired, false)
  const y = walk.eye[1]
  run(0.9)
  assert.ok(Math.abs(walk.eye[1] - y) < 0.001)
  const before = cues.filter((s) => s === 'moss').length
  run(1.1, { forward: 1 })
  assert.equal(walk.aisle.fired, true)
  run(0.6, { forward: 1 })
  assert.equal(cues.filter((s) => s === 'moss').length, before + 4)
  run(5.38, { forward: 1 })
  const cabin = stop.local(...walk.eye)
  assert.ok(cabin[2] < 0.5 && cabin[1] > 1.9)
  run(7.6, { forward: -1 })
  assert.ok(stop.local(...walk.eye)[2] > 10)
  assert.equal(walk.entries, 1)
  assert.equal(cues.filter((s) => s === 'moss').length, before + 4)
  walk.reset()
  assert.equal(walk.aisle.fired, false)
})

test('looking sideways during the overhead view does not yank the pitch back down', () => {
  const { walk, run } = start()
  walk.reset(true)
  run(21)
  const p = walk.pitch
  walk.turn(0.01, 0)
  run(0.1)
  assert.equal(walk.replay, false)
  assert.equal(walk.pitch, p)
})

test('a partial thumbstick approach settles until release, then can move again', () => {
  const { walk, run } = start()
  walk.inspect([2.41, 1.53, -5.75, Math.PI / 2, 0.09], -1, 5)
  run(3, { forward: 0.44 })
  assert.equal(walk.entries, 1)
  assert.ok(walk.eye[0] > 3.23 && walk.eye[0] < 3.48)
  const x = walk.eye[0]
  run(11.25, { forward: 0.88 })
  assert.ok(Math.abs(walk.eye[0] - x) < 0.001)
  assert.equal(walk.phase, 'greeting')
  run(0.03)
  run(0.6, { forward: 0.81 })
  assert.ok(walk.eye[0] > x + 0.4)
  assert.ok(walk.aisle.fired)
})
test('the grass follows with inertia and resets exactly at a new entry', () => {
  const { walk, run } = start()
  run(1, { forward: 1 })
  assert.ok(walk.groom[2] - walk.eye[2] > 0.05)
  run(1)
  assert.ok(Math.abs(walk.groom[2] - walk.eye[2]) < 0.0005)
  walk.reset()
  assert.deepEqual(walk.groom, walk.eye)
})
