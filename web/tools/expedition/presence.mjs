// Run from the repository root. A second WASM instance forks every live tick.
// No rendered frames or player saves are involved. The optional argument is a JSON receipt.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'

const bytes = readFileSync(new URL('../../public/grove/expedition.wasm', import.meta.url))
const module = new WebAssembly.Module(bytes)
function fixture() {
  const api = new WebAssembly.Instance(module).exports
  const w = new Uint32Array(api.memory.buffer, api.init(), api.size())
  assert.equal(w.length, 68)
  function step(action, ticks = 0) {
    if (!api.advance(action, ticks)) throw new Error('Invalid expedition snapshot')
  }
  return { api, w, step }
}

const route = fixture()
const fork = fixture()
const w = route.w
const test = fork.w
// Reject an impossible claim before crediting brass, and an impossible
// resulting beat before the caller can publish a newly advanced snapshot.
test[20] = 3
test[26] = 360
test[40] = 1
assert.equal(fork.api.advance(1, 0), 0)
assert.equal(test[1], 0)
fork.api.init()
fork.step(1)
test[33] = 48
test[34] = 999
assert.equal(fork.api.advance(0, 1), 0)
fork.api.init()
const receipts = { fights: [0, 0, 0], crossings: [0, 0, 0], retained: Array(10).fill(0) }
const decisions = []
const lifetime = { spring: [], lantern: [] }

function checkEscape(hold) {
  test.set(w)
  if (hold) fork.step(1, 240)
  assert.equal(test[20], hold ? 2 : 1)
  fork.step(6, 240)
  assert.equal(test[20], 3)
  assert.equal(test[40], 3)
  assert.equal(test[26], w[26])
  assert.equal(test[27], w[27])
  // This checks every destination and family, including clears and gifts.
  for (let i = 0; i < 20; i++) assert.equal(test[i], w[i])
  fork.step(6)
  fork.step(1)
  assert.equal(test[20], 0)
  assert.equal(test[26], 0)
  assert.equal(test[1], w[1] + w[26])
  assert.equal(test[48], w[21])
  assert.equal(test[49], 3)
  assert.equal(test[50], w[25])
  assert.equal(test[51], w[27])
  assert.equal(test[52], w[26])
  for (let i = 2; i < 20; i++) assert.equal(test[i], w[i])
  fork.step(0, 240)
  assert.equal(test[1], w[1] + w[26])
}
function visit(stage, lead, rank, path) {
  route.api.init()
  w[0] = stage
  w[1] = 43
  w[2] = rank
  w[21] = stage
  w[22] = lead
  w[23] = 3
  route.step(1)
  for (let i = 0; i < path; i++) route.step(14)
  let tick = 0
  let guardian = 0
  let event = 0
  let age = 0
  while (w[20] === 1) {
    if (++tick > 60 * 420) throw Error('Unattended party stalled')
    if (w[32] === 0) receipts.crossings[w[24]]++
    else receipts.fights[w[24]]++
    receipts.retained[w[27]]++
    checkEscape(false)
    checkEscape(true)
    route.step(0, 1)
    if (!guardian && w[24] === 2) {
      guardian = tick
      if (path) {
        assert.equal(w[56], path === 1 ? 6 : 7)
        event = w[59]
      }
    }
    if (event) {
      if (w[59] === event || w[63] === event || w[67] === event) age++
      else {
        lifetime[path === 1 ? 'spring' : 'lantern'].push(age)
        event = 0
      }
    }
  }
  assert.equal(w[20], 3)
  if (path === 0 && guardian) decisions.push(guardian)
}
for (let stage = 0; stage < 8; stage++)
  for (let lead = 0; lead < 3; lead++)
    for (let rank = 0; rank <= 8; rank++)
      for (let path = 0; path <= 2; path++) visit(stage, lead, rank, path)

function duration(samples) {
  samples.sort((a, b) => a - b)
  const thirds = [samples[0], samples[Math.floor(samples.length / 2)], samples.at(-1)]
  return { count: samples.length, ticks: thirds, secondsAtOne: thirds.map((t) => t / 60), secondsAtFour: thirds.map((t) => t / 240) }
}
const ticks = receipts.retained.reduce((a, b) => a + b, 0)
const summary = {
  wasm: createHash('sha256').update(bytes).digest('hex'),
  cases: 8 * 3 * 9 * 3,
  ticks,
  escapes: ticks * 2,
  receipts,
  minMedianMax: {
    firstGuardianOnAuto: duration(decisions),
    springVisible: duration(lifetime.spring),
    lanternVisible: duration(lifetime.lantern),
  },
}
console.log(JSON.stringify(summary, null, 2))
if (process.argv[2]) writeFileSync(process.argv[2], JSON.stringify(summary, null, 2) + '\n')
