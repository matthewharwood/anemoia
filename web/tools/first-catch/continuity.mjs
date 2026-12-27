// Inspect the actual matrices at each film sample, independently of
// readback or encoding. All distances use metres in the world frame.
import { browser, url, out } from '../chrome.mjs'
import { mkdirSync, writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const b = await browser()
const folder = out + 'lesson/'
mkdirSync(folder, { recursive: true })
async function measure(width, height) {
  const p = await b.newPage({ viewport: { width, height } })
  p.on('pageerror', (e) => console.error(e.message))
  await p.goto(url + '?record&tour&qa')
  await p.waitForFunction(() => document.body.dataset.settled === 'true')
  const stats = await p.evaluate(() => {
    const l = window.grove,
      w = l.walk,
      o = l.objects,
      c = l.camera,
      m = l.encounter.moth,
      guide = m.root,
      frames = 94 * 60
    const soles = [],
      high = {},
      missing = [],
      lost = [],
      clips = [],
      switches = [],
      jumps = [],
      at = [],
      items = []
    const round = (n) => Number(n.toFixed(4))
    const max = (k, n) => {
      if (!Number.isFinite(n)) throw Error(k + ' not finite')
      if (!(k in high) || high[k].n < n) high[k] = { n: round(n), t: round(w.now) }
    }
    const uv = (p) => {
      const a = p.clone().project(c)
      return [a.x, a.y, a.z].map(round)
    }
    const visible = ([x, y, z]) => Math.abs(x) < 0.999 && Math.abs(y) < 0.999 && Math.abs(z) < 1
    let prev
    for (let frame = 0; frame < frames; frame++) {
      if (frame) l.tick(2)
      l.pose()
      l.scene.updateMatrixWorld()
      c.updateMatrixWorld()
      const t = w.now,
        lesson = l.lesson,
        s = lesson.stage
      l.picks.refresh(innerWidth, innerHeight)
      const data = {
        eye: c.position.clone(),
        axis: c.quaternion.clone(),
        wing: o.insect.clone(),
        turn: m.root.quaternion.clone(),
        size: m.root.scale.x,
        hand: o.right.root.position.clone(),
        left: o.left.root.position.clone(),
        palm: o.right.root.quaternion.clone(),
        otherPalm: o.left.root.quaternion.clone(),
        radius: o.right.bones.Radius.quaternion.clone(),
        vessel: o.rose.quaternion.clone(),
        gift: o.mint.quaternion.clone(),
        wingPose: m.left.rotation.y,
        rose: o.rose.visible ? o.rose.position.clone() : null,
        mint: o.mint.visible ? o.mint.position.clone() : null,
      }
      if (prev) {
        for (const k of ['eye', 'hand', 'left', 'wing', 'rose', 'mint']) {
          if (!data[k] || !prev[k]) {
            if (!!prev[k] !== !!data[k]) switches.push([k, round(t), !!data[k], uv(data[k] || prev[k])])
            continue
          }
          const d = data[k].distanceTo(prev[k])
          max(k, d * 60)
          if (d > 0.083) jumps.push([k, round(t), round(d)])
        }
        for (const k of ['axis', 'turn', 'palm', 'otherPalm', 'radius', 'vessel', 'gift']) {
          max(k, data[k].angleTo(prev[k]) * 60)
        }
        max('size', Math.abs(data.size - prev.size))
        max('wingPose', Math.abs(data.wingPose - prev.wingPose))
      }
      // A grounded look when the collectors take the jar. Measure the eye
      // offsets in socket radii using the same dimensions as wardrobe.ts.
      // Look at world-space rotation too, as a shoulder can move the head.
      if (l.encounter.moth.root !== guide) throw Error('Guide was replaced at ' + t)
      if (t >= 79) {
        for (const actor of l.encounter.cast) {
          const who = actor.root.name
          const gaze = actor.complexion.gaze.value.clone()
          gaze.set((gaze.x * 0.024) / 0.046, (gaze.y * 0.024) / 0.021)
          // Breath scales the chest non-uniformly. A decomposed child rotation
          // can be slightly short of unit length, but angleTo requires unit input.
          const head = actor.bones.Head.getWorldQuaternion(c.quaternion.clone())
          max(who + 'NormError', Math.abs(1 - head.length()))
          head.normalize()
          // Check a real face axis as well. This avoids relying on decomposition.
          const facing = c.position.clone().set(0, 0, 1).transformDirection(actor.bones.Head.matrixWorld)
          max(who + 'Offset', Math.max(Math.abs(gaze.x), Math.abs(gaze.y)))
          const recent = prev[who]
          if (recent) {
            max(who + 'Glance', gaze.distanceTo(recent.gaze))
            max(who + 'Head', head.angleTo(recent.head) * 60)
            max(who + 'Face', facing.angleTo(recent.facing) * 60)
          }
          data[who] = { head, gaze, facing }
        }
      }
      prev = data
      // Sample through the actual skinned triangles. A toe joint can sit
      // in the frame yet be hidden by the bent knee in front of it.
      if (frame >= 230 && frame < 280) {
        const ray = l.picks.ray
        for (const side of ['L', 'R']) {
          const tip = o.legs.b['Toe' + side].getWorldPosition(c.position.clone())
          const foot = o.legs.b['Foot' + side].getWorldPosition(c.position.clone())
          const focus = tip.clone().lerp(foot, -0.16)
          const [x, y, z] = uv(focus)
          ray.setFromCamera({ x, y }, c)
          const first = ray.intersectObjects([o.legs.root, o.left.root, o.right.root], true)[0]
          soles.push({
            t: round(t),
            side,
            seen: visible([x, y, z]),
            mesh: first?.object.name,
            height: first && round(first.point.y - w.land.height(first.point.x, first.point.z)),
            lift: round(o.legs.steps[side === 'L' ? 0 : 1].lift),
          })
        }
      }
      const bug = uv(o.insect),
        gone = !visible(bug),
        slot = lost.at(-1)
      if (gone) {
        if (slot && t - slot[1] < 0.024) slot[1] = round(t)
        else lost.push([round(t), round(t)])
      }
      if (!(frame % 15))
        at.push({
          t: round(t),
          eye: w.eye.map(round),
          look: [round(w.yaw), round(w.pitch)],
          bug,
          xyz: o.insect.toArray().map(round),
          hand: uv(data.hand),
          time: round(w.time),
          hover: round(w.hovering),
          lead: round(w.leading),
          rose: data.rose ? uv(data.rose) : null,
          mint: data.mint ? uv(data.mint) : null,
        })
      if (s === 'equipped' && data.rose) clips.push(round(t))
      if (t > 69.76) {
        max('inside', o.insect.distanceTo(o.rose.position))
        if (!o.rose.visible || !m.root.visible) missing.push(round(t))
      }
      if (!items.length || items.at(-1).stage !== s) {
        items.push({ t: round(t), stage: s, item: lesson.item, seen: l.picks.points.map((p) => p.id) })
      }
    }
    return {
      frames,
      soles,
      high,
      jumps,
      missing,
      clips,
      lost,
      switches,
      items,
      record: l.lesson.record,
      events: l.events,
      at,
    }
  })
  writeFileSync(folder + 'continuity-' + width + '.json', JSON.stringify(stats, null, 1))
  const { high, lost, jumps, missing, clips, switches, items, events, frames } = stats
  console.log(width, frames, JSON.stringify(high))
  console.log(
    'Offscreen',
    JSON.stringify(lost.slice(0, 12)),
    'Switches',
    JSON.stringify(switches.slice(0, 8)),
  )
  console.log('Jumps', jumps.length, JSON.stringify(jumps.slice(0, 4)))
  console.log('Stance', stats.soles.length, JSON.stringify(stats.soles.slice(0, 2)))
  assert.equal(stats.soles.length, 100)
  assert.ok(
    stats.soles.every(
      (s) =>
        s.seen &&
        s.mesh === (s.side === 'L' ? 'Left_shin' : 'Right_shin') &&
        s.lift < 0.0001 &&
        s.height > 0 &&
        s.height < 0.09,
    ),
    JSON.stringify(stats.soles),
  )
  assert.equal(items.at(-1).stage, 'complete')
  assert.equal(events.filter((e) => e.name.startsWith('line')).length, 7)
  assert.equal(missing.length + clips.length, 0)
  assert.equal(high.size.n, 0, 'The butterfly changed scale')
  for (const who of ['Venn', 'Nella']) {
    assert.ok(high[who + 'Offset'].n < 0.13, who + ' gaze exceeded the eye socket limit')
    assert.ok(high[who + 'Glance'].n < 0.02, who + ' gaze snapped at the handoff')
    assert.ok(
      high[who + 'Head'].n < 1.5 && high[who + 'Face'].n < 1.5,
      who + ' turned too fast on the return',
    )
  }
  assert.ok(high.inside.n < 0.022 && high.eye.n < 1.62 && high.axis.n < 2.35)
  if (!process.env.INSPECT) {
    assert.ok(high.wing.n < 4.92 && high.hand.n < 4.92 && high.mint.n < 4.92 && high.rose.n < 4.92)
    assert.equal(jumps.length, 0)
    // A stable wrist centre can hide a near-instant palm reversal. Check
    // the orientation of both hands and vessels as well as their path.
    for (const [joint, limit] of Object.entries({ palm: 16, otherPalm: 4, radius: 24, vessel: 5, gift: 5 }))
      assert.ok(high[joint].n < limit, joint + ' spun at ' + JSON.stringify(high[joint]))
  }
  await p.close()
}
try {
  await measure(540, 960)
  if (!process.env.SHORT) await measure(1080, 675)
} finally {
  await b.close()
}
