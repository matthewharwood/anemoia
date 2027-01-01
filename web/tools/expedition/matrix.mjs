// Deterministic balance study, independent of renderer, input and real frame rate.
// Run from the checkout with node web/tools/expedition/matrix.mjs [path.csv].
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
const here = (file) => new URL(file, import.meta.url)
const stages = JSON.parse(readFileSync(here('../../../assets/arcade/stages.json'), 'utf8'))
const { exports: kernel } = await WebAssembly.instantiate(
  new WebAssembly.Module(readFileSync(here('../../public/grove/expedition.wasm'))),
)
const state = new Uint32Array(kernel.memory.buffer, kernel.init(), kernel.size())
assert.equal(state.length, 68)
const columns = [
  'guardian',
  'lead',
  'rank',
  'limit',
  'policy',
  'result',
  'clears',
  'finds',
  'brass',
  'ticks',
  'hpVenn',
  'hpNella',
  'hpCopper',
  'hitsVenn',
  'hitsNella',
  'hitsCopper',
  'cup',
  'route',
]
const names = ['Venn', 'Nella', 'Copper']
const rows = [columns]
function run(stage, lead, rank, limit, policy, batch, route) {
  kernel.init()
  state[0] = 7 // Test any unlocked destination without touching a player journal.
  state[2] = rank
  state.set([stage, lead, limit], 21)
  const step = (action = 0, ticks = 0) => assert.ok(kernel.advance(action, ticks), 'Invalid state')
  step(1)
  for (let choice = 0; choice < route; choice++) step(14)
  let time = 0
  while (state[20] === 1 && time < 60 * 420) {
    if (
      state[47] === 0 &&
      state[32] > 0 &&
      ((policy === 'first' && state[38] > 0) || (policy === 'guardian' && state[38] === 3 && state[24] === 2))
    )
      step(7)
    step(0, batch)
    time += batch
  }
  assert.equal(state[20], 3)
  assert.equal(state[26], (stage + 1) * (state[25] * 15 + [0, 2, 6][state[27] % 3]))
  if (policy === 'gift') step(8)
  const result = [
    stages[stage].boss,
    names[lead],
    rank,
    limit,
    policy,
    ['', 'target', 'full', 'recall', 'exhausted'][state[40]],
    state[25],
    state[27],
    state[26],
    time,
    ...state.slice(28, 31),
    ...state.slice(35, 38),
    state[47],
    ['Auto', 'Spring', 'Lantern'][route],
  ]
  const receipt = [stage, state[40], state[25], state[27], state[26], state[47]]
  step(1)
  assert.equal(state[1], receipt[4])
  assert.deepEqual([...state.slice(48, 54)], receipt)
  assert.equal(state[56], 9)
  assert.equal(state[58], receipt[4])
  step(9)
  step(4)
  step()
  return result
}
for (let stage = 0; stage < 8; stage++)
  for (let lead = 0; lead < 3; lead++)
    for (let rank = 0; rank <= 8; rank++)
      for (const limit of [1, 3, 0])
        for (const route of [0, 1, 2])
          for (const policy of ['gift', 'first', 'guardian']) {
            const row = run(stage, lead, rank, limit, policy, 1, route)
            rows.push(row)
            if (policy === 'gift') {
              const batched = run(stage, lead, rank, limit, policy, 4, route)
              assert.ok(batched[9] >= row[9] && batched[9] - row[9] < 4)
              batched[9] = row[9]
              assert.deepEqual(row, batched)
            }
          }
if (process.argv[2]) writeFileSync(process.argv[2], rows.map((r) => r.join(',')).join('\n') + '\n')
console.log(rows.length - 1, 'trip configurations verified. Gift policy also checked in four-tick batches.')
for (const lead of names)
  console.log(
    lead,
    stages
      .map(
        ({ boss }) =>
          rows.find(
            (r) =>
              r[0] === boss &&
              r[1] === lead &&
              r[3] === 1 &&
              r[4] === 'gift' &&
              r[5] === 'target' &&
              r.at(-1) === 'Auto',
          )?.[2] ?? '—',
      )
      .join('  '),
  )
