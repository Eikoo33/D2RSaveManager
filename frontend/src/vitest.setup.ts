import { monotonic } from './monotonicClock.fixture'

// Run before each test file (setupFiles of vitest.config.ts). On WSL, the clock of the machine sometimes goes back, and
// Vue ignores an event dated before its listener: the click of a test was lost. A plain assignment, because
// restoreMocks would remove a spy after the first test
Date.now = monotonic(Date.now)
