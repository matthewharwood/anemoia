import { asset } from '../game/files.ts'
import { restore } from '../game/archive.ts'
import * as T from 'three'
import { MeshoptDecoder } from 'meshoptimizer/decoder'
import type { Point, Rotation } from '../game/math.ts'
import { site } from '../game/site.ts'

interface Archive {
  predictor?: string
  files: Record<string, [number, number]>
}
interface Plants extends Archive {
  meshes: Record<string, { n: number; ni: number; min: number[]; extent: number[] }>
  layout: {
    trunks: Point[]
    variants: Record<number, string>
    suspended: [number, number, number, number, number][]
  }
  ferns: { root: Point; anchor: Point; sites: [Point, number, number][] }
  sprigs: [number, Point, Rotation, Point, number][]
  card: {
    id: string
    near: number
    lens: { bloom: number; sensor: number; maxDiameter: number; maxDepth: number }
    look: {
      sky: Point
      ambient: Point
      ev: number
      brightness: number
      aperture: number
      fov: number
      grade: number
    }
    entry: { at: Point; yaw: number }
  }
}
const base = './grove/'
async function unpack<T extends Archive>(name: string) {
  const response = await fetch(asset(base + name + '.bin'))
  if (!response.ok || !response.body) throw Error('Missing Grove ' + name)
  const raw = new Uint8Array(
    await new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer(),
  )
  const first = 4 + new DataView(raw.buffer).getUint32(0, true)
  const manifest = JSON.parse(new TextDecoder().decode(raw.subarray(4, first))) as T
  const bytes = (key: string) => {
    const [offset, size] = manifest.files[key]
    const part = raw.subarray(first + offset, first + offset + size)
    return manifest.predictor === 'planar-delta' ? restore(part) : part
  }
  return { manifest, bytes }
}
export async function loadGrove(progress: (name: string) => void) {
  const loader = new T.TextureLoader()
  async function surface(name: string) {
    const t = await loader.loadAsync(asset(base + name + '.webp'))
    t.wrapS = t.wrapT = T.RepeatWrapping
    t.colorSpace = T.SRGBColorSpace
    t.flipY = false
    t.anisotropy = 4
    return t
  }
  const [plants, fields, bark, moss] = await Promise.all([
    unpack<Plants>('plants'),
    unpack<Archive>('fields'),
    surface('bark'),
    surface('moss'),
    MeshoptDecoder.ready,
  ])
  progress('Planting the grove')
  if (plants.manifest.card.id !== site.card) throw Error('This encounter belongs to another card')
  function volume(key: string, w: number, h: number, d: number) {
    const t = new T.Data3DTexture(fields.bytes(key), w, h, d)
    t.minFilter = t.magFilter = T.LinearFilter
    t.needsUpdate = true
    return t
  }
  function flat(key: string, w: number, h: number, mips = false) {
    const t = new T.DataTexture(fields.bytes(key), w, h)
    t.generateMipmaps = mips
    t.minFilter = mips ? T.LinearMipMapLinearFilter : T.LinearFilter
    t.magFilter = T.LinearFilter
    t.anisotropy = mips ? 4 : 1
    t.needsUpdate = true
    return t
  }
  const meshes: Record<string, T.BufferGeometry> = {}
  for (const [name, { n, ni, min, extent }] of Object.entries(plants.manifest.meshes)) {
    const bytes = new Uint8Array(n * 24)
    MeshoptDecoder.decodeVertexBuffer(bytes, n, 24, plants.bytes(name + '.v'))
    const index = n > 65535 ? new Uint32Array(ni) : new Uint16Array(ni)
    MeshoptDecoder.decodeIndexBuffer(
      new Uint8Array(index.buffer),
      ni,
      index.BYTES_PER_ELEMENT,
      plants.bytes(name + '.i'),
    )
    const v = new Uint16Array(bytes.buffer)
    const geo = new T.BufferGeometry()
    let lane = 0
    for (const [attribute, k] of [
      ['position', 3],
      ['normal', 3],
      ['uv', 2],
      ['color', 4],
    ] as const) {
      const values = new Float32Array(n * k)
      for (let i = 0; i < n; i++) {
        for (let j = 0; j < k; j++)
          values[i * k + j] = min[lane + j] + v[i * 12 + j + lane] * extent[lane + j]
      }
      geo.setAttribute(attribute, new T.BufferAttribute(values, k))
      lane += k
    }
    geo.setIndex(new T.BufferAttribute(index, 1))
    geo.name = name
    geo.computeBoundingSphere()
    meshes[name] = geo
  }
  return {
    ...plants.manifest,
    meshes,
    bark,
    moss,
    terrain: flat('terrain', 925, 925),
    leaf: flat('leaf', 96, 96, true),
    lamina: flat('lamina', 512, 128, true),
    transmission: flat('transmission', 512, 128, true),
    medium: volume('air', 160, 56, 160),
    beams: volume('beams', 512, 256, 1),
    bounce: volume('bounce', 40, 32, 120),
    grade: volume('grade', 33, 33, 33),
    tony: volume('tony', 48, 48, 48),
  }
}
export type GroveData = Awaited<ReturnType<typeof loadGrove>>
