import { defineConfig, mergeConfig } from 'vitest/config'
import viteConfig from './vite.config.ts'

// Front end tests (doc/development/testing.md): npm test to iterate, npm run test:coverage for the coverage gate.
export default mergeConfig(
  viteConfig,
  defineConfig({
    test: {
      environment: 'happy-dom',
      include: ['src/**/*.test.ts'],
      restoreMocks: true,
      // Vitest empties the style sheets by default: the guard tests read the text of style.css and of the ones that
      // components share
      css: { include: [/[\\/]src[\\/](style|components[\\/]\w+)\.css/] },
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
