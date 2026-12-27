// The small arithmetic blocks in these two shaders are shared source. Keep
// coefficients and chroma decisions in Bevy's files. Don't maintain another LUT
// fit in TypeScript. Fail the build if the source signatures change.
import grade from '../../../assets/shaders/grade.wgsl?raw'
import air from '../../../assets/shaders/air.wgsl?raw'
function block(source: string, start: string, end: string) {
  const a = source.indexOf(start),
    b = source.indexOf(end, a)
  if (a === -1 || b === -1) throw Error('Grove shader signature changed: ' + start)
  return source.slice(a, b)
}
function math(body: string, vectors: string[]) {
  return body
    .replaceAll('vec3f', 'vec3')
    .replaceAll('vec2f', 'vec2')
    .replace(
      /let (\w+) =/g,
      (_, name) => (vectors.includes(name) ? 'vec3' : name === 'p' ? 'vec2' : 'float') + ' ' + name + ' =',
    )
}
export const relight = math(block(air, 'fn square', '@fragment'), ['c', 'base', 'tint'])
  .replace('fn square(x: f32) -> f32', 'float square(float x)')
  .replace('fn relight(raw: vec3, hit: vec3) -> vec3', 'vec3 relight(vec3 raw,vec3 hit)')
  .replace('fn openings(dir: vec3, dist: f32) -> vec3', 'vec3 openings(vec3 dir, float dist)')
  .replaceAll('air.eye', 'eye')
  .replace('textureSampleLevel(grade, smooth_sampler,', 'textureLod(grade,')
  .replace('float open =', 'float openness =')
  .replace('0.58 * open', '0.58 * openness')
export const displayGrade = math(block(grade, 'let r = display.x', 'let rgb ='), [
  'correction',
  'adjusted',
  'contrast',
])
