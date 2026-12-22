import type { BackupOverview, BackupRun, RunPage } from './api'

// Test data of the backups, shared by the tests of the views of the Backups tab.

/** default commit message served by the backend, in the language of the interface (English in these tests) */
export const DEFAULT_MESSAGE = 'D2R backup of {date} at {time} ({trigger})'

/** state of the backups: automatic, a folder set and present on the disk, no run yet, no git repository */
export function backupOverview(over: Partial<BackupOverview> = {}): BackupOverview {
  return {
    enabled: true,
    dir: '/backups',
    onStartup: true,
    gameIntervalMinutes: 30,
    dailyTime: '22:00',
    git: false,
    gitMessage: DEFAULT_MESSAGE,
    defaultGitMessage: DEFAULT_MESSAGE,
    gitSshKey: '',
    keptCopies: 10,
    running: false,
    gameRunning: false,
    nextDailyAt: 0,
    nextGameAt: 0,
    lastRun: null,
    gitRepo: { gitFound: true, repo: null, branch: null, upstream: null, error: null },
    settingsVersion: 1,
    dirExists: true,
    ...over,
  }
}

/** a manual run without change; its causes of failure are `error` alone, unless `failures` gives them all */
export function backupRun(id: number, over: Partial<BackupRun> = {}): BackupRun {
  return {
    id,
    startedAt: new Date(2026, 11, 8, 9, 5).toISOString(),
    durationMs: 250,
    triggerType: 'MANUAL',
    sourceDir: '/saves',
    targetDirs: ['/backups/20261208-ROTW'],
    createdFolder: false,
    copiedFiles: 0,
    unchangedFiles: 5,
    copiedBytes: 0,
    failedFiles: 0,
    failures: over.error ? [over.error] : [],
    copiedNames: null,
    error: null,
    gitStatus: null,
    gitCommit: null,
    gitMessage: null,
    ...over,
  }
}

/** a page of the history */
export const runPage = (items: BackupRun[], total = items.length, page = 0, size = 20): RunPage<BackupRun> => ({
  items,
  total,
  page,
  size,
})
