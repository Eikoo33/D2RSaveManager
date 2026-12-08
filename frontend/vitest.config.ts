import { defineConfig, mergeConfig } from 'vitest/config'
import viteConfig from './vite.config.ts'

// Tests du front (doc/developpement/testing.md) : npm test pour itérer, npm run test:coverage pour la barrière de couverture.
export default mergeConfig(
  viteConfig,
  defineConfig({
    test: {
      environment: 'happy-dom',
      include: ['src/**/*.test.ts'],
      restoreMocks: true,
      coverage: {
        provider: 'v8',
        // tous les fichiers source, même ceux qu'aucun test n'importe (ils comptent à 0 %)
        include: ['src/**/*.{ts,vue}'],
        exclude: ['src/**/*.test.ts', 'src/**/*.d.ts'],
        reporter: ['text-summary', 'json-summary', 'html'],
        reportsDirectory: 'coverage',
      },
    },
  }),
)
