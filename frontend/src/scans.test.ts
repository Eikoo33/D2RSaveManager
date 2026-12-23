import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type StashInfo, type Status } from './api'
import { newScans, readOwners, readScans, refreshScans, scanNow, scans } from './scans'
import { scanPage, scanRun } from './scans.fixture'
import { store } from './store'

beforeEach(() => {
  localStorage.clear()
  Object.assign(scans, newScans())
  store.revision = 0
  store.toasts.splice(0)
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

const toasts = () => store.toasts.map((t) => [t.kind, t.text])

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
    expect(read).toHaveBeenCalledWith(0, 50)
    reload('abc')
    await refreshScans()
    expect(read).toHaveBeenCalledWith(0, 20)
  })

  it('reads its current page again', async () => {
    const page = scanPage([scanRun(1)], 45, 2)
    const read = vi.spyOn(api, 'scans').mockResolvedValue(page)
    scans.runs.page = 2
    await refreshScans()
    expect(read).toHaveBeenCalledWith(2, 20)
    expect(scans.runs.history).toEqual(page)
  })

  it('keeps the last page read, without an error, when the server is stopped', async () => {
    const read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(1)]))
    await refreshScans()
    read.mockRejectedValue(new Error('offline'))
    await refreshScans()
    expect(scans.runs.history).toEqual(scanPage([scanRun(1)]))
    expect(scans.last).toEqual(scanRun(1))
  })
})

describe('last scan', () => {
  it('is unknown before the first read', () => {
    expect(scans.last).toBeNull()
  })

  it('is read with the history, whatever the page shown', async () => {
    vi.spyOn(api, 'scans').mockImplementation(async (page, size) =>
      size === 1 ? scanPage([scanRun(45)], 45, 0, 1) : scanPage([scanRun(5)], 45, page, size),
    )
    scans.runs.page = 2
    await readScans()
    expect(scans.last).toEqual(scanRun(45))
    expect(scans.runs.history?.items).toEqual([scanRun(5)])
  })

  it('stays unknown while no scan is recorded', async () => {
    vi.spyOn(api, 'scans').mockResolvedValue(scanPage([]))
    await readScans()
    expect(scans.last).toBeNull()
  })

  it('has its error thrown to the tab that opens', async () => {
    vi.spyOn(api, 'scans').mockRejectedValue(new Error('History unreadable'))
    await expect(readScans()).rejects.toThrow('History unreadable')
  })
})

describe('owners that the Characters tab can open', () => {
  const characters = [{ id: '/Azula' }, { id: 'Mules/Toto' }] as CharacterInfo[]
  const stashes = [{ id: '/ModernSharedStashSoftCoreV2.d2i' }] as StashInfo[]

  it('are the characters and the shared stashes listed there, each with its type', async () => {
    vi.spyOn(api, 'characters').mockResolvedValue(characters)
    vi.spyOn(api, 'stashes').mockResolvedValue(stashes)
    expect(scans.owners).toEqual({})
    await readOwners()
    expect(scans.owners).toEqual({
      '/Azula': 'character',
      'Mules/Toto': 'character',
      '/ModernSharedStashSoftCoreV2.d2i': 'stash',
    })
  })

  it('stay the ones known, without an error, when a list cannot be read', async () => {
    vi.spyOn(api, 'characters').mockResolvedValue(characters)
    const read = vi.spyOn(api, 'stashes').mockResolvedValue([])
    await readOwners()
    read.mockRejectedValue(new Error('offline'))
    await readOwners()
    expect(Object.keys(scans.owners)).toEqual(['/Azula', 'Mules/Toto'])
  })
})

describe('immediate scan', () => {
  it('has the views reload, then reads the first page of the history', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue({} as Status)
    const read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(1)]))
    await readScans()
    read.mockClear()
    scans.runs.page = 2
    await scanNow()
    expect(store.revision).toBe(1)
    expect(read.mock.calls).toEqual([
      [0, 20],
      [0, 1],
    ])
  })

  it('does not read the history while the Scans tab was never opened', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue({} as Status)
    const read = vi.spyOn(api, 'scans')
    await scanNow()
    expect(read).not.toHaveBeenCalled()
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([['info', 'Scan done']])
  })

  it('says it is done even if the history cannot be read afterwards', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue({} as Status)
    const read = vi.spyOn(api, 'scans').mockRejectedValue(new Error('offline'))
    await refreshScans()
    await scanNow()
    expect(read).toHaveBeenCalledTimes(4)
    expect(toasts()).toEqual([['info', 'Scan done']])
  })

  it('is known as running until its answer', async () => {
    let resolve!: () => void
    vi.spyOn(api, 'rescan').mockReturnValue(new Promise((r) => (resolve = () => r({} as Status))))
    vi.spyOn(api, 'scans').mockResolvedValue(scanPage([]))
    expect(scans.scanning).toBe(false)
    const scan = scanNow()
    expect(scans.scanning).toBe(true)
    expect(toasts()).toEqual([])
    resolve()
    await scan
    expect(scans.scanning).toBe(false)
  })

  it('shows its error, and leaves the views and the history as they are', async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new Error('Game locked'))
    const read = vi.spyOn(api, 'scans')
    scans.runs.page = 2
    await scanNow()
    expect(toasts()).toEqual([['error', 'Game locked']])
    expect(scans.scanning).toBe(false)
    expect(store.revision).toBe(0)
    expect(scans.runs.page).toBe(2)
    expect(read).not.toHaveBeenCalled()
  })
})
