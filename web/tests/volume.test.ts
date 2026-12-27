import { readFileSync } from 'node:fs'
import test from 'node:test'
import assert from 'node:assert/strict'
import { SpatialGate, type Sweep, type Volume } from '../src/game/volume.ts'
import { site, stop, stairsEnd, stairFloor, doorway } from '../src/game/site.ts'

const { instance } = await WebAssembly.instantiate(
  readFileSync(new URL('../public/grove/volumes.wasm', import.meta.url)),
)
const sweep = instance.exports.sweep as Sweep
test('original approach stays outside until the clearing, unit swept crossings and rewind', () => {
  const gate = new SpatialGate(sweep, site.approach)
  let a = stop.local(0, 1.35, 0)
  const log: string[] = []
  function visit(x: number, z: number) {
    let b = stop.local(x, 1.37, z)
    gate.move(a, b, 0, (e) => log.push(e))
    a = b
  }
  visit(0, -5.9)
  visit(2.12, -5.86)
  assert.deepEqual(log, [])
  visit(4, -5.85)
  visit(3.14, -5.75)
  visit(4, -5.7)
  assert.deepEqual(log, ['enter', 'trigger'])
  visit(0, -5.7)
  visit(6, -5.75)
  assert.deepEqual(log, ['enter', 'trigger', 'exit', 'enter'])
  gate.reset()
  visit(6, -5.75)
  assert.equal(log.at(-1), 'trigger')
})
test('two visitors can cross an oriented volume independently', () => {
  const box: Volume = {
    shape: 'box',
    center: [2, 0, 0],
    half: [0.2, 0.65, 3],
    yawDegrees: 90,
    margin: 0.1,
    policy: 'repeat',
    id: 'edge',
    cooldown: 5,
  }
  const gates = [new SpatialGate(sweep, box), new SpatialGate(sweep, box)]
  const flags: string[] = []
  for (const [k, time] of [
    [0, 0],
    [0, 1],
    [1, 1],
    [0, 6],
  ])
    gates[k].move([4, 0, 5], [4, 0, -5], time, (e) => flags.push(e))
  assert.equal(flags.filter((x) => x === 'trigger').length, 3)
  assert.equal(flags.filter((x) => x === 'exit').length, 4)
  assert.throws(() => new SpatialGate(sweep, { ...box, margin: -0.1 }))
})
test('the door is on a reachable landing, with a level floor before each riser', () => {
  const t = doorway.thresholdZ,
    d = doorway.tread
  assert.equal(stairFloor(t - 0.01), doorway.landingY)
  assert.ok(stairFloor(t + d) < stairFloor(t + 0.01))
  assert.equal(stairFloor(stairsEnd + 0.01), 0)
})

test('a sphere has a real ceiling, a separate exit surface and an entry-only cooldown', () => {
  const v: Volume = {
    id: 'orb',
    center: [0, 2, 0],
    shape: 'sphere',
    radius: 1,
    margin: 0.25,
    policy: 'repeat',
    cooldown: 2,
  }
  const gate = new SpatialGate(sweep, v)
  const edges: string[] = []
  const note = (kind: string, id: string) => {
    assert.equal(id, 'orb')
    edges.push(kind)
  }
  gate.move([0, 3.1, -3], [0, 3.1, 3], 0, note)
  assert.deepEqual(edges, [])
  gate.move([0, 3.1, 0], [0, 2.9, 0], 0.2, note)
  gate.move([0, 2.9, 0], [0, 3.2, 0], 0.26, note)
  gate.move([0, 3.2, 0], [0, 2.99, 0], 0.32, note)
  assert.deepEqual(edges, ['enter', 'trigger'])
  gate.move([0, 2.99, 0], [0, 3.3, 0], 0.37, note)
  gate.move([0, 3.3, 0], [0, 2, 0], 0.39, note)
  gate.move([0, 2, 0], [0, 2, 0], 3, note)
  assert.deepEqual(edges, ['enter', 'trigger', 'exit', 'enter'])
  gate.move([0, 2, 0], [0, 2, -5], 4, note)
  gate.move([0, 2, -5], [0, 2, 5], 5, note)
  assert.deepEqual(edges.slice(-4), ['exit', 'enter', 'trigger', 'exit'])
})
