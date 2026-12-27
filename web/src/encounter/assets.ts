import { asset } from '../game/files.ts'
import * as T from 'three'
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'
import { MeshoptDecoder } from 'meshoptimizer/decoder'

export async function loadStop() {
  const gltf = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder)
  const image = new T.TextureLoader()
  async function map(name: string) {
    const t = await image.loadAsync(asset('./stop/' + name + '.webp'))
    t.colorSpace = T.SRGBColorSpace
    t.flipY = false
    t.anisotropy = 4
    return t
  }
  async function model(name: string) {
    const { scene } = await gltf.loadAsync(asset('./stop/' + name + '.glb'))
    const mesh = scene.getObjectByProperty('isMesh', true) as T.Mesh<T.BufferGeometry, T.MeshStandardMaterial>
    if (!mesh) throw Error('Missing mesh for ' + name)
    mesh.material.map!.anisotropy = 4
    return { scene, mesh }
  }
  async function lessonMesh(name: string) {
    const model = await gltf.loadAsync(asset('./stop/' + name + '.glb'))
    model.scene.traverse((o) => {
      if (o instanceof T.Mesh) {
        o.frustumCulled = false
        o.receiveShadow = true
        if (o.material.map) o.material.map.anisotropy = 4
      }
    })
    return model
  }
  const [
    hand,
    walker,
    vessel,
    copper,
    snail,
    venn,
    nella,
    vennFace,
    nellaFace,
    oak,
    velvet,
    linen,
    brass,
    grain,
    pores,
    silk,
    nacre,
  ] = await Promise.all([
    lessonMesh('Hand'),
    lessonMesh('Walker'),
    lessonMesh('Vessel'),
    lessonMesh('Copper'),
    model('LastStop'),
    model('Venn'),
    model('Nella'),
    map('Venn-face'),
    map('Nella-face'),
    map('oak'),
    map('velvet'),
    map('linen'),
    map('brass'),
    map('grain'),
    map('pores'),
    map('silk'),
    map('nacre'),
  ])
  for (const t of [oak, velvet, linen, brass, grain, pores, silk, nacre]) t.wrapT = t.wrapS = T.RepeatWrapping
  for (const t of [grain, pores, nacre]) t.colorSpace = T.NoColorSpace
  silk.wrapS = silk.wrapT = T.MirroredRepeatWrapping
  return {
    hand,
    walker,
    vessel,
    copper,
    snail,
    venn,
    nella,
    vennFace,
    nellaFace,
    oak,
    velvet,
    linen,
    brass,
    grain,
    pores,
    silk,
    nacre,
  }
}
export type StopData = Awaited<ReturnType<typeof loadStop>>
export type Scan = StopData['venn']
