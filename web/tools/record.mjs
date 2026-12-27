// Usage after npm run build:
// node tools/record.mjs ./grove.mp4 1080 1920 60
// Frame-by-frame WebGL capture from the production site. No HTML overlays,
// substituted footage, interpolated frames or baked sequence of cut scenes.
import { spawn, execFileSync } from 'node:child_process'
import { once } from 'node:events'
import {
  readFileSync,
  createReadStream,
  existsSync,
  mkdirSync,
  writeFileSync,
  mkdtempSync,
  rmSync,
  statSync,
} from 'node:fs'
import { createServer } from 'node:http'
import { fileURLToPath } from 'node:url'
import { extname, resolve, dirname, sep } from 'node:path'
import { tmpdir } from 'node:os'
import { randomUUID } from 'node:crypto'

const [path = 'playtest/First-Catch.mp4', width = '1080', height = '1920', rate = '60', duration = '94'] =
  process.argv.slice(2)
const w = Number(width),
  h = Number(height),
  fps = Number(rate),
  n = Number(duration) * fps
if (
  ![w, h, n, fps].every((i) => i > 0 && Number.isSafeInteger(i)) ||
  !Number.isInteger(120 / fps) ||
  w % 2 ||
  h % 2 ||
  w * h > 8500000
)
  throw Error('Use even dimensions, at most 8.5MP, and a frame rate that divides 120.')
const output = resolve(path)
const assets = fileURLToPath(new URL('../dist/', import.meta.url))
const work = mkdtempSync(tmpdir() + sep + 'grove-film-')
mkdirSync(dirname(output), { recursive: true })
const token = '/' + randomUUID()
const types = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
  '.mp3': 'audio/mpeg',
  '.ogg': 'audio/ogg',
  '.glb': 'model/gltf-binary',
}
// The display shader applies the sRGB transfer curve. Keep those code
// values and mark both the AVC stream and MP4 colour description.
const processVideo = spawn(
  'ffmpeg',
  [
    '-hide_banner',
    '-loglevel',
    'error',
    '-f',
    'rawvideo',
    '-pix_fmt',
    'rgba',
    '-s',
    w + 'x' + h,
    '-framerate',
    String(fps),
    '-i',
    'pipe:0',
    '-vf',
    'vflip,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p',
    '-c:v',
    'libx264',
    '-preset',
    process.env.PRESET || 'medium',
    '-crf',
    process.env.CRF || '15',
    '-colorspace',
    'bt709',
    '-color_trc',
    'iec61966-2-1',
    '-color_primaries',
    'bt709',
    '-g',
    String(2 * fps),
    '-an',
    work + '/capture.mp4',
  ],
  { stdio: ['pipe', 'ignore', 'inherit'] },
)
const videoExit = once(processVideo, 'exit')
let frames = 0,
  audio = false
const { promise: completed, resolve: finish, reject } = Promise.withResolvers()
const capture = async ({ w, h, n, fps, token }) => {
  const lab = window.grove,
    gl = lab.renderer.getContext()
  if (gl.drawingBufferWidth !== w || gl.drawingBufferHeight !== h) throw Error('Unexpected output size')
  const pixels = new Uint8Array(w * h * 4)
  const send = async (suffix, body) => {
    const response = await fetch(token + suffix, { method: 'POST', body })
    if (!response.ok) throw Error('Capture failed')
  }
  // Overlap one upload with the next draw without reordering frames.
  // Fetch snapshots BufferSource data before the next readback. Keeping
  // hundreds of temporary 9 MB Blob objects can exhaust Chrome's blob quota.
  let upload = Promise.resolve()
  const stamps = []
  for (let i = 0; i < n; i++) {
    if (i) lab.tick(120 / fps)
    lab.draw()
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, pixels)
    await upload
    upload = send('/frame', pixels)
    const state = lab.status()
    if (
      i === 0 ||
      stamps.at(-1).phase !== state.phase ||
      stamps.at(-1).lesson !== state.lesson ||
      stamps.at(-1).line !== state.line ||
      i === n - 1
    )
      stamps.push({ ...state, i })
  }
  await upload
  const err = gl.getError()
  if (err) throw Error('GL error ' + err)
  await send('/mix', await lab.pcm(n / fps))
  return stamps
}
// Serve this script only in this ephemeral renderer. Keep the target in
// a fixed-size frame so CSS pixels equal the requested encoding dimensions.
const script = `<script type="module">
const tell=value=>fetch("${token}/result",{method:'POST',body:JSON.stringify(value)})
addEventListener('error',e=>tell({error:e.message}))
addEventListener('unhandledrejection',e=>tell({error:String(e.reason)}))
try {
  const from=performance.now()
  while(document.body.dataset.settled!=='true'){
     if(performance.now()-from>60000)throw Error(document.getElementById('status').textContent)
     await new Promise(requestAnimationFrame)
  }
  const samples=await (${capture})(${JSON.stringify({ w, h, n, fps, token })})
  await tell({samples})
}catch(e){await tell({error:String(e)+' '+e.stack})}
</script>`

const server = createServer(async (req, res) => {
  try {
    const url = req.url.split('?')[0]
    if (req.method === 'GET' && url === token) {
      res.setHeader('Content-Type', 'text/html; charset=utf-8')
      res.end(
        `<!doctype html><link rel="icon" href="data:,"><style>body{margin:0;overflow:hidden}iframe{border:none}</style><iframe width="${w}" height="${h}" src="${token}/world?qa&tour&record${process.env.CLEAN ? '&clean' : ''}"></iframe>`,
      )
    } else if (req.method === 'GET' && url === token + '/world') {
      res.setHeader('Content-Type', 'text/html; charset=utf-8')
      const html = readFileSync(assets + 'index.html', 'utf8').replace('<head>', '<head><base href="/">')
      res.end(html.replace('</body>', () => script + '</body>'))
    } else if (req.method === 'POST' && url === token + '/result') {
      let result = ''
      for await (const chunk of req) {
        result += chunk
        if (result.length > 65536) throw Error('Unexpected report size')
      }
      const { samples, error } = JSON.parse(result)
      res.writeHead(204).end()
      if (error) reject(new Error(error))
      else finish(samples)
    } else if (req.method === 'POST' && (url === token + '/frame' || url === token + '/mix')) {
      const sound = url.endsWith('mix'),
        size = sound ? 48000 * Number(duration) * 4 : w * h * 4
      if (Number(req.headers['content-length']) !== size || (frames >= n && !sound) || audio)
        throw Error('Unexpected payload size')
      let count = 0
      const data = sound ? Buffer.alloc(size) : null
      for await (const chunk of req) {
        if (sound) chunk.copy(data, count)
        else if (!processVideo.stdin.write(chunk)) await once(processVideo.stdin, 'drain')
        count += chunk.length
      }
      if (count !== size) throw Error('Partial capture')
      if (sound) {
        writeFileSync(work + '/mix.pcm', data)
        audio = true
      } else if (++frames % (5 * fps) === 0)
        console.log('Captured', frames, '/', n, 'memory', Math.round(process.memoryUsage().rss / 1e6), 'MB')
      res.writeHead(204).end()
    } else if (req.method === 'GET') {
      const name = resolve(assets, url === '/' ? 'index.html' : url.slice(1))
      if (!name.startsWith(assets) || !statSync(name).isFile()) throw Error('Unknown file')
      res.setHeader('Content-Type', types[extname(name)] || 'application/octet-stream')
      createReadStream(name).pipe(res)
    } else res.writeHead(405).end()
  } catch (e) {
    console.error(e.message)
    res.writeHead(400).end()
  }
})
server.listen(0, '127.0.0.1')
await once(server, 'listening')

// Launch a private, isolated capture process. Keeping a debugger attached
// would serialize every 9 MB request a second time via the inspection API.
function chromeExecutable() {
  if (process.env.CHROME_BIN) return process.env.CHROME_BIN
  if (process.platform === 'darwin')
    return '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
  if (process.platform !== 'win32') return 'google-chrome'
  for (const key of ['ProgramFiles', 'ProgramFiles(x86)', 'LOCALAPPDATA']) {
    const base = process.env[key]
    if (!base) continue
    const exe = resolve(base, 'Google/Chrome/Application/chrome.exe')
    if (existsSync(exe)) return exe
  }
  return 'chrome.exe'
}
const chrome = spawn(
  chromeExecutable(),
  [
    '--user-data-dir=' + resolve(work, 'profile'),
    '--headless=new',
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-background-networking',
    '--disable-gpu-shader-disk-cache',
    '--disk-cache-size=10485760',
    '--disable-sync',
    '--disable-extensions',
    '--mute-audio',
    '--disable-background-timer-throttling',
    '--disable-renderer-backgrounding',
    '--disable-backgrounding-occluded-windows',
    '--enable-gpu',
    '--force-device-scale-factor=1',
    ...(process.platform === 'darwin' ? ['--use-angle=metal'] : []),
    '--window-size=' + w + ',' + (h + 160),
    'http://127.0.0.1:' + server.address().port + token,
  ],
  { stdio: ['ignore', 'ignore', process.env.LOG_CHROME ? 'inherit' : 'ignore'] },
)
const closed = once(chrome, 'close')
// A renderer can exit without closing Chrome itself under memory pressure.
// Do not leave the encoder waiting silently for a full hour in that case.
let lastProgress = -1
const watchdog = setInterval(() => {
  if (frames === lastProgress) reject(new Error('Renderer stalled at frame ' + frames))
  lastProgress = frames
}, 90000)
const deadline = setTimeout(
  () => reject(new Error('Capture timed out after ' + frames + ' frames')),
  Math.max(180000, n * 650),
)
try {
  const receipt = await Promise.race([
    completed,
    closed.then((code) => {
      throw new Error('Capture stopped ' + code)
    }),
  ])
  clearInterval(watchdog)
  clearTimeout(deadline)
  console.log(receipt.map(({ phase, lesson, i }) => [phase, lesson, (i / fps).toFixed(3)]))
  if (n / fps > 91 && receipt.at(-1).lesson !== 'complete') throw Error('Incomplete quest')
  writeFileSync(output.replace(/\.mp4$/i, '.frames.json'), JSON.stringify({ w, h, fps, n, receipt }, null, 2))
  if (frames !== n || !audio) throw Error('Capture issue at ' + frames + ' frames')
  processVideo.stdin.end()
  if ((await videoExit)[0] !== 0) throw Error('Video encoding failed')
  execFileSync('ffmpeg', [
    '-y',
    '-hide_banner',
    '-loglevel',
    'error',
    '-i',
    work + '/capture.mp4',
    '-f',
    's16le',
    '-ar',
    '48000',
    '-ac',
    '2',
    '-i',
    work + '/mix.pcm',
    '-c:v',
    'copy',
    '-bsf:v',
    'h264_metadata=colour_primaries=1:transfer_characteristics=13:matrix_coefficients=1',
    '-color_primaries',
    'bt709',
    '-color_trc',
    'iec61966-2-1',
    '-colorspace',
    'bt709',
    '-af',
    'volume=3dB,alimiter=limit=0.802:level=0:latency=1',
    '-c:a',
    'aac',
    '-b:a',
    '256k',
    '-movflags',
    '+faststart+write_colr',
    '-metadata',
    'title=Anemoia · First Catch',
    output,
  ])
  console.log(output, statSync(output).size)
} finally {
  clearInterval(watchdog)
  processVideo.stdin.end()
  clearTimeout(deadline)
  if (chrome.exitCode === null) chrome.kill()
  await closed.catch(() => {})
  server.close()
  if (processVideo.exitCode === null) processVideo.kill()
  rmSync(work, { recursive: true, force: true, maxRetries: 3 })
}
