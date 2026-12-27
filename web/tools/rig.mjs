// Fit two separate skeletons to the original A-pose scans. Bind frames point
// down the world axes, so the terrain solver can work in metres. All rotations
// are around actual joints. There is no runtime vertex classification.
import { NodeIO } from '@gltf-transform/core'
import { EXTTextureWebP } from '@gltf-transform/extensions'
import sharp from 'sharp'
import { fileURLToPath } from 'node:url'
import { mkdirSync, readFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { Matrix4 } from 'three'
import { validateBytes } from 'gltf-validator'

const io = new NodeIO().registerExtensions([EXTTextureWebP])
const web = fileURLToPath(new URL('../', import.meta.url)),
  tmp = web + '../tmp/passage/geo/',
  out = web + 'public/stop/'
mkdirSync(out, { recursive: true })
const clamp = (x) => Math.min(1, Math.max(0, x))
function smooth(a, b, t) {
  const k = clamp((t - a) / (b - a))
  return k * k * (3 - 2 * k)
}
const body = {
  Venn: {
    height: 1.885,
    pelvis: [0.05, 0.527, 0.009],
    knee: [0.071, 0.305, 0.006],
    ankle: [0.092, 0.059, -0.009],
    shoulder: [0.105, 0.781, 0.002],
    elbow: [0.169, 0.676, -0.006],
    wrist: [0.244, 0.559, 0.008],
    spine: [0, 0.6, 0.016],
    chest: [0, 0.668, 0.012],
    neck: [0, 0.817, -0.007],
    skull: [0.004, 0.871, 0.012],
    // Root and distal joint centres sampled on each scan. The thumbs are
    // splayed out of the palm plane and need a separate depth range.
    digits: [
      [0.291, 0.508, 0.017, 0.3, 0.491, 0.023],
      [0.272, 0.507, 0.015, 0.281, 0.487, 0.022],
      [0.258, 0.507, 0.014, 0.263, 0.489, 0.022],
      [0.245, 0.507, 0.013, 0.246, 0.491, 0.021],
      [0.272, 0.552, 0.026, 0.294, 0.543, 0.038],
    ],
  },
  Nella: {
    height: 1.718,
    pelvis: [0.049, 0.518, -0.017],
    knee: [0.064, 0.302, -0.014],
    ankle: [0.081, 0.06, -0.033],
    shoulder: [0.099, 0.766, -0.025],
    elbow: [0.157, 0.657, -0.034],
    wrist: [0.241, 0.557, -0.017],
    spine: [0, 0.602, -0.007],
    chest: [0, 0.67, -0.012],
    neck: [0, 0.811, -0.026],
    skull: [0.001, 0.865, -0.011],
    digits: [
      [0.302, 0.511, -0.006, 0.312, 0.499, -0.005],
      [0.288, 0.508, -0.006, 0.297, 0.489, -0.004],
      [0.273, 0.507, -0.006, 0.28, 0.488, -0.004],
      [0.255, 0.506, -0.006, 0.259, 0.492, -0.005],
      [0.273, 0.555, 0.004, 0.292, 0.55, 0.014],
    ],
  },
}
function rig(doc, name, meshNode, prim) {
  const b = body[name],
    isV = name === 'Venn',
    h = b.height
  const scene = doc.getRoot().listScenes()[0],
    buf = doc.getRoot().listBuffers()[0]
  const skin = doc.createSkin(name + 'Skeleton'),
    joints = {},
    inverse = []
  function joint(id, parent, [x, y, z]) {
    const bind = [x * h, y * h, z * h]
    const bone = doc.createNode(id)
    if (parent) {
      const origin = joints[parent].bind
      bone.setTranslation(bind.map((v, i) => v - origin[i]))
      joints[parent].node.addChild(bone)
    } else {
      bone.setTranslation(bind)
      scene.addChild(bone)
      skin.setSkeleton(bone)
    }
    joints[id] = { node: bone, bind, index: inverse.length / 16 }
    skin.addJoint(bone)
    inverse.push(...new Matrix4().makeTranslation(-x * h, -y * h, -z * h).elements)
  }
  joint('Hips', null, [0, b.pelvis[1], b.pelvis[2]])
  joint('Spine', 'Hips', b.spine)
  joint('Chest', 'Spine', b.chest)
  joint('Neck', 'Chest', b.neck)
  joint('Head', 'Neck', b.skull)
  joint('Hair', 'Head', [0, 0.898, isV ? -0.062 : -0.048])
  if (isV) joint('Satchel', 'Hips', [-0.085, 0.588, 0.05])
  for (const s of [-1, 1]) {
    const suffix = s < 0 ? 'R' : 'L',
      side = ([x, y, z]) => [x * s, y, z]
    joint('Thigh' + suffix, 'Hips', side(b.pelvis))
    joint('Shin' + suffix, 'Thigh' + suffix, side(b.knee))
    joint('Foot' + suffix, 'Shin' + suffix, side(b.ankle))
    joint('Toe' + suffix, 'Foot' + suffix, side([b.ankle[0], 0.024, b.ankle[2] + 0.073]))
    joint('Clavicle' + suffix, 'Chest', side([0.02, b.shoulder[1] + 0.017, b.shoulder[2]]))
    joint('Arm' + suffix, 'Clavicle' + suffix, side(b.shoulder))
    joint('Forearm' + suffix, 'Arm' + suffix, side(b.elbow))
    joint('Twist' + suffix, 'Forearm' + suffix, side(b.elbow.map((v, i) => (v + b.wrist[i]) * 0.5)))
    joint('Hand' + suffix, 'Twist' + suffix, side(b.wrist))
    b.digits.forEach(([x, y, z, xx, yy, zz], i) => {
      joint('Finger' + i + suffix, 'Hand' + suffix, side([x, y, z]))
      joint('Tip' + i + suffix, 'Finger' + i + suffix, side([xx, yy, zz]))
    })
  }
  skin.setInverseBindMatrices(
    doc.createAccessor('InverseBind', buf).setType('MAT4').setArray(new Float32Array(inverse)),
  )
  meshNode.setSkin(skin)
  const position = prim.getAttribute('POSITION')
  const array = position.getArray(),
    n = position.getCount()
  const weight = new Float32Array(4 * n),
    jointIndex = new Uint8Array(4 * n)
  let lost = 0
  for (let i = 0; i < n; i++) {
    const x0 = array[i * 3],
      x = Math.abs(x0),
      y = array[i * 3 + 1],
      z = array[i * 3 + 2]
    const side = x0 < 0 ? 'R' : 'L'
    const weights = new Map()
    const put = (id, amount) => {
      if (amount > 1e-6) weights.set(id, (weights.get(id) ?? 0) + amount)
    }
    // Distinguish the inside of the upper arms from the bodice and straps.
    const edge =
      (isV ? 0.091 : 0.084) +
      Math.min(0.13, Math.max(0, (0.714 - y) * 0.58)) +
      0.014 * smooth(0.012, 0.056, z - (isV ? 0 : -0.026))
    const arm = smooth(edge - 0.009, edge + 0.013, x) * smooth(0.83, 0.754, y)
    const bag =
      isV && x0 < 0
        ? smooth(0.063, 0.09, x) *
          smooth(0.612, 0.57, y) *
          smooth(0.47, 0.51, y) *
          smooth(-0.014, 0.032, z) *
          (1 - arm)
        : 0
    const thigh = (1 - smooth(0.438, 0.573, y + 0.17 * z)) * (1 - arm - bag)
    const trunk = 1 - arm - bag - thigh
    put('Satchel', bag)
    if (thigh > 0) {
      const knee = smooth(b.knee[1] + 0.043, b.knee[1] - 0.045, y + 0.14 * (z - b.knee[2]))
      const ankle = smooth(0.103, 0.036, y - Math.max(0, z - b.ankle[2]) * 0.23)
      const toe = smooth(0.052, 0.09, z - b.ankle[2])
      put('Thigh' + side, thigh * (1 - knee))
      put('Shin' + side, thigh * (knee - ankle))
      put('Foot' + side, thigh * (ankle - toe * ankle))
      put('Toe' + side, thigh * ankle * toe)
    }
    if (arm > 0) {
      const elbow = smooth(
        -0.038,
        0.039,
        (x - b.elbow[0]) * 0.53 - (y - b.elbow[1]) * 0.85 + (z - b.elbow[2]) * 0.054,
      )
      const wrist = smooth(-0.026, 0.017, (x - b.wrist[0]) * 0.53 - (y - b.wrist[1]) * 0.85)
      const twist = smooth(b.elbow[1] - 0.03, b.wrist[1] + 0.012, y)
      put('Arm' + side, arm * (1 - elbow))
      put('Forearm' + side, arm * elbow * (1 - twist) * (1 - wrist))
      put('Twist' + side, arm * elbow * twist * (1 - wrist))
      const thumb =
        smooth(0.267, 0.289, x) *
        smooth(0.524, 0.534, y) *
        smooth(isV ? 0.017 : -0.004, isV ? 0.032 : 0.009, z)
      let digit = 0,
        distance = 1
      for (let j = 0; j < 4; j++) {
        const [xx, yy, , tx, ty] = b.digits[j]
        const f = Math.max(0, Math.min(1.85, (yy - y) / (yy - ty)))
        const diff = Math.abs(x - xx - (tx - xx) * f)
        if (diff < distance) {
          digit = j
          distance = diff
        }
      }
      const [, cy, , , ty] = b.digits[digit]
      const curl = smooth(cy + 0.011, cy - 0.009, y) * (1 - thumb)
      const bend = smooth(ty + 0.006, ty - 0.005, y)
      const oppose = smooth(0.286, 0.301, x)
      put('Hand' + side, arm * wrist * (1 - thumb - curl))
      put('Finger4' + side, arm * wrist * thumb * (1 - oppose))
      put('Tip4' + side, arm * wrist * thumb * oppose)
      put('Finger' + digit + side, arm * wrist * curl * (1 - bend))
      put('Tip' + digit + side, arm * wrist * curl * bend)
    }
    if (trunk > 0) {
      const abdomen = smooth(0.54, 0.646, y)
      const rib = smooth(0.613, 0.701, y)
      const throat = smooth(0.792, 0.846, y) * (1 - smooth(0.033, 0.071, x))
      const cranial = smooth(0.838, 0.871, y + Math.max(0, z) * 0.16)
      const hair = smooth(0.73, 0.781, y) * smooth(-0.041, -0.086, z) * smooth(0.94, 0.87, y)
      const upper = trunk * (1 - hair)
      put('Hair', trunk * hair)
      put('Head', upper * cranial)
      put('Neck', upper * (1 - cranial) * throat)
      const middle = upper * (1 - cranial) * (1 - throat)
      const shoulder = smooth(0.034, 0.092, x) * smooth(0.7, 0.81, y)
      put('Clavicle' + side, middle * rib * shoulder)
      put('Chest', middle * rib * (1 - shoulder))
      put('Spine', middle * (1 - rib) * abdomen)
      put('Hips', middle * (1 - rib) * (1 - abdomen))
    }
    const best = Array.from(weights.entries())
      .sort((a, b) => b[1] - a[1])
      .slice(0, 4)
    const total = best.reduce((sum, item) => sum + item[1], 0)
    lost = Math.max(lost, 1 - total)
    if (!Number.isFinite(total) || total < 0.85) throw Error('Bad skin at ' + i + ': ' + total)
    best.forEach(([id, w], k) => {
      jointIndex[i * 4 + k] = joints[id].index
      weight[i * 4 + k] = w / total
    })
    for (let j = 0; j < 3; j++) array[i * 3 + j] *= h
  }
  console.log(name, 'vertices', n, 'joints', inverse.length / 16, 'max discarded weight', lost.toFixed(4))
  prim.setAttribute('JOINTS_0', doc.createAccessor('Joints', buf).setType('VEC4').setArray(jointIndex))
  prim.setAttribute('WEIGHTS_0', doc.createAccessor('Weights', buf).setType('VEC4').setArray(weight))
}
for (const name of process.argv.slice(2)) {
  const doc = await io.read(tmp + name + '.glb'),
    root = doc.getRoot(),
    mesh = root.listMeshes()[0],
    node = root.listNodes()[0]
  const primitive = mesh.listPrimitives()[0]
  mesh.setName(name)
  node.setName(name)
  if (name !== 'LastStop') {
    rig(doc, name, node, primitive)
    await sharp(web + '../art/encounter/' + name + '-face.png')
      .webp({ quality: 96, effort: 5 })
      .toFile(out + name + '-face.webp')
  }
  const mat = primitive.getMaterial().setName(name + '_PBR')
  doc.createExtension(EXTTextureWebP).setRequired(true)
  const settings = [
    [mat.getBaseColorTexture(), name === 'LastStop' ? 3072 : 3072, 93],
    [mat.getNormalTexture(), 2048, 90],
    [mat.getMetallicRoughnessTexture(), 1024, 81],
  ]
  for (const [tex, size, quality] of settings) {
    const image = await sharp(tex.getImage()).resize(size, size).webp({ quality, effort: 5 }).toBuffer()
    tex.setImage(image).setMimeType('image/webp')
  }
  const intermediate = tmp + name + '-rig.glb'
  await io.write(intermediate, doc)
  const result = await validateBytes(new Uint8Array(readFileSync(intermediate)), { maxIssues: 8 })
  if (result.issues.numErrors) {
    console.error(result.issues.messages)
    throw Error('Invalid staging mesh ' + name)
  }
  execFileSync(web + 'node_modules/.bin/gltfpack', [
    '-i',
    intermediate,
    '-o',
    out + name + '.glb',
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
}
