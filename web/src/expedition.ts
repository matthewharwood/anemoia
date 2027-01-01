import { journey, views } from './game/expedition.ts'
import { GroveAudio, type Ear } from './game/audio.ts'
import type { Display } from './render/display.ts'
import { weather, type Stage } from './render/weather.ts'
import { controls } from './expedition-hud.ts'
import './expedition.css'

export async function expedition(stage: Stage, screen: Display) {
  const { renderer, lens, camera } = stage
  const canvas = renderer.domElement
  const loading = document.getElementById('loading')!
  document.body.classList.add('voyage')
  document.title = 'Anemoia · Expedition'
  canvas.setAttribute(
    'aria-label',
    'Expedition. Space to set out, B to change trail, X to escape with all loot, C for camera or J for bestiary.',
  )
  const trip = await journey()
  const arena = weather(stage)
  const audio = new GroveAudio()
  const ear: Ear = { eye: [0, 0, 0], yaw: Math.PI / 2, now: 0 }
  let busy = false,
    speed = 1,
    view = 0,
    tick = 0,
    prior = 0,
    frames = 0,
    saved = 0,
    lastBeat = 0
  // Do not register keyboard controls until the first guardian is ready.
  // Subsequent loads also lock the journal and buttons, including shortcuts.
  async function loadStage() {
    const { stage, place } = trip.read()
    const status = document.getElementById('status')!
    const hud = document.getElementById('expedition')
    if (hud) hud.inert = true
    busy = true
    loading.classList.remove('hide')
    for (;;) {
      status.textContent = place
      try {
        await arena.load(stage)
        break
      } catch (e) {
        console.warn('Expedition scene load failed', e)
        status.textContent = 'Could not enter ' + place
        await new Promise<void>((resolve) => {
          const retry = document.createElement('button')
          retry.id = 'retry-expedition'
          retry.textContent = 'Try again'
          retry.onclick = () => {
            retry.remove()
            resolve()
          }
          loading.append(retry)
          retry.focus()
        })
      }
    }
    if (hud) {
      hud.inert = false
      loading.classList.add('hide')
    }
    busy = false
    prior = 0
  }
  await loadStage()
  const drawHUD = controls((action) => {
    if (busy) return
    if (action === 10) {
      view = (view + 1) % views.length
      lens.cut()
    } else if (action === 12) speed = speed === 4 ? 1 : speed * 2
    else if (action === 13) audio.mute(!audio.muted)
    else if (action <= 9 || action === 14) {
      void audio.unlock()
      const before = trip.read().stage
      trip.advance(action, 0)
      if (trip.read().stage !== before) void loadStage()
    }
    drawHUD(trip.read(), view, speed, audio.muted)
  })
  function resize() {
    const w = Math.max(1, innerWidth),
      h = Math.max(1, innerHeight)
    const scale = Math.min(devicePixelRatio, Math.sqrt(screen.budget / (w * h)))
    camera.aspect = w / h
    renderer.setSize(Math.round(w * scale), Math.round(h * scale), false)
    lens.resize(canvas.width, canvas.height)
  }
  resize()
  window.addEventListener('resize', resize)
  window.addEventListener('pagehide', trip.save)
  document.addEventListener('visibilitychange', () => {
    prior = 0
    audio.pause(document.hidden)
    if (document.hidden) trip.save()
  })
  if (new URLSearchParams(location.search).has('qa')) {
    Object.assign(window, {
      expedition: {
        status: () => ({
          ...trip.read(),
          view,
          speed,
          frames,
          busy,
          cups: arena.hasCups(),
          size: [canvas.width, canvas.height],
          triangles: renderer.info.render.triangles,
          calls: renderer.info.render.calls,
          quality: screen.fidelity,
        }),
      },
    })
  }
  function frame(now: number) {
    requestAnimationFrame(frame)
    if (busy || document.hidden) return
    const dt = prior ? Math.min((now - prior) / 1000, 0.25) : 0
    prior = now
    if (frames > 45 && screen.observe(dt)) resize()
    ear.now += dt
    tick += dt * 60 * speed
    const count = Math.floor(tick)
    tick -= count
    if (count && frames >= 4) trip.advance(0, count)
    const s = trip.read()
    if (s.mode === 1 && now - saved >= 1000) {
      trip.save()
      saved = now
    }
    if (lastBeat !== s.beat && s.last) {
      audio.lesson(s.foe === 0 ? 'chime' : ['', 'rim', 'drop', 'wing', 'wood1'][s.last], ear.now, 0, 0.38)
    }
    lastBeat = s.beat
    arena.draw(s, view, ear.now, screen.fidelity)
    camera.position.toArray(ear.eye)
    audio.update(ear)
    const event = s.events[0]?.id ?? 0
    if (s.mode !== lastMode || event !== lastEvent || now - lastDraw > 90) {
      drawHUD(s, view, speed, audio.muted)
      lastDraw = now
      lastMode = s.mode
      lastEvent = event
    }
    if (++frames === 4) {
      loading.classList.add('hide')
      document.body.dataset.ready = 'true'
    }
    if (frames === 15) document.body.dataset.settled = 'true'
  }
  let lastDraw = 0,
    lastMode = -1,
    lastEvent = -1
  requestAnimationFrame(frame)
}
