import { beforeEach } from 'vitest'
import { monotonic } from './monotonicClock.fixture'
import { checkTypeTag } from './typeTag.fixture'

// Run before each test file (setupFiles of vitest.config.ts). On WSL, the clock of the machine sometimes goes back, and
// Vue ignores an event dated before its listener: the click of a test was lost. A plain assignment, because
// restoreMocks would remove a spy after the first test
Date.now = monotonic(Date.now)

// each test says its type with one tag (tags of vitest.config.ts)
beforeEach(({ task }) => checkTypeTag(task.tags))
