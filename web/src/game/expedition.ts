import { asset } from './files.ts'
import stages from '../../../assets/arcade/stages.json' with { type: 'json' }

interface Kernel {
  init(): number
  advance(action: number, ticks: number): number
  size(): number
  memory: WebAssembly.Memory
}

const key = 'anemoia.expedition.v1'
const tripWords = 48
const withReceipt = tripWords + 6
const expeditionWords = withReceipt + 2 + 3 * 4
export const phase = ['Camp', 'Running', 'Held', 'Returned']
export const party = ['Venn', 'Nella', 'Copper']
export const views = ['Shoulder', 'First person', 'Top down']
export const health = [126, 92, 74]

/** The fixed layout comes from repr(C) Book + Trip in src/expedition.rs.
 * Use a separate, versioned storage slot. A rejected save stays untouched. */
export async function journey() {
  const bytes = await fetch(asset('./grove/expedition.wasm'))
  const mod = await WebAssembly.instantiate(await bytes.arrayBuffer())
  const api = mod.instance.exports as unknown as Kernel
  if (api.size() !== expeditionWords || stages.length !== 8)
    throw Error('Expedition rules and browser disagree')
  const words = new Uint32Array(api.memory.buffer, api.init(), api.size())
  let notice = ''
  let previous: string | null = null
  try {
    previous = localStorage.getItem(key)
    if (previous !== null) {
      const restored = JSON.parse(previous)
      if (
        !Array.isArray(restored) ||
        ![tripWords, withReceipt, expeditionWords].includes(restored.length) ||
        !restored.every((x) => Number.isInteger(x) && x >= 0 && x <= 0xffffffff)
      )
        throw Error('Invalid expedition record')
      // Older saves end after kept or the receipt. Retain the kernel's empty
      // defaults for any fields beyond that point until the next save.
      words.set(restored)
      if (!api.advance(0, 0)) throw Error('Unknown expedition state')
      // Relaunch in hold as in Bevy. Preserve the partial beat at shutdown.
      if (words[20] === 1) words[20] = 2
    }
  } catch {
    api.init()
    notice = 'Playing without saving. Any existing record is untouched.'
  }
  function save() {
    if (notice) return
    try {
      if (localStorage.getItem(key) !== previous) {
        notice = 'Another visit changed this save. Reload to continue that visit.'
        return
      }
      const record = JSON.stringify([...words])
      if (record !== previous) localStorage.setItem(key, record)
      previous = record
    } catch {
      notice = 'Storage unavailable. This visit cannot be saved.'
    }
  }
  let max = api.advance(0, 0)
  function advance(action: number, ticks: number) {
    const before = words[20]
    max = api.advance(action, ticks)
    if (!max) {
      notice = 'The expedition stopped. Your previous save is untouched.'
      throw Error('Invalid expedition state')
    }
    if (action || before !== words[20]) save()
  }
  function read() {
    const [opened, brass, rank] = words
    const [origin, outcome, runs, finds, reward, cup] = words.subarray(tripWords, withReceipt)
    const path = words[withReceipt]
    const count = words[withReceipt + 1]
    const events = []
    for (let i = 0; i < count; i++) {
      const p = withReceipt + 2 + 4 * i
      const code = words[p]
      const raw = words[p + 2]
      // Shared with src/expedition.rs. A hit can affect both guard and HP.
      const guarded = code === 14 || code === 15
      events.push({
        code,
        actor: words[p + 1],
        amount: guarded ? raw & 255 : raw,
        guardSpent: guarded ? raw >>> 8 : 0,
        id: words[p + 3],
      })
    }
    const [
      gifts,
      mode,
      stage,
      lead,
      limit,
      wave,
      wins,
      pending,
      bag,
      ,
      ,
      ,
      shield,
      foe,
      elapsed,
      beat,
      ,
      ,
      ,
      ripples,
      wheel,
      reason,
      pulse,
      burst,
      damage,
      life,
      target,
      last,
      kept,
    ] = words.subarray(19)
    return {
      opened,
      brass,
      rank,
      gifts,
      mode,
      stage,
      lead,
      limit,
      wave,
      wins,
      pending,
      bag,
      shield,
      foe,
      elapsed,
      beat,
      ripples,
      wheel,
      reason,
      pulse,
      burst,
      damage,
      life,
      target,
      last,
      kept,
      path,
      events,
      receipt: outcome ? { origin: stages[origin].place, outcome, runs, finds, reward, cup } : null,
      max,
      notice,
      hp: words.subarray(28, 31),
      hits: words.subarray(35, 38),
      clears: words[3 + stage],
      seen: words[11 + stage],
      gifted: Boolean(gifts & (1 << stage)),
      ...stages[stage],
    }
  }
  return { advance, read, save }
}
export type Trip = ReturnType<Awaited<ReturnType<typeof journey>>['read']>
