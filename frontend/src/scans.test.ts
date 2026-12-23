import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type Status } from './api'
import { newScans, refreshScans, scanNow, scans } from './scans'
import { scanPage, scanRun } from './scans.fixture'
import { store } from './store'

beforeEach(() => {
  localStorage.clear()
  Object.assign(scans, newScans())
  store.revision = 0
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

describe('history of the scans', () => {
  it('is unknown before the first read', () => {
    expect(scans.runs.history).toBeNull()
  })

  it('takes the page size remembered by the browser, or 20 when it cannot be read', async () => {
    const read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([]))
    /** the interface loaded again with this size in the browser */
    const reload = (size: string) => {
      localStorage.setItem('d2r.scanPageSize', size)
      Object.assign(scans, newScans())
    }
    reload('50')
    await refreshScans()
    expect(read).toHaveBeenLastCalledWith(0, 50)
    reload('abc')
    await refreshScans()
    expect(read).toHaveBeenLastCalledWith(0, 20)
  })

  it('reads its current page again', async () => {
    const page = scanPage([scanRun(1)], 45, 2)
    const read = vi.spyOn(api, 'scans').mockResolvedValue(page)
    scans.runs.page = 2
    await refreshScans()
    expect(read).toHaveBeenCalledExactlyOnceWith(2, 20)
    expect(scans.runs.history).toEqual(page)
  })

  it('keeps the last page read, without an error, when the server is stopped', async () => {
    vi.spyOn(api, 'scans').mockResolvedValueOnce(scanPage([scanRun(1)])).mockRejectedValue(new Error('offline'))
    await refreshScans()
    await refreshScans()
    expect(scans.runs.history).toEqual(scanPage([scanRun(1)]))
  })
})

describe('immediate scan', () => {
  it('has the views reload, then reads the first page of the history', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue({} as Status)
    const read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(1)]))
    scans.runs.page = 2
    await scanNow()
    expect(store.revision).toBe(1)
    expect(read).toHaveBeenCalledExactlyOnceWith(0, 20)
  })

  it('succeeds even if the history cannot be read afterwards', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue({} as Status)
    vi.spyOn(api, 'scans').mockRejectedValue(new Error('offline'))
    await expect(scanNow()).resolves.toBeUndefined()
  })

  it('fails with the error of the scan, and leaves the views and the history as they are', async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new Error('Game locked'))
    const read = vi.spyOn(api, 'scans')
    scans.runs.page = 2
    await expect(scanNow()).rejects.toThrow('Game locked')
    expect(store.revision).toBe(0)
    expect(scans.runs.page).toBe(2)
    expect(read).not.toHaveBeenCalled()
  })
})
