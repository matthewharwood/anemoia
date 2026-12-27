import test from 'node:test'
import assert from 'node:assert/strict'
import { Passage, sides } from '../src/game/track.ts'
import { site, doorway, treadHeight, stairsEnd } from '../src/game/site.ts'
const land = { height: () => site.origin[1] }
for (const side of sides) {
  const track = new Passage(side, [0, 9.17], land)
  test('tread targets, cadence, rests and planted contacts ' + side, () => {
    assert.equal(track.sample(0).standing, 0)
    assert.equal(track.sample(12).standing, 1)
    assert.ok(track.stopAt < site.beats.settled)
    const treads = track.contacts.filter((f) => f.z > doorway.thresholdZ && f.z < stairsEnd)
    assert.equal(treads.length, doorway.steps)
    treads.forEach((step, i) => assert.ok(Math.abs(step.y - (doorway.steps - i) * treadHeight) < 1e-6))
    for (const contact of track.contacts) {
      const which = contact.leg === 1 ? 'left' : 'right'
      const a = track.sample(contact.at)[which],
        b = track.sample(contact.at + 0.3)[which]
      assert.deepEqual([a.x, a.y, a.z], [b.x, b.y, b.z])
    }
    for (let t = track.depart; t < track.stopAt; t += 1 / 120) {
      const { left, right } = track.sample(t)
      assert.ok(left.lift < 1e-6 || right.lift < 1e-6, 'at least one boot stays planted')
    }
  })
}
test('staggered starts and separate paths on an oblique approach', () => {
  const a = new Passage(-1, [2.4, 7.643], land),
    b = new Passage(1, [2.4, 7.643], land)
  assert.ok(a.rise < b.rise)
  // Compare across the instantaneous direction of travel. With a real
  // curved approach the pair are offset in depth as well as across the frame.
  for (let t = 0; t < 13; t += 1 / 60) {
    const pa = a.sample(t),
      pb = b.sample(t)
    const heading = (pa.yaw + pb.yaw) * 0.5
    const distance = (pb.x - pa.x) * Math.cos(heading) - (pb.z - pa.z) * Math.sin(heading)
    assert.ok(distance > 0.53, 'lanes crossed at ' + t + ' ' + distance)
  }
})

test('all bearings have continuous turns and two lanes clear of the south tree', () => {
  for (const space of [0, 0.245])
    for (let i = -24; i <= 24; i++) {
      const angle = (i * Math.PI) / 24
      const at: [number, number] = [4.22 * Math.sin(angle), 4.95 + 4.22 * Math.cos(angle)]
      const tracks = sides.map((s) => new Passage(s, at, land, space))
      const previous = tracks.map((p) => p.sample(0))
      for (let tick = 1; tick < 12 * 60; tick++) {
        const poses = tracks.map((p) => p.sample(tick / 60))
        const [a, b] = poses
        assert.ok(Math.hypot(a.x - b.x, a.z - b.z) > 0.58, 'collision ' + i + ' ' + tick)
        for (let j = 0; j < 2; j++) {
          const p = poses[j],
            last = previous[j]
          assert.ok(Math.abs(p.yaw - last.yaw) * 60 < 3.8, 'discontinuous turn ' + i + ' ' + tick)
          assert.ok(Math.hypot(p.x - last.x, p.z - last.z) * 60 < 1.92, 'root jump ' + i + ' ' + tick)
          assert.ok(Math.hypot(p.x - 3.98, p.z - 5) > 1.32, 'tree ' + i + ' ' + tick)
          previous[j] = p
        }
      }
    }
})

test('making room uses two alternating steps and keeps a foot on the moss', () => {
  for (const side of sides) {
    const a = new Passage(side, [0, 9.17], land)
    const before = a.sample(12)
    a.makeRoom(12, land)
    a.makeRoom(12.4, land)
    assert.equal(a.sidesteps.length, 2)
    for (let i = 0; i < 120; i++) {
      const p = a.sample(12 + i / 120)
      assert.ok(p.left.lift < 1e-6 || p.right.lift < 1e-6)
    }
    const end = a.sample(14)
    assert.ok((end.x - before.x) * side > 0.26)
    assert.ok(Math.abs(end.x) > 0.59)
    assert.equal(a.sample(19).x, end.x)
  }
})
