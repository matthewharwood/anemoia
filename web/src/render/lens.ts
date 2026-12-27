import type { Flint } from '../encounter/vessel.ts'
import * as T from 'three'
import { FullScreenQuad } from 'three/addons/postprocessing/Pass.js'
import type { GroveData } from '../grove/assets.ts'
import air from './air.frag.glsl?raw'
import resolve from './resolve.frag.glsl?raw'
import print from './print.frag.glsl?raw'
import { displayGrade, relight } from './native.ts'

const vertexShader = 'varying vec2 vUV; void main(){vUV=uv;gl_Position=vec4(position.xy,0.,1.);}'
const jitter = [
  [0.0, -0.1667],
  [-0.25, 0.1667],
  [0.25, -0.3889],
  [-0.375, -0.0556],
  [0.125, 0.2778],
  [-0.125, -0.2778],
  [0.375, 0.0556],
  [-0.4375, 0.3889],
]
function draw(fragmentShader: string, uniforms: Record<string, T.IUniform>) {
  return new FullScreenQuad(
    new T.ShaderMaterial({
      vertexShader,
      fragmentShader,
      uniforms,
      depthTest: false,
      depthWrite: false,
      toneMapped: false,
    }),
  )
}

export class Lens {
  readonly renderer: T.WebGLRenderer
  readonly camera: T.PerspectiveCamera
  private readonly sceneTarget: T.WebGLRenderTarget
  private readonly airTarget: T.WebGLRenderTarget
  private frames: [T.WebGLRenderTarget, T.WebGLRenderTarget]
  private readonly atmosphere: FullScreenQuad
  private readonly temporal: FullScreenQuad
  private readonly output: FullScreenQuad
  private readonly uniforms
  private framesRendered = 0
  private readonly sensor: number
  constructor(renderer: T.WebGLRenderer, camera: T.PerspectiveCamera, data: GroveData) {
    this.sensor = data.card.lens.sensor
    this.renderer = renderer
    this.camera = camera
    const hdr = { type: T.HalfFloatType, depthBuffer: false }
    this.sceneTarget = new T.WebGLRenderTarget(1, 1, {
      ...hdr,
      depthBuffer: true,
      depthTexture: new T.DepthTexture(1, 1),
    })
    this.airTarget = new T.WebGLRenderTarget(1, 1, hdr)
    const frame = () =>
      new T.WebGLRenderTarget(1, 1, {
        ...hdr,
        depthBuffer: true,
        generateMipmaps: true,
        minFilter: T.LinearMipmapLinearFilter,
      })
    this.frames = [frame(), frame()]
    const lens = data.card.lens
    const u = (this.uniforms = {
      maxDiameter: { value: lens.maxDiameter },
      maxDepth: { value: lens.maxDepth },
      bloomIntensity: { value: lens.bloom },
      rays: { value: new T.Matrix3() },
      eye: { value: camera.position },
      time: { value: 0 },
      near: { value: camera.near },
      far: { value: camera.far },
      sceneColor: { value: this.sceneTarget.texture },
      sceneDepth: { value: this.sceneTarget.depthTexture },
      medium: { value: data.medium },
      beams: { value: data.beams },
      grade: { value: data.grade },
      texel: { value: new T.Vector2() },
      tony: { value: data.tony },
      quality: { value: 1 },
      intensity: { value: data.card.look.grade },
      focus: { value: 3.4 },
      blur: { value: 1 },
      carry: { value: 0 },
      previousVP: { value: new T.Matrix4() },
      present: { value: this.airTarget.texture },
      history: { value: this.frames[1].texture },
      frame: { value: this.frames[0].texture },
    })
    this.atmosphere = draw(air.replace('#include <native_relight>', relight), u)
    this.temporal = draw(resolve, u)
    this.output = draw(print.replace('#include <native_grade>', displayGrade), u)
  }
  cut() {
    this.framesRendered = 0
  }
  resize(w: number, h: number) {
    for (const target of [this.sceneTarget, this.airTarget, ...this.frames]) target.setSize(w, h)
    this.uniforms.texel.value.set(1 / w, 1 / h)
    this.cut()
  }
  render(scene: T.Scene, time: number, focus: number, aperture: number, quality: number, glass: Flint) {
    const { camera: c, renderer: r, uniforms: u } = this
    const [jx, jy] = jitter[this.framesRendered % jitter.length]
    c.updateProjectionMatrix()
    const m = c.projectionMatrix.elements
    m[8] = 2 * jx * u.texel.value.x
    m[9] = 2 * jy * u.texel.value.y
    c.projectionMatrixInverse.copy(c.projectionMatrix).invert()
    c.updateMatrixWorld()
    u.rays.value.setFromMatrix4(c.matrixWorld)
    const e = u.rays.value.elements
    for (let i = 0; i < 3; i++) {
      e[i] /= m[0]
      e[3 + i] /= m[5]
      e[6 + i] = e[i] * m[8] + e[3 + i] * m[9] - e[i + 6]
    }
    // Native thin lens equation. Pack the invariant part of the circle of
    // confusion (in pixels) here, leaving just reciprocal depth in the shader.
    const f = 0.5 * this.sensor * m[5]
    u.time.value = time
    u.focus.value = focus
    u.blur.value = (f * f * this.airTarget.height) / (this.sensor * aperture * Math.max(0.001, focus - f))
    u.quality.value = quality
    u.carry.value = this.framesRendered ? Math.min(0.84, this.framesRendered / (this.framesRendered + 1)) : 0
    const [current, previous] = this.frames
    u.history.value = previous.texture
    u.frame.value = current.texture
    r.setRenderTarget(this.sceneTarget)
    r.render(scene, c)
    r.setRenderTarget(this.airTarget)
    this.atmosphere.render(r)
    r.setRenderTarget(current)
    this.temporal.render(r)
    glass.draw(r, c, this.airTarget)
    r.setRenderTarget(null)
    this.output.render(r)
    u.previousVP.value.multiplyMatrices(c.projectionMatrix, c.matrixWorldInverse)
    this.frames.reverse()
    this.framesRendered++
  }
}
