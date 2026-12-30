import { defineConfig, mergeConfig } from 'vite'
import application from './vite.config.ts'

// Build of the page of the overlay above the game (overlay.html), run by `npm run build` after the one of the
// application, into the same dist/. It is a build of its own: in a single one, both pages would load one sheet with the
// styles of the components of both, and the code they share would be cut into more files, one of which the application
// would load at its start. The groups of style sheets of vite.config.ts apply here too.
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
