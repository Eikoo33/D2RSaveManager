import { reactive } from 'vue'
import { api, type BackupCopy, type BackupOverview, type BackupRun } from './api'
import { formatNumber, locale, t, tCount, type Key } from './i18n'
import { usePagedHistory } from './pagedHistory'

// State of the backups shared by the views of the Backups tab: each view reads it here, none keeps its own copy.

/** state before the first read; the size of a page of the history is the one remembered by the browser */
export function newBackups() {
  return {
    /** last state read, null before the first read */
    overview: null as BackupOverview | null,
    /** history of the runs, 20 lines a page by default */
    runs: usePagedHistory<BackupRun>('d2r.backupPageSize', (page, size) => api.backupRuns(page, size)),
    /**
     * raised each time a new last run is seen, manual or automatic: a view that lists the dated backups watches it to
     * read them again
     */
    finishedRuns: 0,
  }
}

export const backups = reactive(newBackups())

/** number of the last event that outdates the reads already started: another read started, or a state kept */
let lastEvent = 0

/**
 * keeps a state served by the API: a read, or the answer of a save or of a run. The reads still awaited started before
 * it: they are outdated
 */
export function keepOverview(o: BackupOverview) {
  lastEvent++
  // the first state known tells nothing new: its last run is an old one
  const finished = backups.overview && o.lastRun?.id !== backups.overview.lastRun?.id
  backups.overview = o
  if (finished) backups.finishedRuns++
}

/**
 * reads the state and the current page of the history; rejects if one of them fails, the last known state is kept. The
 * state of an outdated read is dropped, and its failure is not passed on. The page of the history follows its own rule:
 * only its last request started counts (`usePagedHistory`)
 */
export async function readBackups() {
  const read = ++lastEvent
  try {
    const [o] = await Promise.all([api.backup(), backups.runs.load()])
    if (read === lastEvent) keepOverview(o)
  } catch (e) {
    if (read === lastEvent) throw e
  }
}

/** why files, or the whole run, could not be copied: every cause as the API serves it, empty without a failure */
export function causes(run: BackupRun): string[] {
  return run.failures
}

/** result of a run that copied no file: the number of files already up to date */
export function nothingCopied(run: BackupRun): string {
  return tCount('backup.nothing', run.unchangedFiles, { n: formatNumber(run.unchangedFiles) })
}

/** day of a dated backup (`2026-12-16`) in full, in the language of the interface */
export function copyDay(copy: BackupCopy): string {
  return new Date(`${copy.date}T00:00:00`).toLocaleDateString(locale.value, { dateStyle: 'full' })
}

/** what started a run, as its badge says it */
export function triggerLabel(run: BackupRun): string {
  return t(`backup.trigger.${run.triggerType}` as Key)
}

/** backs up now with the saved settings, then shows the first page of the history */
export async function runBackup() {
  keepOverview(await api.runBackup())
  backups.runs.page = 0
  await backups.runs.load()
}
