import type { RunPage, ScanRun, Settings, Status } from './api'

// Test data of the scans, shared by the tests of the views of the Scans tab.

const SCANNED = new Date(2026, 11, 7, 15, 4).getTime()
const NEXT = new Date(2026, 11, 7, 15, 14).getTime()

/** status of the backend: last scan at 15:04, next one at 15:14, the game stopped */
export const scanStatus = (over: Partial<Status> = {}) =>
  ({ language: 'en', scannedAt: SCANNED, nextScanAt: NEXT, liveScan: false, ...over }) as Status

/** kept configuration: only the settings of the scan matter here */
export const SCAN_SETTINGS = {
  language: 'en',
  scanIntervalMinutes: 15,
  liveScanSeconds: 3,
  settingsVersion: 4,
} as Settings

/** a manual scan that found nothing changed */
export function scanRun(id: number, over: Partial<ScanRun> = {}): ScanRun {
  return {
    id,
    startedAt: new Date(SCANNED).toISOString(),
    durationMs: 250,
    triggerType: 'MANUAL',
    savesDir: '/saves',
    changed: false,
    writtenFiles: 0,
    removedFiles: 0,
    characterCount: 3,
    stashCount: 1,
    itemCount: 1234,
    errorCount: 0,
    reparsedFiles: 0,
    cachedFiles: 4,
    fullRewrite: false,
    details: null,
    ...over,
  }
}

/** a page of the history */
export const scanPage = (items: ScanRun[], total = items.length, page = 0, size = 20): RunPage<ScanRun> => ({
  items,
  total,
  page,
  size,
})
