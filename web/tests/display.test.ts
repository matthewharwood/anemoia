import test from 'node:test'
import assert from 'node:assert/strict'
import { Display } from '../src/render/display.ts'

test('a stall never drops resolution, sustained misses adapt and recover slowly', () => {
  const screen = new Display(false, false, null)
  const initial = screen.budget
  const frames = (n: number, fps: number) => {
    for (let i = 0; i < n; i++) screen.observe(1 / fps)
  }
  screen.observe(0.1)
  frames(92, 60)
  assert.equal(screen.budget, initial)
  frames(34, 30)
  assert.ok(screen.budget < initial)
  frames(60 * 6, 60)
  assert.ok(screen.budget < initial)
  frames(60 * 7, 60)
  assert.equal(screen.budget, initial)
  screen.set('light')
  const economical = screen.budget
  frames(240, 24)
  assert.equal(screen.budget, economical)
  screen.set('high')
  assert.equal(screen.fidelity, 1)
})
test('deterministic rendering stays fixed', () => {
  const capture = new Display(true, true, 0.96)
  for (let i = 0; i < 400; i++) capture.observe(0.09)
  assert.equal(capture.fidelity, 0.96)
  assert.equal(capture.budget, 8500000)
})
