import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type BackupOverview, type BackupRun, type Status } from './api'
import {
  backups,
  causes,
  copyDay,
  keepOverview,
  newBackups,
  nothingCopied,
  readBackups,
  readOverview,
  runBackup,
} from './backups'
import { store } from './store'

/** state of the backups whose last run is `lastRun` (its number), or none yet */
const overview = (lastRun: number | null, dir = 'D:\\Backups') =>
  ({ dir, lastRun: lastRun === null ? null : ({ id: lastRun } as BackupRun) }) as BackupOverview
const pageOf = (id: number, page = 0) => ({ items: [{ id } as BackupRun], total: 45, page, size: 20 })

beforeEach(() => {
  localStorage.clear()
  Object.assign(backups, newBackups())
})

describe('reading of the state', () => {
  it('nothing is known before the first read', () => {
    expect(backups.overview).toBeNull()
    expect(backups.runs.history).toBeNull()
    expect(backups.finishedRuns).toBe(0)
  })

  it('reads the state alone, without the history', async () => {
    const read = vi.spyOn(api, 'backup').mockResolvedValue(overview(1))
    const runs = vi.spyOn(api, 'backupRuns')
    await readOverview()
    expect(read).toHaveBeenCalledOnce()
    expect(backups.overview).toEqual(overview(1))
    expect(runs).not.toHaveBeenCalled()
  })

  it('a refused read is passed on and keeps the last known state', async () => {
    keepOverview(overview(1))
    vi.spyOn(api, 'backup').mockRejectedValue(new Error('Server unreachable'))
    await expect(readOverview()).rejects.toThrow('Server unreachable')
    expect(backups.overview).toEqual(overview(1))
  })

  it('reads the state with the current page of the history', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue(overview(1))
    const runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(pageOf(1, 2))
    backups.runs.page = 2
    await readBackups()
    expect(backups.overview).toEqual(overview(1))
    expect(runs).toHaveBeenCalledExactlyOnceWith(2, 20)
    expect(backups.runs.history).toEqual(pageOf(1, 2))
  })

  it('keeps the last known state when the history cannot be read', async () => {
    vi.spyOn(api, 'backup').mockResolvedValue(overview(1))
    vi.spyOn(api, 'backupRuns').mockRejectedValue(new Error('History unreadable'))
    await expect(readBackups()).rejects.toThrow('History unreadable')
    expect(backups.overview).toBeNull()
  })

  it('takes the page size remembered by the browser', () => {
    localStorage.setItem('d2r.backupPageSize', '50')
    expect(newBackups().runs.size.value).toBe(50)
  })
})

describe('signal of a finished run', () => {
  it('stays silent on the first state known, whose last run is an old one', () => {
    keepOverview(overview(4))
    expect(backups.finishedRuns).toBe(0)
  })

  it('stays silent while the last run is the same, whatever else changed', () => {
    keepOverview(overview(4))
    keepOverview(overview(4, 'E:\\Copies'))
    expect(backups.overview?.dir).toBe('E:\\Copies')
    expect(backups.finishedRuns).toBe(0)
  })

  it('stays silent while there is no run yet', () => {
    keepOverview(overview(null))
    keepOverview(overview(null))
    expect(backups.finishedRuns).toBe(0)
  })

  it('counts each new last run, the first one included', () => {
    keepOverview(overview(null))
    keepOverview(overview(1))
    expect(backups.finishedRuns).toBe(1)
    keepOverview(overview(2))
    expect(backups.finishedRuns).toBe(2)
  })
})

describe('causes of the failures of a run', () => {
  it('gives every one the API serves, the mark of a cut list included', () => {
    const failures = ['C.d2s: locked', 'D.d2s: access denied', '…']
    expect(causes({ error: 'C.d2s: locked', failures } as BackupRun)).toEqual(failures)
  })

  it('gives none for a run without failure', () => {
    expect(causes({ error: null, failures: [] as string[] } as BackupRun)).toEqual([])
  })
})

describe('Back up now', () => {
  it('keeps the state answered, reads the first page of the history and returns the run', async () => {
    keepOverview(overview(1))
    backups.runs.page = 2
    const run = vi.spyOn(api, 'runBackup').mockResolvedValue(overview(2))
    const runs = vi.spyOn(api, 'backupRuns').mockResolvedValue(pageOf(2))
    expect(await runBackup()).toEqual({ id: 2 })
    expect(run).toHaveBeenCalledOnce()
    expect(backups.overview).toEqual(overview(2))
    expect(backups.finishedRuns).toBe(1)
    expect(runs).toHaveBeenCalledExactlyOnceWith(0, 20)
    expect(backups.runs.history).toEqual(pageOf(2))
  })

  it('a refused run is passed on and changes nothing', async () => {
    keepOverview(overview(1))
    vi.spyOn(api, 'runBackup').mockRejectedValue(new Error('No backup folder configured'))
    const runs = vi.spyOn(api, 'backupRuns')
    await expect(runBackup()).rejects.toThrow('No backup folder configured')
    expect(backups.overview).toEqual(overview(1))
    expect(backups.finishedRuns).toBe(0)
    expect(runs).not.toHaveBeenCalled()
  })
})

describe('result of a run that copied no file', () => {
  it.each([
    ['en', 1, 'No change (1 file up to date)'],
    ['en', 1234, 'No change (1,234 files up to date)'],
    ['fr', 1, 'Aucun changement (1 fichier à jour)'],
    ['fr', 19, 'Aucun changement (19 fichiers à jour)'],
  ])('in %s, gives the number of files up to date (%d)', (language, unchangedFiles, sentence) => {
    store.status = { language } as Status
    expect(nothingCopied({ unchangedFiles } as BackupRun)).toBe(sentence)
  })
})

describe('day of a dated backup', () => {
  it.each([
    ['en', 'Wednesday, December 16, 2026'],
    ['fr', 'mercredi 16 décembre 2026'],
  ] as const)('is written in full in the language of the interface (%s)', (language, written) => {
    store.status = { language } as Status
    expect(copyDay({ day: '20261216-ROTW', date: '2026-12-16', characterCount: 1 })).toBe(written)
  })
})
