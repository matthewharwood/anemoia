import { defineConfig } from 'vite'
import { fileURLToPath } from 'node:url'
import { readFileSync } from 'node:fs'
const project = fileURLToPath(new URL('../', import.meta.url))
const arcade = ['arcade/cups.glb', ...Array.from({ length: 8 }, (_, i) => 'arcade/boss' + (i + 1) + '.glb')]
export default defineConfig({
  // Serve the native GLBs from one source. The portable build embeds these files
  // using the same asset resolver as the forest, without adding them to JS.
  plugins: [
    {
      name: 'anemoia-guardians',
      configureServer(server) {
        server.middlewares.use((req, res, next) => {
          const name = req.url?.split('?')[0].slice(1)
          if (!name || !arcade.includes(name)) return next()
          res.setHeader('Content-Type', 'model/gltf-binary')
          res.end(readFileSync(project + 'assets/' + name))
        })
      },
      generateBundle() {
        for (const fileName of arcade)
          this.emitFile({ type: 'asset', fileName, source: readFileSync(project + 'assets/' + fileName) })
      },
    },
  ],
  base: './',
  server: { fs: { allow: [project + 'assets', project + 'web'] } },
  build: { target: 'es2022', chunkSizeWarningLimit: 850 },
})
