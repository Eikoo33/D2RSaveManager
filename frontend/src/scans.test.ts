/** @module-tag unit */
import { flushPromises } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type RunPage, type ScanRun, type StashInfo, type Status } from './api'
import { newScans, readOwners, readScans, refreshScans, scanNow, scans, setHideUnchanged } from './scans'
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
    expect(read).toHaveBeenCalledWith(0, 50, false)
    reload('abc')
    await refreshScans()
    expect(read).toHaveBeenCalledWith(0, 20, false)
  })

  it('reads its current page again', async () => {
    const page = scanPage([scanRun(1)], 45, 2)
    const read = vi.spyOn(api, 'scans').mockResolvedValue(page)
    scans.runs.page = 2
    await refreshScans()
    expect(read).toHaveBeenCalledWith(2, 20, false)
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

describe('filter that hides the unchanged scans', () => {
  /** the interface loaded again in the same browser */
  const reload = () => Object.assign(scans, newScans())

  it('is off at the first opening, and on a value it did not write', () => {
    expect(scans.hideUnchanged).toBe(false)
    localStorage.setItem('d2r.scanHideUnchanged', 'abc')
    reload()
    expect(scans.hideUnchanged).toBe(false)
  })

  it('reads the first page again when it is turned on or off, and is remembered by the browser', async () => {
    const read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(1)], 45))
    scans.runs.page = 2
    setHideUnchanged(true)
    await flushPromises()
    expect(read.mock.calls).toEqual([[0, 20, true]])
    reload()
    expect(scans.hideUnchanged).toBe(true)
    scans.runs.page = 2
    setHideUnchanged(false)
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(0, 20, false)
    reload()
    expect(scans.hideUnchanged).toBe(false)
  })

  it('leaves the last scan alone: it is read among all the scans', async () => {
    localStorage.setItem('d2r.scanHideUnchanged', 'true')
    reload()
    const read = vi.spyOn(api, 'scans').mockImplementation(async (_page, _size, hidden) =>
      hidden ? scanPage([scanRun(40, { changed: true })]) : scanPage([scanRun(45)]),
    )
    await readScans()
    expect(scans.runs.history?.items).toEqual([scanRun(40, { changed: true })])
    expect(scans.last).toEqual(scanRun(45))
    expect(read.mock.calls).toEqual([
      [0, 20, true],
      [0, 1],
    ])
  })
})

describe('last scan', () => {
  /** the first line of the whole history arrives when the test decides: one entry per read, in the order asked */
  function slowFirstLines() {
    const answers: { answer: (page: RunPage<ScanRun>) => void; fail: (error: Error) => void }[] = []
    vi.spyOn(api, 'scans').mockImplementation((page, size) =>
      size === 1
        ? new Promise((answer, fail) => answers.push({ answer, fail }))
        : Promise.resolve(scanPage([], 0, page, size)),
    )
    return answers
  }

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

  it('stays the one of the last read when an older answer arrives after it', async () => {
    const answers = slowFirstLines()
    const older = readScans()
    const newer = readScans()
    answers[1]!.answer(scanPage([scanRun(46)]))
    await newer
    answers[0]!.answer(scanPage([scanRun(45)]))
    await older
    expect(scans.last).toEqual(scanRun(46))
  })

  it('ignores the failure of an older read that arrives after the last answer', async () => {
    const answers = slowFirstLines()
    const older = readScans()
    const newer = readScans()
    answers[1]!.answer(scanPage([scanRun(46)]))
    await newer
    answers[0]!.fail(new Error('too late'))
    await expect(older).resolves.toBeUndefined()
    expect(scans.last).toEqual(scanRun(46))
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

  it('stay the ones of the last read when older lists arrive after it', async () => {
    const answers: ((list: CharacterInfo[]) => void)[] = []
    vi.spyOn(api, 'characters').mockImplementation(() => new Promise((answer) => answers.push(answer)))
    vi.spyOn(api, 'stashes').mockResolvedValue([])
    const older = readOwners()
    const newer = readOwners()
    answers[1]!([{ id: '/Azula' }] as CharacterInfo[])
    await newer
    answers[0]!([{ id: '/Gone' }] as CharacterInfo[])
    await older
    expect(scans.owners).toEqual({ '/Azula': 'character' })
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
      [0, 20, false],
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
