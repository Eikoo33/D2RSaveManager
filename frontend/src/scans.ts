import { reactive, ref } from 'vue'
import { api, type ScanRun } from './api'
import { formatNumber, t, tCount, type Key } from './i18n'
import { usePagedHistory } from './pagedHistory'
import { changed, toast, toastError } from './store'

// State of the scans shared by the parts of the Scans tab: each part reads it here, none keeps its own copy.

/** key of the browser that remembers the filter of the history */
const HIDE_UNCHANGED_KEY = 'd2r.scanHideUnchanged'

/** state before the first read; the size of a page of the history and its filter are those remembered by the browser */
export function newScans() {
  const hideUnchanged = ref(localStorage.getItem(HIDE_UNCHANGED_KEY) === 'true')
  return {
    /** the history leaves out the unchanged scans; one with unreadable files stays in it */
    hideUnchanged,
    /** history of the scans, 20 lines a page by default */
    runs: usePagedHistory<ScanRun>('d2r.scanPageSize', (page, size) => api.scans(page, size, hideUnchanged.value)),
    /** last scan recorded, whatever the page shown; null before the first read or without a scan */
    last: null as ScanRun | null,
    /** type of each owner that the Characters tab can open, by its identifier: those of the game mode shown */
    owners: {} as Record<string, 'character' | 'stash'>,
    /** the Scans tab was opened: it asked for the history at least once, even in vain */
    opened: false,
    /** an immediate scan was asked, and its answer is awaited */
    scanning: false,
  }
}

export const scans = reactive(newScans())

/** number of the last read of the last scan started */
let lastRead = 0

/**
 * the first line of the whole history alone: the page shown may be another one, or may hide the unchanged scans. Only
 * the last read started counts: the answer or the failure of an older one is dropped
 */
async function readLast() {
  const read = ++lastRead
  try {
    const { items } = await api.scans(0, 1)
    if (read === lastRead) scans.last = items[0] ?? null
  } catch (e) {
    if (read === lastRead) throw e
  }
}

/** reads the current page of the history and the last scan; rejects if one of them fails, what was known is kept */
export async function readScans() {
  scans.opened = true
  await Promise.all([scans.runs.load(), readLast()])
}

/** reads the history and the last scan again; what was known is kept if it fails */
export async function refreshScans() {
  try {
    await readScans()
  } catch {
    // backend stopped: the banner of the header already says so
  }
}

/** turns the filter of the history on or off, remembers it, then shows the first page, or the error of its reading */
export function setHideUnchanged(hide: boolean) {
  scans.hideUnchanged = hide
  localStorage.setItem(HIDE_UNCHANGED_KEY, String(hide))
  scans.runs.setPage(0)
}

/** number of the last read of the owners started */
let lastOwnersRead = 0

/**
 * reads the owners that the Characters tab can open; those known are kept, without a message, if it fails. Only the
 * last read started counts: the answer of an older one is dropped
 */
export async function readOwners() {
  const read = ++lastOwnersRead
  try {
    const [characters, stashes] = await Promise.all([api.characters(), api.stashes()])
    if (read !== lastOwnersRead) return
    scans.owners = Object.fromEntries([
      ...characters.map((c) => [c.id, 'character']),
      ...stashes.map((s) => [s.id, 'stash']),
    ])
  } catch {
    // the names of the history stay plain text, or keep the links already known
  }
}

/** what started a scan, as its badge says it; a trigger without a text is written as it is */
export function triggerLabel(trigger: string): string {
  const key = `scans.trigger.${trigger}` as Key
  const label = t(key)
  return label === key ? trigger : label
}

/** what a scan read: its characters, its stashes and its items */
export function contentRead(run: ScanRun): string {
  return [
    tCount('count.characters', run.characterCount, { n: run.characterCount }),
    tCount('count.stashes', run.stashCount, { n: run.stashCount }),
    tCount('count.items', run.itemCount, { n: formatNumber(run.itemCount) }),
  ].join(' · ')
}

/**
 * scans the saves now, for the header and for the Scans tab: has the views reload, shows the first page of the history if
 * the tab was opened, then says it is done, or its error
 */
export async function scanNow() {
  scans.scanning = true
  try {
    await api.rescan()
    changed()
    scans.runs.page = 0
    if (scans.opened) await refreshScans()
    toast(t('rescan.done'), 'info', 2000)
  } catch (e) {
    toastError(e)
  } finally {
    scans.scanning = false
  }
}
