// The collision kernel, camera and gait share a 120 Hz clock. At 60 Hz,
// browser timestamps alternate between 16.6 and 16.7 ms. Flooring every
// remainder can turn two steady frames into a short step and a long one.
// Keep that noise at the centre of a tick with a small dead band. Carry
// every fraction, including the debt from rounding up, to the next frame.
export const hz = 120
export class FrameClock {
  private carry = 0
  reset() {
    this.carry = 0
  }
  consume(seconds: number) {
    if (seconds <= 0) return 0
    const elapsed = seconds * hz
    const total = elapsed + this.carry
    const nearest = Math.round(elapsed)
    const ticks = Math.max(0, Math.abs(total - nearest) < 0.64 ? nearest : Math.round(total))
    this.carry = total - ticks
    return ticks
  }
}
