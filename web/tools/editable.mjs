// Unpack single-mesh runtime assets for editors that read UVs directly.
// Mapping nodes generated from KHR_texture_transform work in Cycles, but
// Blender's workbench texture mode and some riggers ignore that transform.
import { dequantize } from '@gltf-transform/functions'
import sharp from 'sharp'
import assert from 'node:assert/strict'

export async function editable(doc) {
  await doc.transform(dequantize())
  const root = doc.getRoot()
  const transformed = new Set()
  for (const mesh of root.listMeshes())
    for (const prim of mesh.listPrimitives()) {
      const material = prim.getMaterial()
      const infos = [
        material.getBaseColorTextureInfo(),
        material.getNormalTextureInfo(),
        material.getMetallicRoughnessTextureInfo(),
      ].filter(Boolean)
      const transforms = infos.map((info) => {
        const ref = info.getExtension('KHR_texture_transform')
        assert.equal(info.getTexCoord(), 0)
        assert.equal(ref?.getRotation() || 0, 0)
        return [...(ref?.getOffset() || [0, 0]), ...(ref?.getScale() || [1, 1])]
      })
      for (const t of transforms) assert.deepEqual(t, transforms[0])
      const uv = prim.getAttribute('TEXCOORD_0')
      if (!uv || !transforms.length || transformed.has(uv)) continue
      transformed.add(uv)
      const [x, y, w, h] = transforms[0],
        a = uv.getArray()
      assert.ok(a instanceof Float32Array)
      for (let i = 0; i < a.length; i += 2) {
        a[i] = x + w * a[i]
        a[i + 1] = y + h * a[i + 1]
      }
    }
  for (const ext of root.listExtensionsUsed()) {
    if (['EXT_meshopt_compression', 'EXT_texture_webp', 'KHR_texture_transform'].includes(ext.extensionName))
      ext.dispose()
  }
  for (const tex of root.listTextures())
    tex.setImage(await sharp(tex.getImage()).png().toBuffer()).setMimeType('image/png')
}
