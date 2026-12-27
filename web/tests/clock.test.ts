import assert from 'node:assert/strict'
import test from 'node:test'
import { FrameClock, hz } from '../src/game/clock.ts'

test('stable displays keep an even stride with 0.1 ms timestamp rounding', () => {
  const clock = new FrameClock()
  for (const fps of [30, 60, 120]) {
    clock.reset()
    let prev = 0
    for (let i = 1; i <= 60 * fps; i++) {
      const now = Math.round((10000 * i) / fps) / 10000
      assert.equal(clock.consume(now - prev), hz / fps)
      prev = now
    }
  }
})
test('the walk never drifts by a tick through missed or irregular frames', () => {
  for (const fps of [23.976, 59.94, 90, 121, 144, 165, 240]) {
    const clock = new FrameClock()
    let elapsed = 0,
      ticks = 0
    for (let i = 0; i < fps * 50; i++) {
      const dt = (1 + 0.053 * Math.sin(i * 2.3)) / fps + (i % 203 === 43 ? 0.023 : 0)
      elapsed += dt
      const n = clock.consume(dt)
      assert.ok(n >= 0 && Number.isInteger(n))
      ticks += n
      assert.ok(Math.abs(ticks - hz * elapsed) < 0.65)
    }
  }
})
