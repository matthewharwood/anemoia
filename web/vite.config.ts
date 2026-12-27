import { defineConfig } from 'vite'
import { fileURLToPath } from 'node:url'
const project = fileURLToPath(new URL('../', import.meta.url))
export default defineConfig({
  base: './',
  server: { fs: { allow: [project + 'assets', project + 'web'] } },
  build: { target: 'es2022', chunkSizeWarningLimit: 850 },
})
