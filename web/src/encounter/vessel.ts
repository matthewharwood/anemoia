import * as T from 'three'
import frag from './flint.frag.glsl?raw'
import type { StopData } from './assets.ts'

/** The fog integrator needs the real distance to the world behind
 * a jar. Draw the glass on the resolved scene, sampling the integrated
 * atmosphere with a depth-aware refraction offset. No extra colour copy. */
export class Flint {
  private readonly pane = new T.Scene()
  private readonly window = { value: null as T.Texture | null }
  private readonly size = { value: new T.Vector2() }
  private readonly parts: { item: T.Object3D; source: T.Mesh; copy: T.Mesh }[] = []
  attach(item: T.Object3D, source: T.Mesh, sky: T.Texture | null) {
    const copy = new T.Mesh(
      source.geometry,
      new T.ShaderMaterial({
        uniforms: { sky: { value: sky }, forest: this.window, pixel: this.size },
        fragmentShader: frag,
        vertexShader: `varying vec3 hit,normalW,local;varying float depth;
       void main(){
         local=position;
         vec4 world=modelMatrix*vec4(position,1.);
         hit=world.xyz;normalW=mat3(modelMatrix)*normal;
         vec4 view=viewMatrix*world;
         depth=-view.z;
         gl_Position=projectionMatrix*view;
       }`,
      }),
    )
    copy.matrixAutoUpdate = false
    copy.name = 'Flint'
    source.visible = false
    this.pane.add(copy)
    this.parts.push({ item, source, copy })
  }
  draw(r: T.WebGLRenderer, c: T.PerspectiveCamera, air: T.WebGLRenderTarget) {
    let count = 0
    for (const { item, source, copy } of this.parts) {
      copy.visible = item.visible
      if (!copy.visible) continue
      source.updateWorldMatrix(true, false)
      copy.matrix.copy(source.matrixWorld)
      copy.matrixWorldNeedsUpdate = true
      count++
    }
    if (!count) return
    this.size.value.set(1 / air.width, 1 / air.height)
    this.window.value = air.texture
    const clear = r.autoClear
    r.autoClear = false
    r.clearDepth()
    r.render(this.pane, c)
    r.autoClear = clear
  }
}
export function vessel(data: StopData, scene: T.Scene, mint: boolean, glass: Flint) {
  const item = data.vessel.scene.clone(true)
  item.name = mint ? 'Mint • your jar' : 'Rose • borrowed'
  item.traverse((o) => {
    if (!(o instanceof T.Mesh) || o.name === 'Flint depth') return
    if (o.name === 'Glass') {
      glass.attach(item, o, scene.environment)
    } else {
      o.material = o.material.clone()
      if (o.name.startsWith('Heirloom')) {
        const m = o.material as T.MeshStandardMaterial
        m.envMapIntensity = 0.39
        m.roughness = 0.68
        m.normalScale.setScalar(0.61)
        m.metalness = 0.48
        m.customProgramCacheKey = () => (mint ? 'Silk-mint' : 'Silk-rose')
        m.onBeforeCompile = (shader) => {
          shader.fragmentShader = shader.fragmentShader.replace(
            '#include <map_fragment>',
            `#include <map_fragment>
           vec3 silk=diffuseColor.rgb;
           float rose=smoothstep(.387,.817,silk.b/max(.001,silk.g));
           vec3 spun=${mint ? 'vec3(.274,1.,.687)' : 'vec3(1.16,.287,.331)'}*silk.r;
           diffuseColor.rgb=mix(silk*vec3(1.16,1.09,.98),spun,rose);`,
          )
        }
      } else {
        o.material.envMapIntensity = 1.21
      }
      o.castShadow = true
    }
  })
  scene.add(item)
  return item
}
