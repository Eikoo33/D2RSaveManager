import { defineConfig, mergeConfig } from 'vite'
import application from './vite.config.ts'

// Build of the page of the overlay above the game (overlay.html), run by `npm run build` after the one of the
// application, into the same dist/. It is a build of its own: in a single one, Vite puts the style sheets that both
// pages read in a shared file, which the application then loads before the styles of its components instead of after
// them, and rules of equal weight change their winner.
export default mergeConfig(
  application,
  defineConfig({
    build: {
      // dist/ already holds the application, and the files of public/
      emptyOutDir: false,
      copyPublicDir: false,
      rolldownOptions: { input: 'overlay.html' },
    },
  }),
)
