import type { Lesson } from '../game/lesson.ts'
import * as T from 'three'
import type { StopData } from './assets.ts'
import { Cabin, lampLayer } from './cabin.ts'
import { Moth } from './moth.ts'
import { Shell } from './shell.ts'
import { stop } from '../game/site.ts'
import type { Passage } from '../game/track.ts'
import { Performer } from './performer.ts'
import { smooth } from '../game/math.ts'
import type { Grove } from '../grove/grove.ts'

export class LastStop {
  readonly root = new T.Group()
  readonly cast: Performer[]
  readonly shell: Shell
  readonly cabin: Cabin
  readonly moth: Moth
  private readonly at = new T.Vector3()
  private lastSun = -100
  private readonly sun = new T.DirectionalLight(0xffe0cd, 2.24)
  private readonly grove: Grove
  constructor(data: StopData, grove: Grove, scene: T.Scene, renderer: T.WebGLRenderer) {
    this.grove = grove
    this.root.name = 'Last Stop'
    this.root.position.fromArray(stop.origin)
    this.root.rotation.y = stop.yaw
    scene.add(this.root)
    this.shell = new Shell(this.root, data)
    this.cabin = new Cabin(data)
    this.cabin.mount(this.root)
    this.cast = [
      new Performer(data.venn, data.vennFace, -1, data, scene.environment!),
      new Performer(data.nella, data.nellaFace, 1, data, scene.environment!),
    ]
    for (const actor of this.cast) {
      actor.root.traverse((o) => {
        if (o instanceof T.Mesh) o.layers.enable(lampLayer)
      })
      this.root.add(actor.root)
    }
    this.moth = new Moth(this.root, this.cast[1].root, data)
    const fill = new T.HemisphereLight(0xffedfd, 0x899977, 1.16)
    const key = this.sun
    key.target.position.set(0, 0.75, 3.37)
    key.position.set(-4, 8, -2.63)
    key.castShadow = true
    key.shadow.mapSize.set(2048, 2048)
    Object.assign(key.shadow.camera, { left: -6, right: 6, bottom: -6, top: 6, near: 1, far: 21 })
    key.shadow.camera.updateProjectionMatrix()
    key.shadow.autoUpdate = false
    key.shadow.normalBias = 0.009
    key.shadow.bias = -0.00016
    key.shadow.radius = 2.7
    const bounce = new T.DirectionalLight(0xffefea, 1.16)
    bounce.position.set(4, 5, 8)
    const rim = new T.DirectionalLight(0xffc2ec, 1.6)
    rim.position.set(3, 2, -4)
    this.root.add(fill, key, key.target, bounce, bounce.target, rim, rim.target)
    renderer.shadowMap.enabled = true
    renderer.shadowMap.type = T.PCFShadowMap
  }
  update(
    camera: T.Camera,
    now: number,
    t: number,
    height: number,
    tracks: Passage[],
    hover = -1,
    lead = -1,
    lesson?: Lesson,
  ) {
    this.at.fromArray(stop.local(camera.position.x, camera.position.y, camera.position.z))
    const shade = this.sun.shadow
    const field = this.grove.uniforms
    // A resting shell only moves its feelers. Limit shadow refreshes until
    // the gate is active. Refresh once immediately on returning to the grove.
    const moving = t >= 0 && (t < 11.72 || lesson?.busy)
    const refresh = moving ? 0 : this.at.lengthSq() > 190 ? 0.21 : 0.055
    if (!shade.map || this.lastSun > now || now - this.lastSun >= refresh) {
      shade.needsUpdate = true
      this.lastSun = now
    }
    if (shade.map?.depthTexture) {
      field.localShadow.value = shade.map.depthTexture
      field.localVP.value = shade.matrix
      field.localShade.value = 1
    }
    this.cast.forEach((p, i) => {
      p.root.visible = t > 0.35
      const pose = tracks[i].sample(t)
      if (p.root.visible) p.update(pose, t, now, this.at, lesson)
      for (const [j, boot] of [pose.right, pose.left].entries()) {
        field.boots.value[i * 2 + j].fromArray(
          stop.world(boot.x + 0.047 * Math.sin(boot.yaw), boot.y, boot.z + 0.047 * Math.cos(boot.yaw)),
        )
      }
      const u = this.grove.uniforms
      const world = stop.world(pose.x, pose.y, pose.z)
      ;(i ? u.passengerB : u.passengerA).value.fromArray(world)
    })
    this.moth.update(t, now, hover, lead, height)
    this.shell.update(now, t, this.at, height)
    this.cabin.update(t, now, height)
    this.grove.uniforms.openDoor.value = smooth(0.5, 2.45, t)
  }
}
