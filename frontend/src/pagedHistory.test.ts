/** @module-tag unit */
import { flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { RunPage } from './api'
import { PAGE_SIZES, usePagedHistory } from './pagedHistory'
import { store } from './store'

const KEY = 'd2r.testPageSize'

/** history of `total` numbered rows, served page by page */
function server(total: number) {
  return vi.fn((page: number, size: number): Promise<RunPage<number>> => {
    const items = Array.from({ length: total }, (_, i) => i).slice(page * size, (page + 1) * size)
    return Promise.resolve({ items, total, page, size })
  })
}
/** history whose answers arrive when the test decides: one entry of `requests` per page asked, in the order asked */
function slowServer() {
  const requests: { answer: (page: RunPage<string>) => void; fail: (error: Error) => void }[] = []
  const fetchPage = vi.fn(() => new Promise<RunPage<string>>((answer, fail) => requests.push({ answer, fail })))
  return { requests, fetchPage }
}
const pageOf = (...items: string[]): RunPage<string> => ({ items, total: 45, page: 0, size: 20 })
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('usePagedHistory', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    localStorage.clear()
    store.toasts.splice(0)
  })
  afterEach(() => vi.useRealTimers())

  it('reads the first page of 20 rows by default', async () => {
    const fetchPage = server(45)
    const h = usePagedHistory(KEY, fetchPage)
    expect(h.history.value).toBeNull()
    expect(h.size.value).toBe(20)
    await h.load()
    expect(fetchPage).toHaveBeenCalledWith(0, 20)
    expect(h.history.value).toEqual({ items: Array.from({ length: 20 }, (_, i) => i), total: 45, page: 0, size: 20 })
  })

  it('takes the page size remembered, or 20 when it cannot be read', async () => {
    localStorage.setItem(KEY, '50')
    expect(usePagedHistory(KEY, server(0)).size.value).toBe(50)
    localStorage.setItem(KEY, 'abc')
    expect(usePagedHistory(KEY, server(0)).size.value).toBe(20)
  })

  it('takes only the sizes offered by the pager, or 20', () => {
    for (const s of PAGE_SIZES) {
      localStorage.setItem(KEY, String(s))
      expect(usePagedHistory(KEY, server(0)).size.value).toBe(s)
    }
    for (const s of ['500', '0', '-3', '2.5', 'abc', '30']) {
      localStorage.setItem(KEY, s)
      expect(usePagedHistory(KEY, server(0)).size.value).toBe(20)
    }
    localStorage.removeItem(KEY)
    expect(usePagedHistory(KEY, server(0)).size.value).toBe(20)
  })

  it('offers 20, 50 and 100 rows a page', () => {
    expect(PAGE_SIZES).toEqual([20, 50, 100])
  })

  it('changes the page', async () => {
    const fetchPage = server(45)
    const h = usePagedHistory(KEY, fetchPage)
    h.setPage(2)
    await flushPromises()
    expect(fetchPage).toHaveBeenLastCalledWith(2, 20)
    expect(h.page.value).toBe(2)
    expect(h.history.value!.items).toEqual([40, 41, 42, 43, 44])
  })

  it('changes the size with the first row shown still visible, and remembers the size', async () => {
    const fetchPage = server(200)
    const h = usePagedHistory(KEY, fetchPage)
    h.setPage(3)
    await flushPromises()
    h.setSize(50)
    await flushPromises()
    expect(fetchPage).toHaveBeenLastCalledWith(1, 50)
    expect(h.size.value).toBe(50)
    expect(h.history.value!.items).toContain(60)
    expect(localStorage.getItem(KEY)).toBe('50')
  })

  it('goes back to the last page when the current one became empty', async () => {
    const fetchPage = server(45)
    const h = usePagedHistory(KEY, fetchPage)
    h.page.value = 7
    await h.load()
    expect(fetchPage.mock.calls).toEqual([
      [7, 20],
      [2, 20],
    ])
    expect(h.page.value).toBe(2)
    expect(h.history.value!.items).toEqual([40, 41, 42, 43, 44])
  })

  it('keeps an empty first page, and an empty page of an empty history', async () => {
    const fetchPage = server(0)
    const h = usePagedHistory(KEY, fetchPage)
    await h.load()
    expect(h.history.value).toEqual({ items: [], total: 0, page: 0, size: 20 })
    h.page.value = 3
    await h.load()
    expect(fetchPage).toHaveBeenCalledTimes(2)
    expect(h.history.value).toEqual({ items: [], total: 0, page: 3, size: 20 })
  })

  it('has load() reject, and shows the errors of the changes of page and of size', async () => {
    const h = usePagedHistory<number>(KEY, () => Promise.reject(new Error('backend stopped')))
    await expect(h.load()).rejects.toThrow('backend stopped')
    expect(toasts()).toEqual([])
    h.setPage(1)
    await flushPromises()
    h.setSize(50)
    await flushPromises()
    expect(toasts()).toEqual([
      ['error', 'backend stopped'],
      ['error', 'backend stopped'],
    ])
  })

  it('keeps the answer of the last request when an older one arrives after it', async () => {
    const { requests, fetchPage } = slowServer()
    const h = usePagedHistory(KEY, fetchPage)
    const older = h.load()
    const newer = h.load()
    requests[1]!.answer(pageOf('newer'))
    await newer
    requests[0]!.answer(pageOf('older'))
    await older
    expect(h.history.value!.items).toEqual(['newer'])
  })

  it('stays on the page asked last when an older request finds its page empty', async () => {
    const { requests, fetchPage } = slowServer()
    const h = usePagedHistory(KEY, fetchPage)
    h.setPage(7)
    h.setPage(1)
    requests[0]!.answer(pageOf())
    await flushPromises()
    expect(h.page.value).toBe(1)
    expect(fetchPage).toHaveBeenCalledTimes(2)
  })

  it('ignores the failure of an older request that arrives after the last answer', async () => {
    const { requests, fetchPage } = slowServer()
    const h = usePagedHistory(KEY, fetchPage)
    const older = h.load()
    const newer = h.load()
    requests[1]!.answer(pageOf('newer'))
    await newer
    requests[0]!.fail(new Error('too late'))
    await expect(older).resolves.toBeUndefined()
    expect(h.history.value!.items).toEqual(['newer'])
  })
})
