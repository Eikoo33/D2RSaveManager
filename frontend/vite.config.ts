import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// Le backend écoute sur 8080 ; le front y relaie les appels /api.
const backend = process.env.BACKEND_URL ?? 'http://127.0.0.1:8080'
const proxy = {
  '/api': { target: backend, changeOrigin: true },
}

export default defineConfig({
  plugins: [vue()],
  build: {
    // images des objets (assets/bases, assets/charms, assets/items, assets/jewelry, assets/uniques) : fichiers séparés, mis en cache, plutôt qu'intégrées au JS
    assetsInlineLimit: (file: string) => (/[\\/]assets[\\/](bases|charms|items|jewelry|uniques)[\\/]/.test(file) ? false : undefined),
  },
  server: {
    port: Number(process.env.FRONT_PORT ?? 5173),
    strictPort: true,
    proxy,
  },
  preview: {
    port: Number(process.env.FRONT_PORT ?? 5173),
    proxy,
  },
})
