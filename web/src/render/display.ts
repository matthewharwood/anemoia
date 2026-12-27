// Fixed animation time is independent of film grain, grass density and the
// number of rays. A sustained miss changes detail, a single long frame cannot.
export type Quality = 'auto' | 'high' | 'light'
const limits = [
  { pixels: 8500000, fidelity: 1 },
  { pixels: 4050000, fidelity: 1 },
  { pixels: 2550000, fidelity: 0.887 },
  { pixels: 1600000, fidelity: 0.684 },
  { pixels: 1050000, fidelity: 0.473 },
  { pixels: 655360, fidelity: 0.31 },
  { pixels: 388800, fidelity: 0.162 },
]
export class Display {
  mode: Quality = 'auto'
  private level = 0
  private age = 0
  private samples: number[] = []
  private good = 0
  private next = 7
  private mobile: boolean
  private hold: boolean
  private scale: number
  constructor(coarse: boolean, manual: boolean, fixed: number | null) {
    this.mobile = coarse
    this.hold = manual || fixed !== null
    this.scale = fixed ?? 1
    this.set('auto')
  }
  get fidelity() {
    return this.hold ? this.scale : limits[this.level].fidelity
  }
  get budget() {
    if (this.hold || this.mode === 'high') return 8500000
    return limits[this.level].pixels
  }
  set(mode: Quality) {
    this.mode = mode
    this.level = mode === 'high' ? 0 : mode === 'light' ? 5 : this.mobile ? 3 : 0
    this.age = this.good = 0
    this.next = 7
    this.samples.length = 0
  }
  observe(dt: number) {
    if (this.hold || this.mode !== 'auto' || dt <= 0) return false
    this.age += dt
    this.samples.push(dt)
    if (this.age < 1.25 || this.samples.length < 14) return false
    const samples = this.samples.length
    const slow = this.samples.filter((d) => d > 0.021).length
    const fps = samples / this.age
    this.age = this.samples.length = 0
    if (slow > samples * 0.17 && fps < 53 && this.level < limits.length - 1) {
      this.level = Math.min(limits.length - 1, this.level + (fps < 28 ? 2 : 1))
      this.good = 0
      return true
    }
    if (slow < samples * 0.04 && fps > 57 && this.level > (this.mobile ? 2 : 0)) {
      if (++this.good >= this.next) {
        this.level--
        this.good = 0
        this.next *= 3
        return true
      }
    } else this.good = 0
    return false
  }
}
