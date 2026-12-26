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
    // the views load on demand (src/views.ts), not their styles: every style sheet is loaded with the page, the ones of
    // the components first. style.css and textures.css come after them, so that their rules win over a rule of a
    // component as specific as theirs
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [
            { name: 'global-styles', test: /[\\/]src[\\/](style|textures)\.css/, priority: 1 },
            { name: 'component-styles', test: /\.css$|[?&]type=style/ },
          ],
        },
      },
    },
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
