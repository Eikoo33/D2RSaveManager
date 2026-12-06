import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// Le backend Java écoute sur 8080 ; le front y relaie les appels /api.
const backend = process.env.BACKEND_URL ?? 'http://127.0.0.1:8080'

export default defineConfig({
  plugins: [vue()],
  server: {
    port: Number(process.env.FRONT_PORT ?? 5173),
    strictPort: true,
    proxy: { '/api': { target: backend, changeOrigin: true } },
  },
  preview: {
    port: Number(process.env.FRONT_PORT ?? 5173),
    proxy: { '/api': { target: backend, changeOrigin: true } },
  },
})
