import { asset } from './files.ts'
import type { Sound } from './walk.ts'
import { clamp, type Point } from './math.ts'

const assets: Record<string, string> = {}
for (const name of ['bird', 'canopy', 'leaves', 'drop', 'height', 'fern', 'step0', 'step1', 'step2', 'step3'])
  assets[name] = './grove/' + name + '.ogg'
for (const name of ['3', '4', '5', '6']) assets[name] = './stop/' + name + '.mp3'
for (const i of [1, 2, 3]) assets['wood' + i] = './stop/wood' + i + '.ogg'

for (const name of [
  'line1',
  'line2',
  'line3',
  'line4',
  'line5',
  'line6',
  'line7',
  'fold',
  'rim',
  'chime',
  'wing',
  'catch',
])
  assets[name] = './stop/' + name + '.ogg'

type Bank = Record<string, AudioBuffer>
type Event = Sound | 'bird' | 'air' | 'height' | 'leaves' | 'dew'
export type Playback = { name: string; at: number; level: number; speed: number; pan: number; fade: number }
export interface Ear {
  now: number
  eye: Point
  yaw: number
}

// A sound is built from the same contacts that solve the knees. Save enough
// information to reconstruct the *same* soundscape for an offline film.
export class GroveAudio {
  private context?: AudioContext
  private cache: Bank = {}
  private master?: GainNode
  private counter = 0
  private nextBird = 0
  private wind = 0
  private canopy = 0
  private stems = new Set<AudioBufferSourceNode>()
  private quiet = false
  private capture: boolean
  events: Playback[] = []
  constructor(record = false) {
    this.capture = record
  }
  get muted() {
    return this.quiet
  }
  get ready() {
    return this.context?.state === 'running' && Boolean(this.cache.canopy)
  }
  private async load(ctx: BaseAudioContext) {
    const entries = await Promise.all(
      Object.entries(assets).map(async ([name, path]) => {
        const r = await fetch(asset(path))
        if (!r.ok) throw Error('No sound for ' + name)
        const bytes = await r.arrayBuffer()
        const sample = await ctx.decodeAudioData(bytes)
        return [name, sample] as const
      }),
    )
    return Object.fromEntries(entries)
  }
  async unlock() {
    if (this.capture || this.quiet || !window.AudioContext) return
    if (this.context) {
      if (this.context.state === 'suspended') await this.context.resume()
      return
    }
    const ctx = (this.context = new AudioContext({ latencyHint: 'interactive' }))
    this.master = this.bus(ctx)
    await ctx.resume()
    try {
      this.cache = await this.load(ctx)
    } catch (e) {
      console.warn('Could not load the soundscape', e)
    }
  }
  private bus(ctx: BaseAudioContext) {
    const gain = ctx.createGain(),
      limiter = ctx.createDynamicsCompressor()
    gain.gain.value = this.quiet ? 0 : 1
    limiter.threshold.value = -11
    limiter.knee.value = 5
    limiter.ratio.value = 6
    limiter.attack.value = 0.002
    limiter.release.value = 0.14
    gain.connect(limiter).connect(ctx.destination)
    return gain
  }
  mute(on: boolean) {
    this.quiet = on
    if (!on) void this.unlock()
    if (this.master && this.context)
      this.master.gain.setTargetAtTime(on ? 0 : 1, this.context.currentTime, 0.028)
  }
  pause(on: boolean) {
    const c = this.context
    if (!c) return
    if (on && c.state === 'running') void c.suspend()
    else if (!on && !this.quiet && c.state === 'suspended') void c.resume()
  }
  reset() {
    if (this.context) {
      const t = this.context.currentTime
      for (const src of this.stems) src.stop(t + 0.05)
      const g = this.master!.gain
      g.cancelScheduledValues(t)
      g.setTargetAtTime(0, t, 0.012)
      if (!this.quiet) g.setTargetAtTime(1, t + 0.055, 0.08)
    }
    this.stems.clear()
    this.events.length = 0
    this.counter = this.wind = this.canopy = 0
    this.nextBird = 1.2
  }
  private play(ctx: BaseAudioContext, master: GainNode, bank: Bank, e: Playback, t: number) {
    const src = ctx.createBufferSource()
    src.buffer = bank[e.name]
    src.playbackRate.value = e.speed
    const gain = ctx.createGain(),
      pan = ctx.createStereoPanner()
    pan.pan.value = e.pan
    const d = src.buffer.duration / e.speed
    const attack = e.fade || 0.009,
      release = e.fade || 0.042
    gain.gain.setValueAtTime(0, t)
    gain.gain.linearRampToValueAtTime(e.level, t + attack)
    gain.gain.setValueAtTime(e.level, t + d - release)
    gain.gain.linearRampToValueAtTime(0, t + d)
    // Bare feet press into the moss. Roll the sharp boot attack out of
    // the visitor's contacts and leave the collectors' boots intact.
    if (e.name.startsWith('step') && e.speed > 0.948) {
      const soft = ctx.createBiquadFilter()
      soft.type = 'lowpass'
      soft.frequency.value = 2750
      soft.Q.value = 0.36
      src.connect(soft).connect(pan)
    } else src.connect(pan)
    pan.connect(gain).connect(master)
    if (ctx === this.context) {
      this.stems.add(src)
      src.onended = () => this.stems.delete(src)
    }
    src.start(t)
  }
  private emit(name: string, at: number, level: number, speed: number, pan: number, fade = 0) {
    const e = { name, at, level, speed, pan, fade }
    if (this.capture) this.events.push(e)
    if (this.context && this.master && this.cache[name])
      this.play(this.context, this.master, this.cache, e, this.context.currentTime)
  }
  lesson(name: string, now: number, pan: number, level: number) {
    this.emit(name, now, level, 1, pan)
  }
  cue(sound: Event, at: Point, gain: number, listener: Ear) {
    const { now, eye, yaw } = listener
    const x = at[0] - eye[0],
      z = at[2] - eye[2]
    const range = Math.hypot(x, at[1] - eye[1], z)
    const lateral = Math.cos(yaw) * x + Math.sin(yaw) * z
    const pan = clamp((lateral / Math.max(range, 1.16)) * 0.83, -0.9, 0.9)
    const vol = gain * clamp(6 / (1.2 + range), 0.14, 1.14)
    const n = this.counter++,
      s = 1 + 0.037 * Math.sin(n * 2.2)
    const hit = (name: string, amp: number, speed: number, fade = 0) =>
      this.emit(name, now, vol * amp, speed * s, pan, fade)
    switch (sound) {
      case 'player':
      case 'moss':
        hit('step' + ((n * 3) % 4), sound === 'player' ? 0.906 : 1.056, sound === 'player' ? 1 : 0.895)
        break
      case 'wood':
        hit('wood' + (1 + (n % 3)), 2.35, n % 2 ? 0.935 : 1.02)
        break
      case 'brush':
        hit('fern', 0.78, 0.994)
        hit('drop', 0.7, 1.16)
        break
      case 'lure':
        hit('4', 2.07, 1.079, 0.35)
        break
      case 'hinge':
        hit('5', 1.63, 0.818, 0.14)
        break
      case 'spark':
        hit('3', 0.85, 1.228, 0.12)
        hit('drop', 1.24, 0.904)
        break
      case 'tinkle':
        hit('6', 2.39, 1.28, 0.18)
        break
      case 'release':
        hit('4', 2.94, 1.45, 0.21)
        hit('fern', 0.39, 0.685)
        break
      case 'bird':
        hit('bird', 0.331, 0.996 + 0.147 * Math.sin(n * 0.964), 0.319)
        break
      case 'dew':
        hit('drop', 0.64, 1.026)
        break
    }
  }
  update(ear: Ear) {
    if (!this.capture && !this.cache.canopy) return
    const t = ear.now
    if (t >= this.canopy) {
      this.emit('canopy', t, 0.294, 0.82, 0, 0.8)
      this.canopy = t + 4.79 / 0.82 - 0.86
    }
    if (t >= this.wind) {
      const phase = Math.sin(t * 3.4)
      this.emit('height', t, 0.081, 0.757, phase * 0.23, 1.67)
      this.emit('leaves', t, 0.056, 0.81, -0.34 * phase, 1.07)
      this.wind = t + 7.066 / 0.757 - 1.72
    }
    if (t >= this.nextBird) {
      const n = Math.floor((t + 3) / 9)
      const { eye } = ear
      this.cue(
        'bird',
        [eye[0] + Math.sin(n * 2.45 - 1.5) * 5, eye[1] + 3, eye[2] + Math.cos(n * 3.71) * 5],
        0.46,
        ear,
      )
      this.nextBird = t + 12.22 + 2.86 * Math.sin(n * 1.31)
    }
  }
  async pcm(length: number) {
    const count = Math.ceil(length * 48000)
    const ctx = new OfflineAudioContext(2, count, 48000)
    const bank = await this.load(ctx),
      bus = this.bus(ctx)
    for (const event of this.events) if (event.at < length) this.play(ctx, bus, bank, event, event.at)
    const rendered = await ctx.startRendering()
    const pcm = new Int16Array(count * 2)
    for (let ch = 0; ch < 2; ch++) {
      const samples = rendered.getChannelData(ch)
      for (let i = 0; i < count; i++)
        pcm[i * 2 + ch] = Math.round(32767 * clamp(samples[i] * clamp((count - i) / 28800), -1, 1))
    }
    return pcm.buffer
  }
}
