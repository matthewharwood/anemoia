// Convert the game's uniformly sampled animation channels to ordinary editable
// glTF curves. No framebuffers are used here or in the Blender scene.
import { NodeIO } from '@gltf-transform/core'
import { ALL_EXTENSIONS } from '@gltf-transform/extensions'
import { validateBytes } from 'gltf-validator'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

const repo = fileURLToPath(new URL('../../../', import.meta.url))
const base = repo + 'assets/encounters/first-catch/'
const out = repo + 'tmp/first-catch/animated/'
mkdirSync(out, { recursive: true })
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
const { tracks, fps, frames } = JSON.parse(readFileSync(base + 'FirstCatch.json'))
const samples = readFileSync(base + 'FirstCatch.bin')
const data = new Float32Array(samples.buffer, samples.byteOffset, samples.length / 4)
const alias = { Cabin: 'Carriage', Left: 'Hand', Right: 'Hand', Rose: 'Vessel', Mint: 'Vessel' }
const source = [...new Set(tracks.map((c) => c.id))].filter((id) => id !== 'Eye')
for (const id of source) {
  const doc = await io.read(base + (alias[id] || id) + '.glb')
  const rt = doc.getRoot(),
    stage = rt.listScenes()[0]
  const anchor = doc.createNode('Base · ' + id)
  for (const o of stage.listChildren()) {
    stage.removeChild(o)
    anchor.addChild(o)
  }
  stage.addChild(anchor)
  const nodes = new Map(rt.listNodes().map((n) => [n.getName(), n]))
  nodes.set('@', anchor)
  for (const a of rt.listAnimations()) a.dispose()
  const animation = doc.createAnimation(id + ' · First Catch')
  const array = (type, values) =>
    doc.createAccessor().setBuffer(rt.listBuffers()[0]).setType(type).setArray(values)
  const times = new Map()
  for (const { key, start, last, first } of tracks.filter((c) => c.id === id)) {
    const n = nodes.get(key),
      count = last - start + 1
    assert(n, id + ' / ' + key)
    assert(start >= 0 && last < frames && count > 0)
    for (const [path, offset, size] of [
      ['translation', 0, 3],
      ['rotation', 3, 4],
      ['scale', 7, 3],
    ]) {
      const values = new Float32Array(count * size)
      for (let i = 0; i < count; i++) {
        const index = first + i * 11 + offset
        values.set(data.subarray(index, index + size), i * size)
      }
      assert(values.every(Number.isFinite))
      const rest = values.slice(0, size)
      if (values.every((v, i) => Math.abs(v - rest[i % size]) < 1e-7)) {
        if (path === 'rotation') n.setRotation([...rest])
        if (path === 'translation') n.setTranslation([...rest])
        if (path === 'scale') n.setScale([...rest])
        continue
      }
      const slot = start + '/' + last
      if (!times.has(slot))
        times.set(
          slot,
          array(
            'SCALAR',
            Float32Array.from({ length: count }, (_, i) => (i + start) / fps),
          ),
        )
      const sampler = doc
        .createAnimationSampler()
        .setInput(times.get(slot))
        .setOutput(array(size === 4 ? 'VEC4' : 'VEC3', values))
        .setInterpolation('LINEAR')
      animation
        .addSampler(sampler)
        .addChannel(doc.createAnimationChannel().setTargetNode(n).setTargetPath(path).setSampler(sampler))
    }
  }
  const result = await io.writeBinary(doc)
  const report = await validateBytes(result, { maxIssues: 65 })
  if (report.issues.numErrors) console.log(report.issues.messages.filter((x) => x.severity === 0).slice(0, 4))
  assert.equal(report.issues.numErrors, 0)
  writeFileSync(out + id + '.glb', result)
  console.log(
    id,
    animation.listChannels().length,
    'animated channels,',
    result.length,
    'bytes, errors',
    report.issues.numErrors,
    'warnings',
    report.issues.numWarnings,
    [...new Set(report.issues.messages.filter((x) => x.severity === 1).map((x) => x.code))],
  )
}
