// Fail on invalid bind poses. Native Bevy keeps ordinary glTF. Only browser
// payloads are compressed with Meshopt and WebP.
import { NodeIO } from '@gltf-transform/core'
import { ALL_EXTENSIONS, EXTTextureWebP } from '@gltf-transform/extensions'
import { prune } from '@gltf-transform/functions'
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, statSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { validateBytes } from 'gltf-validator'
import sharp from 'sharp'
const web = fileURLToPath(new URL('../../', import.meta.url))
const root = web + '../',
  tmp = root + 'tmp/first-catch/',
  bevy = root + 'assets/encounters/first-catch/'
mkdirSync(bevy, { recursive: true })
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
for (const name of process.argv.slice(2)) {
  const file = root + 'art/jar/rig/' + name + '.glb',
    doc = await io.read(file)
  const out = web + 'public/stop/' + name + '.glb'
  await doc.transform(prune({ keepLeaves: true }))
  const validate = async (path) => {
    const r = await validateBytes(new Uint8Array(readFileSync(path)), { maxIssues: 25 })
    if (r.issues.numErrors) throw new Error(name + ' ' + JSON.stringify(r.issues.messages.slice(0, 3)))
  }
  await validate(file)
  // This project enables png for the native image decoder. Tripo may
  // carry JPEG maps even when the surface itself was resaved in Blender.
  const native = await io.read(file)
  for (const texture of native.getRoot().listTextures()) {
    if (texture.getMimeType() === 'image/png') continue
    texture.setImage(await sharp(texture.getImage()).png().toBuffer()).setMimeType('image/png')
  }
  await io.write(bevy + name + '.glb', native)
  await validate(bevy + name + '.glb')
  doc.createExtension(EXTTextureWebP).setRequired(true)
  const all = new Map()
  for (const m of doc.getRoot().listMaterials()) {
    const small = name === 'Vessel'
    let opts = [
      [m.getBaseColorTexture(), small ? 1536 : 2048, 94],
      [m.getNormalTexture(), small ? 1024 : 1536, 88],
      [m.getMetallicRoughnessTexture(), 768, 82],
    ]
    for (const [t, s, q] of opts) if (t && !all.has(t)) all.set(t, [s, q])
  }
  await Promise.all(
    [...all].map(async ([t, [size, quality]]) => {
      const bytes = await sharp(t.getImage())
        .resize(size, size, { fit: 'inside', withoutEnlargement: true })
        .webp({ quality, effort: 4 })
        .toBuffer()
      t.setImage(bytes).setMimeType('image/webp')
    }),
  )
  const work = tmp + name + '-rig.glb'
  await io.write(work, doc)
  await validate(work)
  execFileSync(web + 'node_modules/.bin/gltfpack', [
    '-i',
    work,
    '-o',
    out,
    '-cc',
    '-kn',
    '-km',
    '-vp',
    '16',
    '-vpf',
    '-vt',
    '15',
    '-vn',
    '12',
    '-ce',
    'ext',
  ])
  console.log(
    name,
    doc
      .getRoot()
      .listSkins()
      .map((k) => k.listJoints().length),
    doc
      .getRoot()
      .listAnimations()
      .map((k) => k.getName()),
    'packed',
    statSync(out).size,
  )
}
