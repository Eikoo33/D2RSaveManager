import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// The backend listens on 8080; the front end relays the /api calls to it.
const backend = process.env.BACKEND_URL ?? 'http://127.0.0.1:8080'
const proxy = {
  '/api': { target: backend, changeOrigin: true },
}

export default defineConfig({
  plugins: [vue()],
  build: {
    // images of the items (assets/bases, assets/charms, assets/items, assets/jewelry, assets/uniques): separate files,
    // cached, rather than bundled in the JS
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
