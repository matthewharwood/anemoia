import { clamp } from './math.ts'
import { still, type Motion } from './walk.ts'
import type { GroveAudio } from './audio.ts'

type Actions = {
  reset: (follow: boolean) => void
  point: (x: number, y: number) => void
  click: (x: number, y: number) => void
  hotkey: (pocket: boolean) => void
  caption: () => void
  pause: (paused: boolean) => void
  turn: (yaw: number, pitch: number) => void
  toggleStats: () => void
  showGates: () => void
}

const commands = new Set([
  'KeyW',
  'KeyS',
  'KeyA',
  'KeyD',
  'KeyE',
  'ShiftLeft',
  'ShiftRight',
  'KeyC',
  'ArrowUp',
  'ArrowDown',
  'ArrowLeft',
  'ArrowRight',
  'KeyR',
  'KeyH',
  'KeyF',
  'KeyM',
  'F3',
  'F4',
  'Home',
  'Slash',
  'Escape',
  'KeyP',
  'KeyV',
  'KeyI',
  'Digit2',
  'Enter',
])
export function controls(canvas: HTMLCanvasElement, audio: GroveAudio, actions: Actions) {
  const help = document.querySelector<HTMLDialogElement>('#guide')!
  const master = document.querySelector<HTMLButtonElement>('#mute')!
  const hint = document.querySelector<HTMLElement>('#hint')!
  const button = document.querySelector<HTMLButtonElement>('#help')!
  const stick = document.querySelector<HTMLElement>('#stick')!
  const knob = stick.firstElementChild as HTMLElement
  const keys = new Set<string>()
  const taps = new Map<number, { x: number; y: number }>()
  const touch = window.matchMedia('(pointer:coarse)').matches
  document.body.classList.toggle('touch', touch)
  let look: number | undefined,
    move: number | undefined,
    lastX = 0,
    lastY = 0,
    originX = 0,
    originY = 0
  let side = 0,
    forward = 0,
    loadTimer = 0,
    fadeTimer = 0
  const state = still()
  const wake = () => {
    void audio.unlock().catch(() => {})
    clearTimeout(loadTimer)
    hint.classList.remove('show')
  }
  function tidy() {
    document.body.classList.add('walking')
    clearTimeout(fadeTimer)
    fadeTimer = window.setTimeout(() => {
      document.body.classList.remove('walking')
    }, 2200)
  }
  const clear = () => {
    keys.clear()
    taps.clear()
    look = move = undefined
    forward = side = 0
    stick.hidden = true
    canvas.classList.remove('dragging')
  }
  function toggle(on: boolean) {
    clear()
    if (document.pointerLockElement === canvas) document.exitPointerLock()
    if (on && !help.open) help.showModal()
    else if (!on && help.open) help.close()
    if (!on) canvas.focus({ preventScroll: true })
    actions.pause(on)
  }
  function start(follow: boolean) {
    wake()
    toggle(false)
    actions.reset(follow)
    tidy()
  }
  function mute() {
    audio.mute(!audio.muted)
    master.textContent = audio.muted ? 'Enable sound' : 'Mute sound'
    master.setAttribute('aria-pressed', String(audio.muted))
  }
  async function lock() {
    toggle(false)
    try {
      await canvas.requestPointerLock?.()
    } catch {
      /* Drag look always works. */
    }
  }
  function full() {
    if (document.fullscreenElement) void document.exitFullscreen()
    else void document.documentElement.requestFullscreen?.().catch(() => {})
  }
  button.onclick = () => {
    wake()
    toggle(true)
  }
  document.getElementById('continue')!.onclick = () => {
    wake()
    toggle(false)
  }
  document.getElementById('again')!.onclick = () => start(false)
  document.getElementById('follow')!.onclick = () => start(true)
  document.getElementById('lock')!.onclick = () => {
    wake()
    void lock()
  }
  document.getElementById('expand')!.onclick = () => {
    toggle(false)
    full()
  }
  if (!canvas.requestPointerLock || touch) document.getElementById('lock')!.hidden = true
  if (!document.fullscreenEnabled) document.getElementById('expand')!.hidden = true
  document.getElementById('tour')!.onclick = () => start(true)
  document.getElementById('inspect')!.onclick = () => {
    toggle(false)
    actions.showGates()
  }
  master.onclick = mute
  document.getElementById('cc')!.onclick = actions.caption
  help.oncancel = (e) => {
    e.preventDefault()
    toggle(false)
  }
  help.onclick = (e) => {
    if (e.target === help) toggle(false)
  }
  window.addEventListener('keydown', (e) => {
    if (e.altKey || e.ctrlKey || e.metaKey || !commands.has(e.code)) return
    if (help.open && e.code !== 'Slash' && e.code !== 'Escape') return
    e.preventDefault()
    if (e.repeat) return
    const code = e.code
    if (code === 'Slash' || code === 'Escape') {
      toggle(!help.open)
      return
    }
    if (code === 'KeyM') {
      mute()
      return
    }
    if (code === 'KeyR') {
      start(true)
      return
    }
    if (code === 'KeyH' || code === 'Home') {
      start(false)
      return
    }
    if (code === 'F3') {
      actions.toggleStats()
      return
    }
    if (code === 'F4') {
      actions.showGates()
      return
    }
    if (code === 'KeyF') {
      full()
      return
    }
    wake()
    tidy()
    if (code === 'KeyP') {
      void lock()
      return
    }
    if (code === 'KeyV') {
      actions.caption()
      return
    }
    if (code === 'Digit2' || code === 'KeyI' || code === 'Enter') {
      actions.hotkey(code !== 'Enter')
      return
    }
    keys.add(code)
  })
  window.addEventListener('keyup', (e) => keys.delete(e.code))
  window.addEventListener('blur', clear)
  window.addEventListener('pagehide', clear)
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) clear()
    actions.pause(document.hidden || help.open)
  })
  canvas.oncontextmenu = (e) => e.preventDefault()
  canvas.onpointerdown = (e) => {
    if (help.open) return
    wake()
    tidy()
    canvas.focus({ preventScroll: true })
    if (document.pointerLockElement === canvas) {
      if (e.button === 0) actions.click(innerWidth * 0.5, innerHeight * 0.5)
      return
    }
    if (e.button === 0) taps.set(e.pointerId, { x: e.clientX, y: e.clientY })
    actions.point(e.clientX, e.clientY)
    canvas.setPointerCapture(e.pointerId)
    if (e.pointerType === 'touch' && e.clientX < innerWidth * 0.46 && move === undefined) {
      move = e.pointerId
      originX = e.clientX
      originY = e.clientY
      stick.hidden = false
      stick.style.left = originX + 'px'
      stick.style.top = originY + 'px'
      knob.style.transform = 'translate(0,0)'
    } else if (look === undefined) {
      canvas.classList.add('dragging')
      look = e.pointerId
      lastX = e.clientX
      lastY = e.clientY
    }
  }
  canvas.onpointermove = (e) => {
    if (help.open || document.pointerLockElement === canvas) return
    actions.point(e.clientX, e.clientY)
    const tap = taps.get(e.pointerId)
    if (tap) {
      if (Math.hypot(e.clientX - tap.x, e.clientY - tap.y) < (e.pointerType === 'touch' ? 10 : 5)) return
      taps.delete(e.pointerId)
    }
    if (e.pointerId === look) {
      const k = (e.pointerType === 'touch' ? 2.16 : 1.84) / Math.max(315, Math.min(innerHeight, innerWidth))
      const dx = e.clientX - lastX,
        dy = e.clientY - lastY
      actions.turn(dx * k, -dy * k)
      lastX = e.clientX
      lastY = e.clientY
    } else if (e.pointerId === move) {
      const x = e.clientX - originX,
        y = e.clientY - originY
      const r = Math.hypot(x, y),
        d = clamp((r - 4) / 48) / Math.max(1, r)
      side = x * d
      forward = -y * d
      knob.style.transform = 'translate(' + side * 33 + 'px,' + -forward * 33 + 'px)'
    }
  }
  document.addEventListener('mousemove', (e) => {
    if (document.pointerLockElement === canvas) actions.turn(e.movementX * 0.00215, -e.movementY * 0.00215)
  })
  const release = (e: PointerEvent) => {
    const tap = taps.get(e.pointerId)
    taps.delete(e.pointerId)
    if (
      tap &&
      e.type === 'pointerup' &&
      !help.open &&
      Math.hypot(e.clientX - tap.x, e.clientY - tap.y) < (e.pointerType === 'touch' ? 10 : 5)
    ) {
      actions.click(e.clientX, e.clientY)
    }
    if (e.pointerId === look) {
      look = undefined
      canvas.classList.remove('dragging')
    }
    if (e.pointerId === move) {
      stick.hidden = true
      move = undefined
      side = forward = 0
    }
  }
  canvas.onpointerleave = () => {
    if (look === undefined && move === undefined) actions.point(-10000, -10000)
  }
  canvas.onpointerup = canvas.onpointercancel = canvas.onlostpointercapture = release
  const axis = (a: string, b: string) => Number(keys.has(a)) - Number(keys.has(b))
  return {
    ready() {
      hint.classList.add('show')
      loadTimer = window.setTimeout(() => hint.classList.remove('show'), 12500)
    },
    read(): Motion {
      state.forward = forward + axis('KeyW', 'KeyS')
      state.side = side + axis('KeyD', 'KeyA')
      state.look = axis('ArrowRight', 'ArrowLeft') * 1.53
      state.tilt = axis('ArrowUp', 'ArrowDown') * 1.14
      state.touch = keys.has('KeyE')
      state.speed = keys.has('KeyC') ? 0.49 : keys.has('ShiftLeft') || keys.has('ShiftRight') ? 3.2 : 1.45
      return state
    },
  }
}
