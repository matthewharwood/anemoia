import { smooth, mix, ease, clamp } from './math.ts'
import { cameraPath } from './walk.ts'

export const duration = 94

/** One Hermite path. The look at our feet is a tilt and small head dip
 * within the original camera move. Narrow lenses approach to the same
 * arm's length once the two passengers begin their demonstration. */
export function lessonRoute(csv: string, space: () => number) {
  const path = cameraPath(csv)
  return (t: number) => {
    // Ease to a two-foot stand as the copper crosses our toes. Rejoin
    // the original frond trajectory at its original speed and timestamp.
    const pace =
      t <= 1.95
        ? t
        : t < 3.15
          ? 1.95 + (t - 1.95) - (t - 1.95) ** 2 / 2.4
          : t < 4.38
            ? 2.55
            : t < 7.75
              ? t - 1.83 * (1 - smooth(4.38, 7.75, t)) - (t - 4.38) * (1 - clamp((t - 4.38) / 3.37)) ** 2
              : t
    const row = path(pace)
    row[0] = t
    const down = ease(clamp((t - 0.52) / 2.07)) * (1 - ease(clamp((t - 4.68) / 2.1)))
    row[4] += 0.446 * smooth(23.66, 25.11, t) * (1 - smooth(25.11, 26.86, t))
    row[2] -= 0.093 * down
    row[4] += 0.342 * smooth(12.82, 15.31, t) * (1 - smooth(15.33, 17.48, t))
    row[5] = mix(row[5], -1.474 + 0.018 * Math.cos(t * 3.7), down)
    row[6] = mix(row[6], 1.211, down)
    row[7] = mix(row[7], 6.62, down)
    const approach = smooth(48.5, 51.82, t) * (1 - smooth(53.3, 56.6, t))
    const returning = smooth(79.6, 81.29, t) * (1 - smooth(83.18, 84.75, t))
    const final = smooth(85.45, 87.91, t) * (1 - smooth(89.47, 91.83, t))
    row[1] += space() * (approach + returning + final)
    return row
  }
}
