import { reactive } from 'vue'
import { api, type ScanRun } from './api'
import { usePagedHistory } from './pagedHistory'
import { changed } from './store'

// State of the scans shared by the parts of the Scans tab: each part reads it here, none keeps its own copy.

/** state before the first read; the size of a page of the history is the one remembered by the browser */
export function newScans() {
  return {
    /** history of the scans, 20 lines a page by default */
    runs: usePagedHistory<ScanRun>('d2r.scanPageSize', (page, size) => api.scans(page, size)),
  }
}

export const scans = reactive(newScans())

/** reads the current page of the history again; the last page read is kept if it fails */
export async function refreshScans() {
  try {
    await scans.runs.load()
  } catch {
    // backend stopped: the banner of the header already says so
  }
}

/** scans the saves now, has the views reload, then shows the first page of the history; rejects if the scan fails */
export async function scanNow() {
  await api.rescan()
  changed()
  scans.runs.page = 0
  await refreshScans()
}
