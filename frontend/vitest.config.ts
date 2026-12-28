import { defineConfig, mergeConfig } from 'vitest/config'
import viteConfig from './vite.config.ts'

// Front end tests (doc/development/testing.md): npm test to iterate, npm run test:coverage for the coverage gate.
export default mergeConfig(
  viteConfig,
  defineConfig({
    // api.test.ts reads the contract openapi.yaml, outside frontend/. Vite marks such an import as safe when it
    // analyses the test, a step skipped when the test comes from the module cache of Vitest on disk: without this
    // folder, a changed contract is then refused ("Denied ID"). Vitest adds frontend/ and its own folder by itself
    server: { fs: { allow: ['../doc/technical'] } },
    test: {
      environment: 'happy-dom',
      include: ['src/**/*.test.ts'],
      // a clock that never goes back, for the clicks of the tests on WSL
      setupFiles: ['src/vitest.setup.ts'],
      // type of each test, exactly one: `@module-tag` at the top of a file, or `tags` on its describes and tests when
      // the file mixes types. Vitest refuses a tag missing from this list; vitest.setup.ts refuses none or two
      strictTags: true,
      tags: [
        { name: 'component', description: 'mounts a Vue component and checks it' },
        { name: 'integration', description: 'mounts the whole application, or checks real files of the project' },
        { name: 'unit', description: 'mounts nothing: a function, a store, a module' },
      ],
      restoreMocks: true,
      // Vitest empties the style sheets by default: the guard tests read the text of style.css, of textures.css and of
      // the ones that components share, whatever their folder
      css: { include: [/[\\/]src[\\/](style|textures|components[\\/](?:[\w-]+[\\/])*\w+)\.css/] },
      coverage: {
        provider: 'v8',
        // all the source files, even those that no test imports (they count as 0%)
        include: ['src/**/*.{ts,vue}'],
        exclude: ['src/**/*.test.ts', 'src/**/*.d.ts'],
        reporter: ['text-summary', 'json-summary', 'html'],
        reportsDirectory: 'coverage',
      },
    },
  }),
)
