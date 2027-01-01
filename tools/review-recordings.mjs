// Local, read-only review. Run from the repository root.
// node tools/review-recordings.mjs               study segments on the closed lists
// node tools/review-recordings.mjs --through=2026-12-27-part-4  stop with this named visit
// node tools/review-recordings.mjs --production  staged MP4s that match the Drive manifest
// Re-running refreshes reports and reuses files whose source digests have not changed.
// Requires Node and existing ffmpeg/ffprobe on PATH. No install or network access.
import { execFileSync, spawn } from 'node:child_process'
import { createHash } from 'node:crypto'
import { createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { setTimeout as wait } from 'node:timers/promises'

const root = 'output/dragaea-study'
const through = process.argv.find(a => a.startsWith('--through='))?.slice(10)
if (through && (!/^\d{4}-\d{2}-\d{2}(?:-part-\d+)?$/.test(through) || !existsSync(join(root,through,'video','run.csv'))))
  throw Error('Unknown final study visit')
const out = 'output/anemoia-review/frames'
const W = 320, H = 134, bytes = W * H * 3
const read = file => readFileSync(file, 'utf8').replace(/^\uFEFF/, '')
const json = file => JSON.parse(read(file))
const save = (file, data) => writeFileSync(file, JSON.stringify(data, null, 2) + '\n')
const lines = file => read(file).trim().split(/\r?\n/).filter(Boolean)
const nameOf = file => relative(root, file).replaceAll('\\', '/')
const csv = (file, rows) => writeFileSync(file, rows.map(row => row.map(value =>
  /[",\n]/.test(String(value)) ? '"' + String(value).replaceAll('"', '""') + '"' : String(value)
).join(',')).join('\n') + '\n')
const stamp = file => {
  const { size, mtimeMs } = statSync(file)
  return { size, mtimeMs }
}
const unchanged = (file, before) => {
  if (!existsSync(file)) return false
  const after = stamp(file)
  return before.size === after.size && before.mtimeMs === after.mtimeMs
}
const digest = async file => {
  const h = createHash('sha256')
  for await (const chunk of createReadStream(file)) h.update(chunk)
  return h.digest('hex')
}
const ff = ['-nostdin', '-hide_banner', '-v', 'error', '-xerror', '-cpucount', '2', '-filter_threads', '1', '-threads', '1']
const probe = file => JSON.parse(execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0',
  '-show_entries', 'stream=codec_name,width,height,time_base,nb_frames,start_time,duration,r_frame_rate,pix_fmt', '-of', 'json', file])).streams[0]

// Compare all RGB samples in the reduced view. Preserve a local-change signal for small
// HUD changes which hardly move the global mean. Tiles cover 1/10 x 1/8 of the image.
function compare(a, b, w = W, h = H) {
  if (!b) return ['', '', '']
  const tiles = new Float64Array(80)
  let sum = 0
  for (let y = 0, i = 0; y < h; y++) {
    const row = Math.floor(y * 8 / h) * 10
    for (let x = 0; x < w; x++, i += 3) {
      const d = Math.abs(a[i] - b[i]) + Math.abs(a[i+1] - b[i+1]) + Math.abs(a[i+2] - b[i+2])
      tiles[row + Math.floor(x * 10 / w)] += d
      sum += d
    }
  }
  for (let k = 0; k < tiles.length; k++) {
    const r = Math.floor(k / 10)
    tiles[k] /= 3 * (w/10) * (Math.ceil((r+1) * h / 8) - Math.ceil(r * h / 8))
  }
  const peak = Math.max(...tiles)
  return [(sum / a.length).toFixed(5), peak.toFixed(5), tiles.indexOf(peak)]
}

function sheet(buffer, layout, filter, file, size = W+'x'+H) {
  execFileSync('ffmpeg', [...ff, '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-video_size', size, '-i', 'pipe:0',
    '-vf', filter+'tile='+layout, '-frames:v', '1', '-q:v', '2', '-threads', '1', '-y', file], { input: buffer })
}

// Keep one segment at a time. The framehash output uses original stream ticks and
// full-resolution decoded pixels, independent of the downscaled comparison images.
async function decode(file, stream, dest, previous, production) {
  const args = [...ff, '-copyts', '-i', file, '-map', '0:v:0', '-c:v', 'rawvideo', '-threads', '1',
    '-fps_mode', 'passthrough', '-enc_time_base:v', 'demux', '-f', 'framehash', '-hash', 'sha256', 'pipe:3']
  if (dest || production) args.push('-map', '0:v:0', '-vf', production?.filter ?? 'scale=320:134:flags=area', '-threads', '1', '-pix_fmt', 'rgb24',
    '-fps_mode', 'passthrough', '-f', 'rawvideo', 'pipe:1')
  const proc = spawn('ffmpeg', args, { windowsHide: true, stdio: ['ignore','pipe','pipe','pipe'] })
  const raw = [], hashes = [], errors = []
  proc.stdout.on('data', x => production ? production.push(x) : raw.push(x))
  proc.stdio[3].on('data', x => hashes.push(x))
  proc.stderr.on('data', x => errors.push(x))
  const code = await new Promise((resolve, reject) => {
    proc.on('error', reject)
    proc.on('close', resolve)
  })
  if (code) throw Error(file + ' ' + Buffer.concat(errors))
  const report = Buffer.concat(hashes).toString()
  if (!report.includes('#tb 0: ' + stream.time_base + '\n')) throw Error('Unexpected timescale for ' + file)
  const frames = report.trim().split(/\r?\n/).filter(s => !s.startsWith('#')).map(line => {
    const [, , pts, ticks, , hash] = line.split(/,\s*/)
    return { pts: +pts, ticks: +ticks, hash }
  })
  if (frames.length !== +stream.nb_frames || !frames.length) throw Error('Frame count mismatch for ' + file)
  if (production) return production.finish(frames)
  if (!dest) return { frames }
  const data = Buffer.concat(raw)
  if (data.length !== bytes * frames.length || frames.length > 450) throw Error('Unexpected segment length for ' + file)
  const frame = i => data.subarray(i * bytes, (i + 1) * bytes)
  for (let i = 0; i < frames.length; i++) {
    const current = frame(i)
    frames[i].change = compare(current, previous)
    previous = current
  }
  // 15 columns, each full row is one second in this capture. No frame sampling.
  sheet(data, '15x'+Math.ceil(frames.length / 15), 'scale=96:40:flags=area,', dest + '-all.jpg')
  // The focused plate samples stable views as well as the strongest transitions.
  const picks = new Set([0, frames.length - 1])
  for (let i = 14; i < frames.length; i += 30) picks.add(i)
  const rank = frames.map(({ change: [mean, max] }, i) => ({ i, score: +mean + 0.18 * max }))
    .sort((a,b) => b.score-a.score)
  for (const { i } of rank) {
    if (picks.size >= 24) break
    if ([...picks].every(j => Math.abs(j-i) >= 4)) picks.add(i)
  }
  const selected = [...picks].sort((a,b) => a-b)
  sheet(Buffer.concat(selected.map(frame)), '4x6', '', dest + '-focus.jpg')
  writeFileSync(dest + '-last.rgb', previous)
  return { frames, selected }
}

function annotations(folder, timeline) {
  const rows = [['source', 'line', 'seconds', 'frame', 'segment', 'frame_in_segment', 'label', 'evidence']]
  for (const source of ['events', 'transitions']) {
    const f = join(folder, source + '.csv')
    if (!existsSync(f)) continue
    // The study exports quoted, single-line CSV fields, with doubled embedded quotes.
    lines(f).slice(1).forEach((line, i) => {
      const fields = [...line.matchAll(/"((?:[^"]|"")*)"/g)].map(m => m[1].replaceAll('""','"'))
      if (fields.length !== 7) throw Error(f + ' unexpected row ' + (i+2))
      const event = source === 'events', t = Number(fields[event ? 0 : 4])
      const idx = timeline.findIndex(r => +r[1] >= t - 0.000001)
      const entry = timeline[idx]
      rows.push([source, i + 2, t, entry ? entry[0] : 'outside snapshot', entry?.[2] ?? '', entry?.[3] ?? '',
        fields[2], fields[event ? 4 : 6]])
    })
  }
  return rows
}

async function review(folder) {
  const id = nameOf(folder), dir = join(out, id), video = join(folder, 'video')
  mkdirSync(dir, { recursive: true })
  const list = existsSync(join(video, 'complete.csv')) ? 'complete.csv' : 'run.csv'
  const canonical = lines(join(video, list)).map(r => r.split(',')[0])
  const aliases = existsSync(join(video, 'caves.csv')) ? lines(join(video, 'caves.csv')).map(r => r.split(',')[0]) : []
  const progress = readdirSync(video).filter(n => n.endsWith('.progress'))
  const stopped = progress.length > 0 && progress.every(n => lines(join(video, n)).at(-1) === 'progress=end')
  const snapshot = new Map()
  const skipped = []
  for (const n of [...canonical, ...aliases]) {
    if (!/^(?:run|caves)-\d+\.mp4$/.test(n)) throw Error('Unexpected segment filename')
    const file = join(video, n)
    if (existsSync(file)) snapshot.set(file, stamp(file))
  }
  const joined = join(folder, 'session.mp4')
  if (stopped && existsSync(joined)) snapshot.set(joined, stamp(joined))
  await wait(1500)
  const safe = f => snapshot.has(f) && unchanged(f, snapshot.get(f)) && Date.now() - snapshot.get(f).mtimeMs > 2500
  const sources = [], timeline = [], byHash = new Map(), proof = [], jumps = []
  let previous, previousHash, elapsed = 0
  for (const [i,n] of canonical.entries()) {
    const file = join(video, n), dest = join(dir, n.slice(0,-4))
    if (n !== 'run-'+String(i).padStart(3,'0')+'.mp4' || !safe(file)) {
      skipped.push('Stopped before missing, unstable or non-contiguous ' + n)
      break
    }
    const sha256 = await digest(file)
    let result = existsSync(dest+'.json') ? json(dest+'.json') : undefined
    if (result?.sha256 !== sha256 || result.previousHash !== previousHash || result.frames.length !== +result.stream.nb_frames ||
      !['-all.jpg','-focus.jpg','-last.rgb'].every(s => existsSync(dest+s))) {
      const stream = probe(file)
      if (stream.r_frame_rate !== '15/1' || +stream.nb_frames > 450) throw Error('Expected 15 Hz study segment ' + n)
      const details = await decode(file, stream, dest, previous)
      if (!safe(file)) throw Error('Changed during scan ' + file)
      result = { sha256, previousHash, stream, ...details }
      save(dest+'.json', result)
      console.log(id, n, result.frames.length, 'frames')
    }
    if (!safe(file)) throw Error('Changed after scan ' + file)
    const { stream, frames, selected } = result
    const [num, den] = stream.time_base.split('/').map(Number)
    const start = timeline.length
    for (const [index, frame] of frames.entries()) {
      const seconds = elapsed + (frame.pts-frames[0].pts)*num/den
      if (index && frame.pts !== frames[index-1].pts + frames[index-1].ticks) jumps.push([n,index,frame.pts])
      timeline.push([timeline.length, seconds.toFixed(6), n, index, frame.pts, frame.ticks, stream.time_base,
        frame.hash, frame.hash === previousHash ? 1 : 0, ...frame.change, selected.includes(index) ? 1 : 0])
      previousHash = frame.hash
    }
    const metadata = { name: n, sha256, start, count: frames.length, stream }
    // Some segment starts have a positive edit-list offset. Chrome clamps seeks
    // to the track duration and can otherwise miss the last frame of that clip.
    if (frames[0].pts !== 0) {
      const remux = dest + '-review.mp4'
      if (!existsSync(remux) || result.reviewDigest !== await digest(remux)) {
        execFileSync('ffmpeg', [...ff, '-i', file, '-map', '0:v:0', '-c', 'copy', '-y', remux])
        const adjusted = probe(remux)
        const check = await decode(remux, adjusted)
        if (adjusted.time_base !== stream.time_base || frames.length !== check.frames.length ||
          check.frames.some((f,k) => f.hash !== frames[k].hash || f.pts !== frames[k].pts - frames[0].pts))
          throw Error('Frame mismatch in local review copy ' + remux)
        result.reviewDigest = await digest(remux)
        save(dest+'.json',result)
      }
      metadata.reviewDigest = result.reviewDigest
      metadata.reviewOffset = frames[0].pts
    }
    sources.push(metadata)
    byHash.set(sha256, n)
    previous = readFileSync(dest+'-last.rgb')
    elapsed += (frames.at(-1).pts + frames.at(-1).ticks - frames[0].pts)*num/den
  }
  for (const n of aliases) {
    const file = join(video, n)
    if (!safe(file)) { skipped.push(n); continue }
    const sha256 = await digest(file), duplicateOf = byHash.get(sha256)
    if (!duplicateOf) throw Error('Unmatched alias ' + file)
    proof.push({ name:n, sha256, duplicateOf })
  }
  const joinedReview = { name: 'session.mp4', status: 'skipped while capture is active or join unstable' }
  // A study can publish an earlier partial join during a long capture. Wait for
  // one at least as recent as the final closed segment before trusting it.
  const lastVideo = sources.length && join(video,sources.at(-1).name)
  if (stopped && safe(joined) && lastVideo && sources.length === canonical.length &&
      snapshot.get(joined).mtimeMs >= snapshot.get(lastVideo).mtimeMs) {
    const sha256 = await digest(joined), stream = probe(joined)
    const receipt = join(dir,'joined.json')
    let result = existsSync(receipt) ? json(receipt) : undefined
    if (result?.sha256 !== sha256) {
      console.log('Checking joined stream', id)
      result = { sha256, stream, ...await decode(joined, stream) }
      if (!safe(joined)) throw Error('Joined stream changed during scan')
      save(receipt, result)
    }
    const mismatches = result.frames.flatMap((frame,i) => timeline[i]?.[7] === frame.hash ? [] : [i])
    const [num, den] = stream.time_base.split('/').map(Number)
    const timeMismatches = result.frames.flatMap((frame,i) => timeline[i] &&
      Math.abs((frame.pts-result.frames[0].pts)*num/den - timeline[i][1]) < 1e-6 ? [] : [i])
    Object.assign(joinedReview, { sha256, stream, mismatches, timeMismatches, status:
      mismatches.length || timeMismatches.length || timeline.length !== result.frames.length ?
        'different or incomplete' : 'all decoded hashes match in order' })
  }
  for (const name of readdirSync(video).filter(n => n.endsWith('.mp4'))) {
    if (!canonical.includes(name) && !aliases.includes(name)) skipped.push('Outside closed list at snapshot: ' + name)
  }
  const notes = annotations(folder,timeline)
  csv(join(dir, 'annotations.csv'), notes)
  save(join(dir, 'events.json'), notes.slice(1).filter(row => row[0] === 'events' && Number.isInteger(row[3]))
    .map(row => [row[3],row[6],row[7]]))
  csv(join(dir, 'frames.csv'), [['index','seconds','segment','segment_frame','pts','duration_ticks','time_base','sha256_pixels',
    'exact_repeat','mean_abs_rgb','max_tile_mean','tile_row_major_10x8','on_focus_sheet'], ...timeline])
  const summary = { id, list, stopped, seconds: elapsed, count: timeline.length, exactRepeats: timeline.filter(r=>r[8]).length,
    notes: notes.length - 1, jumps, skipped, joinedReview, proof, sources }
  save(join(dir,'summary.json'), summary)
  console.log(id, timeline.length, 'frames', elapsed, 'seconds', joinedReview.status, skipped)
  return summary
}

// Production films can be several thousand frames long and have different aspect
// ratios. Process them in pages and discard the raw RGB data after writing each page.
function pages(stream, dest) {
  const portrait = stream.height > stream.width
  const [w,h,cols,rows] = portrait ? [180,320,24,14] : [320,180,16,21]
  const size = w+'x'+h
  const frameSize = w*h*3, capacity = cols*rows
  const changes = [], selected = [], focus = []
  const page = Buffer.allocUnsafe(frameSize*capacity)
  let written = 0, pageNumber = 0, previous
  function flush() {
    if (!written) return
    if (written % frameSize) throw Error('Partial RGB frame')
    const prefix = join(dest, 'page-'+String(pageNumber++).padStart(3,'0'))
    const n = written / frameSize
    const frame = i => page.subarray(i*frameSize, (i+1)*frameSize)
    const start = changes.length
    let strongest = 0, best = -1
    for (let i = 0; i < n; i++) {
      const current = frame(i)
      const change = compare(current,previous,w,h)
      changes.push(change)
      const score = +change[0] + 0.18 * +change[1]
      if (score > best) { strongest = i; best = score }
      previous = current
    }
    previous = Buffer.from(previous)
    const picks = new Set([0, strongest, n-1])
    const stride = Math.max(12,Math.floor(+stream.nb_frames / 36))
    for (let i = (stride - start % stride) % stride; i < n; i += stride) picks.add(i)
    for (const i of [...picks].sort((a,b) => a-b)) {
      selected.push(start+i)
      focus.push(Buffer.from(frame(i)))
    }
    sheet(page.subarray(0,written), cols+'x'+Math.ceil(n/cols), 'scale='+(portrait?'54:96':'96:54')+':flags=area,', prefix+'.jpg', size)
    written = 0
  }
  return {
    filter: 'scale='+w+':'+h+':force_original_aspect_ratio=decrease:flags=area,pad='+w+':'+h+':(ow-iw)/2:(oh-ih)/2',
    push(chunk) {
      for (let offset = 0; offset < chunk.length;) {
        const count = chunk.copy(page, written, offset)
        offset += count
        written += count
        if (written === page.length) flush()
      }
    },
    finish(frames) {
      flush()
      if (frames.length !== changes.length) throw Error('Missing RGB frames')
      for (let i=0; i < focus.length; i += 24) {
        const block = focus.slice(i,i+24), columns = portrait ? 8 : 4
        sheet(Buffer.concat(block), columns+'x'+Math.ceil(block.length/columns), '', join(dest,'focus-'+i/24+'.jpg'), size)
      }
      frames.forEach((frame, i) => { frame.change = changes[i] })
      return { frames, selected, cols, capacity, pageCount:pageNumber }
    }
  }
}

async function production() {
  const drive = 'output/anemoia-review/drive', staging = join(drive,'video')
  const dir = join(out,'production')
  mkdirSync(dir,{ recursive:true })
  const index = json(join(drive,'video-index.json'))
  const staged = new Map()
  for (const name of readdirSync(staging).filter(n => /\.mp4$/i.test(n))) {
    const file = join(staging, name)
    const before = stamp(file)
    if (Date.now() - before.mtimeMs < 2500) continue
    const sha256 = await digest(file)
    if (unchanged(file,before)) staged.set(sha256, { file, before })
  }
  const summary = []
  for (const { sha256, path } of index) {
    const key = sha256.slice(0,12), dest = join(dir,key)
    const receipt = join(dest,'summary.json')
    const source = staged.get(sha256)
    if (!source) { summary.push({ sha256, path, status:'not staged' }); continue }
    const { file, before } = source
    if (!unchanged(file,before)) throw Error('Changed before scan ' + file)
    let result = existsSync(receipt) ? json(receipt) : undefined
    const cached = result?.sha256 === sha256 && existsSync(join(dest,'frames.csv')) &&
      Array.from({length:result.pageCount},(_,i)=>join(dest,'page-'+String(i).padStart(3,'0')+'.jpg')).every(existsSync) &&
      Array.from({length:Math.ceil(result.selected.length/24)},(_,i)=>join(dest,'focus-'+i+'.jpg')).every(existsSync)
    if (!cached) {
      mkdirSync(dest, { recursive:true })
      const stream = probe(file)
      console.log('Scanning', key, path, stream.nb_frames)
      const { frames, ...sheets } = await decode(file, stream, null, null, pages(stream,dest))
      if (!unchanged(file,before)) throw Error('Changed during scan ' + file)
      const [num, den] = stream.time_base.split('/').map(Number)
      const jumps = [], durations = new Set()
      let exactRepeats = 0
      const timeline = frames.map((frame,i) => {
        const repeated = i > 0 && frame.hash === frames[i-1].hash
        if (repeated) exactRepeats++
        if (i && frame.pts !== frames[i-1].pts + frames[i-1].ticks) jumps.push(i)
        durations.add(frame.ticks)
        return [i, ((frame.pts-frames[0].pts)*num/den).toFixed(6), frame.pts, frame.ticks, stream.time_base, frame.hash,
          repeated ? 1 : 0, ...frame.change, Math.floor(i/sheets.capacity), sheets.selected.indexOf(i)]
      })
      csv(join(dest, 'frames.csv'), [['index','seconds','pts','duration_ticks','time_base','sha256_pixels',
        'exact_repeat','mean_abs_rgb','max_tile_mean','tile_row_major_10x8','page','focus_tile_or_minus_one'], ...timeline])
      result = { sha256, path, status:'decoded', stream, count:frames.length, exactRepeats, jumps, durations:[...durations], ...sheets }
      save(receipt,result)
    }
    summary.push({ ...result, file: relative(staging,file) })
    save(join(dir,'coverage-in-progress.json'),summary)
  }
  save(join(dir,'coverage.json'), summary)
  console.log('Production frames', summary.reduce((sum,x)=>sum+(x.count??0),0), 'across',
    summary.filter(x => x.status === 'decoded').length, 'of', index.length, 'sources')
}

mkdirSync(out, { recursive:true })
if (process.argv.includes('--production')) await production()
else {
  const report = { started: new Date().toISOString(), sessions: [] }
  for (const folder of readdirSync(root).sort((a,b)=>a.localeCompare(b,'en',{numeric:true}))) {
    if (existsSync(join(root,folder,'video','run.csv'))) report.sessions.push(await review(join(root,folder)))
    if (folder === through) break
  }
  // A bounded review must not traverse later captures, even for its exclusion list.
  const scope = through ? [...report.sessions.map(s => s.id),'player-test'] : ['']
  report.excluded = scope.filter(dir => existsSync(join(root,dir)))
    .flatMap(dir => readdirSync(join(root,dir),{ recursive:true }).map(n => join(dir,n)))
    .filter(n => n.endsWith('.mp4'))
    .map(n => n.replaceAll('\\','/')).filter(n => !report.sessions.some(s => n === s.id+'/session.mp4' || n.startsWith(s.id+'/video/')))
  // The player-test contains a synthetic animation. Verify it separately and keep
  // its frames out of the gameplay timeline and evidence totals.
  const fixture = join(root, 'player-test/part-2-fixture/synthetic.mp4')
  if (existsSync(fixture)) {
    const before = stamp(fixture)
    await wait(1500)
    if (unchanged(fixture,before) && Date.now() - before.mtimeMs > 2500) {
      const sha256 = await digest(fixture), stream = probe(fixture), dest = join(out,'fixture')
      mkdirSync(dest, { recursive:true })
      const result = await decode(fixture,stream,null,null,pages(stream,dest))
      if (!unchanged(fixture,before)) throw Error('Changed during scan ' + fixture)
      save(join(dest,'summary.json'), { sha256, stream, ...result })
      report.synthetic = { name:nameOf(fixture), sha256, count:result.frames.length }
    }
  }
  report.finished = new Date().toISOString()
  save(join(out,'coverage.json'), report)
}

// Embed only local paths and compact frame metadata. No server, external requests
// or connection to the recorder is necessary. Retain the full hashes in the CSVs.
const sources = [], missing = []
const audit = { study: [], overlap: {} }
const pixels = new Map()
const totals = { frames:0, seconds:0, pages:0, focusPages:0, selected:0, repeats:0, jumps:0 }
function add(title, dir, clips, events = []) {
  const study = clips[0].study
  const hashes = new Set()
  const key = dir.split('/').at(-1)
  const frames = lines(join(out,dir,'frames.csv')).slice(1).map((row,i) => {
    const fields = row.split(',')
    if (+fields[0] !== i) throw Error('Wrong frame index in ' + dir)
    const offset = study ? 2 : 0
    const hash = fields[5+offset]
    hashes.add(hash)
    if (!study) {
      const prior = pixels.get(hash)
      if (prior) (audit.overlap[key+' after '+prior[0]] ??= []).push([i,prior[1]])
      else pixels.set(hash,[key,i])
      totals.seconds += +fields[3]/clips[0].rate
    }
    return [+fields[1], +fields[2+offset], +fields[3+offset], +fields[7+offset], +fields[8+offset]]
  })
  if (frames.length !== clips.reduce((s,c)=>s+c.count,0)) throw Error('Wrong frame count in ' + dir)
  sources.push({ title, dir, clips, events, frames })
  return hashes.size
}
const studyReport = join(out,'coverage.json'), productionReport = join(out,'production/coverage.json')
if (existsSync(studyReport)) {
  const report = json(studyReport)
  audit.started = report.started
  audit.finished = report.finished
  for (const session of report.sessions) {
    if (!session.count) continue
    const dir = session.id, events = join(out,dir,'events.json')
    const clips = session.sources.map(({ start,count,name,stream,reviewOffset }) => ({
      study:true, start,count, name, reviewOffset, rate:+stream.time_base.split('/')[1]/+stream.time_base.split('/')[0],
      file:reviewOffset ? encodeURIComponent(dir)+'/'+name.replace('.mp4','-review.mp4') :
        '../../dragaea-study/'+encodeURIComponent(dir)+'/video/'+name
    }))
    const distinct = add('Study · '+dir, dir, clips, existsSync(events) ? json(events) : [])
    const tags = lines(join(out,dir,'annotations.csv')).slice(1)
    audit.study.push({name:dir,segments:clips.length,frames:session.count,seconds:session.seconds,
      repeats:session.exactRepeats,distinct,jumps:session.jumps.length,events:tags.filter(t=>t.startsWith('events,')).length,
      transitions:tags.filter(t=>t.startsWith('transitions,')).length,outside:tags.filter(t=>t.includes('outside snapshot')).length,
      skipped:session.skipped,joined:session.joinedReview.status,timeDiff:session.joinedReview.timeMismatches?.length})
    missing.push(...session.skipped.map(note => dir+' · '+note))
  }
}
if (existsSync(productionReport)) {
  for (const { sha256,path,file,count,stream,capacity,cols,pageCount,selected,exactRepeats,jumps } of json(productionReport)) {
    if (!file) { missing.push(path); continue }
    totals.frames += count
    totals.pages += pageCount
    totals.focusPages += Math.ceil(selected.length/24)
    totals.selected += selected.length
    totals.repeats += exactRepeats
    totals.jumps += jumps.length
    const dir = 'production/'+sha256.slice(0,12)
    add(file.replace(/\.mp4$/i,''),dir,[{
      name:file, file:'../drive/video/'+encodeURIComponent(file), start:0,count,capacity,cols,
      rate:+stream.time_base.split('/')[1]/+stream.time_base.split('/')[0]
    }])
  }
  audit.stats = { ...totals, seconds:+totals.seconds.toFixed(6), distinct:pixels.size }
}
if (sources.length) {
  save(join(out,'audit.json'),audit)
  const template = read(new URL('./review-recordings.html',import.meta.url))
  const data = JSON.stringify({ sources, missing }).replaceAll('<', '\\u003c')
  writeFileSync(join(out,'index.html'),template.replace('__INVENTORY__', () => data))
}
