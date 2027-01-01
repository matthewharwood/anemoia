import { Picking } from './game/picking.ts'
import { Pocket } from './render/pocket.ts'
import lessonPath from '../../assets/encounters/lesson.csv?raw'
import { Lesson } from './game/lesson.ts'
import { duration, lessonRoute } from './game/route.ts'
import { Collection } from './encounter/collection.ts'
import { asset } from './game/files.ts'
import './style.css'
import * as T from 'three'
import path from '../../assets/camera.csv?raw'
import approach from '../../assets/encounters/approach.csv?raw'
import { loadGrove } from './grove/assets.ts'
import { Grove } from './grove/grove.ts'
import { Display } from './render/display.ts'
import { Lens } from './render/lens.ts'
import { survey } from './render/survey.ts'
import { volumeGuide } from './render/volume.ts'
import { volumeKernel } from './game/volume.ts'
import { Walk, still, type Motion } from './game/walk.ts'
import { controls } from './game/input.ts'
import { GroveAudio } from './game/audio.ts'
import { LastStop } from './encounter/last-stop.ts'
import { loadStop } from './encounter/assets.ts'
import { smooth, mix } from './game/math.ts'
import { FrameClock, hz } from './game/clock.ts'
import { expedition } from './expedition.ts'

const params = new URLSearchParams(location.search)
const canvas = document.querySelector<HTMLCanvasElement>('#world')!
const loading = document.querySelector<HTMLDivElement>('#loading')!
const stats = document.querySelector<HTMLOutputElement>('#stats')!
const message = (name: string) => {
  document.querySelector('#status')!.textContent = name
}
const clock = new FrameClock()
const frozen = params.has('freeze'),
  testing = params.has('qa')
const manual = frozen || params.has('record')
const guided = params.has('tour')
const screen = new Display(
  matchMedia('(pointer:coarse)').matches,
  manual,
  params.has('quality') ? Math.min(1, Math.max(0.1, Number(params.get('quality')))) : null,
)

async function begin() {
  const renderer = new T.WebGLRenderer({
    canvas,
    antialias: false,
    powerPreference: 'high-performance',
    alpha: false,
  })
  renderer.info.autoReset = false
  if (!renderer.extensions.has('EXT_color_buffer_float'))
    throw Error('This scene needs a browser with WebGL 2 and HDR enabled')
  const [data, { sweep, collect }, scans] = await Promise.all([
    loadGrove(message),
    volumeKernel(asset('./grove/volumes.wasm')),
    loadStop(),
  ])
  const scene = new T.Scene()
  const { look, near, entry } = data.card
  scene.background = new T.Color(...look.sky)
  const camera = new T.PerspectiveCamera((look.fov * 180) / Math.PI, 1, near, 65)
  const grove = new Grove(data)
  scene.add(grove.root)
  const lens = new Lens(renderer, camera, data)
  message('Light through the canopy')
  await new Promise(requestAnimationFrame)
  grove.bakeShadows(renderer, scene)
  const encounter = new LastStop(scans, grove, scene, renderer)
  if (params.has('expedition') || (!location.search && document.body.hasAttribute('data-expedition')))
    return expedition({ scene, renderer, lens, camera, grove, encounter }, screen)
  const audio = new GroveAudio(params.has('record'))
  let space = 0
  const track = lessonRoute(path + '\n' + approach + '\n' + lessonPath, () => space)
  const walk: Walk = new Walk(grove.land, sweep, track, entry.at, data.ferns.anchor, (sound, at, level = 1) =>
    audio.cue(sound, at, level, walk),
  )
  walk.tourLength = duration
  const lesson = new Lesson(collect, walk, (name, at, pan, level) => audio.lesson(name, at, pan, level))
  let paused = false,
    prev = 0,
    draws = 0,
    frames = 0,
    elapsed = 0,
    fps = 0
  let guide: T.Group | undefined, aisle: T.Group | undefined
  let plot: ReturnType<typeof survey> | undefined
  stats.hidden = !params.has('stats')
  const input = controls(canvas, audio, {
    reset,
    point(x, y) {
      if (!paused) picks.hover(x, y)
    },
    click(x, y) {
      if (!paused) picks.choose(x, y)
    },
    hotkey(pocket) {
      if (!paused) picks.shortcut(pocket)
    },
    caption() {
      hud.setCC()
    },
    turn(dx, dy) {
      if (!paused && !lesson.busy) {
        lesson.cancelApproach()
        walk.turn(dx, dy)
      }
    },
    pause(on) {
      paused = on
      prev = 0
      audio.pause(on)
    },
    toggleStats() {
      stats.hidden = !stats.hidden
    },
    showGates() {
      if (!guide) {
        plot = survey()
        guide = new T.Group()
        aisle = new T.Group()
        aisle.add(volumeGuide(walk.aisle))
        guide.add(volumeGuide(walk.gate), volumeGuide(walk.bell), aisle)
        encounter.root.add(guide)
      } else guide.visible = !guide.visible
      document.getElementById('inspect')!.setAttribute('aria-pressed', String(guide.visible))
      document.getElementById('inspect-text')!.textContent = guide.visible
        ? 'Hide volumes'
        : 'Inspect volumes'
    },
  })
  function reset(follow: boolean) {
    walk.reset(follow)
    lesson.reset()
    picks.reset()
    hud.reset()
    objects.reset(walk)
    lens.cut()
    audio.reset()
    clock.reset()
    prev = 0
  }
  function resize() {
    const aspect = Math.max(innerWidth, 1) / Math.max(innerHeight, 1)
    const budget = screen.budget
    const dpr = Math.min(window.devicePixelRatio, Math.sqrt(budget / (innerWidth * innerHeight)))
    const w = Math.max(2, Math.round(innerWidth * dpr)),
      h = Math.max(2, Math.round(innerHeight * dpr))
    space = walk.clearance = Math.max(
      0,
      1.344 / (Math.max(0.693, aspect) * 2 * Math.tan(look.fov * 0.5)) - 1.356,
    )
    camera.aspect = aspect
    camera.updateProjectionMatrix()
    renderer.setSize(w, h, false)
    lens.resize(w, h)
  }
  const objects = new Collection(scene, scans, encounter, grove)
  const picks = new Picking(camera, walk, lesson, objects)
  const hud = new Pocket(picks)
  document.getElementById('quality')!.onclick = () => {
    screen.set(screen.mode === 'auto' ? 'high' : screen.mode === 'high' ? 'light' : 'auto')
    document.getElementById('setting')!.textContent = { auto: 'Auto', high: 'High', light: 'Light' }[
      screen.mode
    ]
    resize()
  }
  function pose() {
    const quality = screen.fidelity
    if (aisle && guide) {
      aisle.position.fromArray(walk.meeting)
      aisle.visible = walk.time >= 0
      plot!(walk, guide.visible)
    }
    renderer.info.reset()
    camera.position.fromArray(walk.eye)
    camera.rotation.set(walk.pitch, -walk.yaw, 0, 'YXZ')
    // Preserve the native lens at the fern. Give the wider shell a
    // little more room as a portrait camera turns into the new clearing.
    const facing = smooth(0.24, 0.94, Math.sin(walk.yaw)) * smooth(-0.25, 1.5, walk.eye[0])
    camera.zoom =
      mix(1, Math.min(1, camera.aspect / 0.693), facing) * (1 + 0.123 * smooth(0.62, 1.414, -walk.pitch))
    camera.updateProjectionMatrix()
    grove.uniforms.groom.value.fromArray(walk.groom)
    grove.update(camera, walk.now, walk.brush, quality)
    encounter.update(
      camera,
      walk.now,
      walk.time,
      canvas.height,
      walk.tracks,
      walk.hovering,
      walk.leading,
      lesson,
    )
    objects.draw(walk, camera, lesson, canvas.height)
  }
  function draw() {
    pose()
    lens.render(scene, walk.now, walk.focus, walk.aperture, screen.fidelity, objects.glass)
    hud.draw(renderer, walk, lesson)
  }
  function advance(ticks: number, motion: Motion) {
    for (let k = 0; k < ticks; k++) {
      walk.step(1 / hz, lesson.steer(motion))
      lesson.step()
      objects.step(walk, 1 / hz)
      audio.update(walk)
    }
  }
  function status() {
    return {
      eye: [...walk.eye],
      yaw: walk.yaw,
      pitch: walk.pitch,
      now: walk.now,
      time: walk.time,
      entries: walk.entries,
      phase: walk.phase,
      lesson: lesson.stage,
      pocket: lesson.item,
      line: lesson.speech.text,
      targets: objects.targets,
      passes: renderer.info.render.calls,
      triangles: renderer.info.render.triangles,
      size: [canvas.width, canvas.height],
      focus: walk.focus,
      aperture: walk.aperture,
      brush: walk.brush,
      inside: walk.gate.inside,
      tracking: walk.replay,
      sound: audio.ready,
      muted: audio.muted,
      paused,
      draws,
      fps,
      quality: screen.fidelity,
      aisle: walk.aisle.fired,
      volume: guide?.visible ?? false,
      hovering: walk.hovering,
      leading: walk.leading,
      programs: renderer.info.programs?.length,
    }
  }
  // Warm the portal, lit interior, character skins, accessory and water
  // shaders while the loading screen is still up. No new shaders at entry.
  renderer.setSize(240, 160, false)
  lens.resize(240, 160)
  camera.aspect = 1.5
  camera.updateProjectionMatrix()
  walk.inspect([3.4, 1.46, -5.75, 1.571, 0.12, 5, 1.9], 1.96, 34)
  draw()
  // Three sets its active-light counts during the first colour pass. The
  // first depth pass still has zero lights in its program key. Warm the
  // *second* depth pass too, including the skinned and untextured variants.
  draw()
  // Include the near limbs, open shell depth and caption program in the
  // same fence. These are independent of live input or speech timing.
  walk.inspect([3.4, 1.46, -5.75, 1.571, 0.026, 3.12, 1.93], 3.54, 36)
  draw()
  walk.inspect([0.045, 1.26, -1.325, 0.011, -1.48, 1.056, 3.89], -1, 3.75)
  draw()
  await hud.warm(renderer)
  {
    const gl = renderer.getContext() as WebGL2RenderingContext
    const fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0)
    gl.flush()
    if (fence) {
      while (!gl.isContextLost() && gl.clientWaitSync(fence, 0, 0) === gl.TIMEOUT_EXPIRED)
        await new Promise(requestAnimationFrame)
      gl.deleteSync(fence)
    }
  }
  reset(guided)
  resize()
  window.addEventListener('resize', resize)
  if (frozen) {
    const pose = (params.get('pose') || '0,1.35,0,0,-.09,3.4,1.5').split(',').map(Number)
    walk.inspect(pose, Number(params.get('time') ?? -1), Number(params.get('t') ?? 0))
  }
  if (manual) document.body.classList.add('inspection')
  if (testing) {
    // Test and film capture use the controls' 120 Hz clock and the live
    // volume kernel. Normal sessions expose no mutation or capture API.
    const lab = {
      status,
      reset,
      draw,
      walk,
      encounter,
      lesson,
      objects,
      picks,
      hud,
      scene,
      pose,
      events: audio.events,
      camera,
      grove,
      renderer,
      pcm: (t: number) => audio.pcm(t),
      details: () => renderer.info,
      sample: (pose: number[], t: number, now: number) => {
        walk.inspect(pose, t, now)
        lens.cut()
      },
      tick: (ticks: number, motion: Partial<Motion> = {}) => advance(ticks, { ...still(), ...motion }),
      cut: () => lens.cut(),
      actors: () => walk.tracks.map((p) => p.sample(walk.time)),
    }
    Object.assign(window, { grove: lab })
  }
  function frame(now: number) {
    const dt = prev ? Math.min((now - prev) / 1000, 0.1) : 0
    prev = now
    if (!paused || draws < 15) {
      if (!manual && draws >= 4) {
        if (draws > 45 && screen.observe(dt)) resize()
        advance(clock.consume(dt), input.read())
      }
      draw()
      frames++
      draws++
      elapsed += dt
      if (draws === 4) {
        loading.classList.add('hide')
        document.body.dataset.ready = 'true'
        if (!manual && !guided) input.ready()
      }
      if (draws === 15) {
        document.body.dataset.settled = 'true'
        if (testing) console.info('First frames', JSON.stringify(status()))
      }
      if (elapsed > 0.48) {
        fps = Math.round(frames / elapsed)
        frames = 0
        elapsed = 0
        if (!stats.hidden) {
          const s = status()
          stats.value =
            fps +
            ' fps  ' +
            s.size.join('×') +
            '\n' +
            s.passes +
            ' draws · ' +
            (s.triangles / 1000000).toFixed(2) +
            'M tris\n' +
            s.phase +
            ' · ' +
            s.entries +
            ' / ' +
            s.eye.map((n) => n.toFixed(2)).join('  ')
        }
      }
    }
    if (!manual || draws < 15) requestAnimationFrame(frame)
  }
  requestAnimationFrame(frame)
}
canvas.addEventListener('webglcontextlost', (e) => {
  e.preventDefault()
  loading.classList.remove('hide')
  message('Waiting for graphics to return')
})
canvas.addEventListener('webglcontextrestored', () => location.reload())
begin().catch((e) => {
  console.error(e)
  message((e as Error).message)
})
