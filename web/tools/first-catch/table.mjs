// Bake repeatable contact proofs from the actual exported meshes.
import { browser, url } from '../chrome.mjs'
import { fileURLToPath } from 'node:url'
const base = fileURLToPath(new URL('../../../tmp/first-catch/', import.meta.url))
const b = await browser()
try {
  const p = await b.newPage({ viewport: { width: 1200, height: 720 } })
  await p.route(url + 'art-proof', (r) =>
    r.fulfill({ body: '<body style="background:#aaa;margin:0"></body>', contentType: 'text/html' }),
  )
  await p.route(url + 'scans/**', (r) => r.fulfill({ path: base + r.request().url().split('/').pop() }))
  p.on('pageerror', (err) => console.error(err))
  await p.goto(url + 'art-proof')
  await p.evaluate(async () => {
    let T = await import('/node_modules/three/build/three.module.js')
    let { GLTFLoader } = await import('/node_modules/three/examples/jsm/loaders/GLTFLoader.js')
    let { MeshoptDecoder } = await import('/node_modules/three/examples/jsm/libs/meshopt_decoder.module.js')
    const R = new T.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true })
    document.body.append(R.domElement)
    const S = new T.Scene()
    S.background = new T.Color(0x504450)
    const light = new T.DirectionalLight(0xfff6ea, 2.4)
    light.position.set(-2, 5, 3)
    const rim = new T.DirectionalLight(0xffd4c8, 2.4)
    rim.position.set(1, 2, -3)
    S.add(new T.HemisphereLight(0xfff6ff, 0xd7d4e7, 1.76), light, rim)
    const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder)
    window.render = async (file) => {
      const { scene, animations } = await loader.loadAsync(
        (file[0] === file[0].toUpperCase() ? './stop/' : './scans/') + file + '.glb',
      )
      scene.traverse((n) => {
        if (n.isMesh) n.material.metalness = 0
      })
      S.add(scene)
      const mixer = new T.AnimationMixer(scene)
      const captures = []
      window.shot = (target, dir, up, size, aspect = 1, anim = 0, t = 0, px = 480) => {
        const camera = new T.OrthographicCamera(
          (-size * aspect) / 2,
          (size * aspect) / 2,
          size / 2,
          -size / 2,
          0.0001,
          12,
        )
        camera.position
          .fromArray(dir)
          .normalize()
          .multiplyScalar(2)
          .add(new T.Vector3(...target))
        camera.up.fromArray(up)
        camera.lookAt(...target)
        R.setSize(Math.round(px * aspect), px)
        if (animations.length) {
          let a = mixer.clipAction(animations[anim])
          a.setLoop(T.LoopOnce, 1)
          a.clampWhenFinished = true
          a.play()
          mixer.setTime(t)
        }
        R.render(S, camera)
      }
      window.done = () => {
        S.remove(scene)
      }
      return animations.map((c) => c.name)
    }
  })
  const shots = {
    hand: [[[0, 0, -0.01], [1, 0, 0], [0, 1, 0], 1.025, 0.53]],
    foot: [
      [[0, 0, 0], [1, 0.33, 0], [0, 1, 0], 1.14, 0.73],
      [[0, -0.29, 0], [0, 1, 0.66], [0, 1, -0.64], 0.77, 0.83],
    ],
    elf: [
      [[0, -0.428, 0], [-0.6, 1, 0], [-1, -0.6, 0], 0.24, 1.2],
      [[0, -0.315, 0], [-0.7, 1.2, 0], [-1, -0.7, 0], 0.408, 0.8],
    ],
    vessel: [
      [[0, 0, 0], [0, 0.1, 1], [0, 1, 0], 1.07],
      [[0, 0, 0], [1, 0.13, 0], [0, 1, 0], 1.07],
    ],
    Hand: [
      [[0, 0.03, 0], [0, 0, 1], [0, 1, 0], 0.34, 0.6],
      [[0, 0.06, -0.045], [-1, 0.12, -0.3], [0, 0, -1], 0.29, 1, 0, 0.84],
      [[0, 0.06, -0.045], [0, -1, -0.4], [-1, 0, 0], 0.26, 1, 0, 0.84],
    ],
    Walker: [
      [[0, 0.14, 0], [0.16, 1, -0.65], [0, -0.65, -1], 0.45, 1.05],
      [[0, 0.4, 0], [0, 0.6, -1], [0, 1, 0.6], 0.92, 0.5],
    ],
    Vessel: [[[0, 0, 0], [0, 0.18, 1], [0, 1, 0], 0.21, 0.83]],
  }
  for (const k of process.argv.slice(2)) {
    console.log(k, await p.evaluate((key) => window.render(key), k))
    for (const [i, args] of shots[k].entries()) {
      await p.evaluate((args) => window.shot(...args), args)
      await p.locator('canvas').screenshot({ path: base + k + i + '.png' })
    }
    await p.evaluate(() => window.done())
  }
} finally {
  await b.close()
}
