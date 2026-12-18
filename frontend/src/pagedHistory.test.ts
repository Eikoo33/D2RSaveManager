import { flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { RunPage } from './api'
import { PAGE_SIZES, usePagedHistory } from './pagedHistory'
import { store } from './store'

const KEY = 'd2r.testPageSize'

/** historique de `total` lignes numérotées, servi page par page */
function server(total: number) {
  return vi.fn((page: number, size: number): Promise<RunPage<number>> => {
    const items = Array.from({ length: total }, (_, i) => i).slice(page * size, (page + 1) * size)
    return Promise.resolve({ items, total, page, size })
  })
}
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('usePagedHistory', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    localStorage.clear()
    store.toasts.splice(0)
  })
  afterEach(() => vi.useRealTimers())

  it('lit la première page de 20 lignes par défaut', async () => {
    const fetchPage = server(45)
    const h = usePagedHistory(KEY, fetchPage)
    expect(h.history.value).toBeNull()
    expect(h.size.value).toBe(20)
    await h.load()
    expect(fetchPage).toHaveBeenCalledWith(0, 20)
    expect(h.history.value).toEqual({ items: Array.from({ length: 20 }, (_, i) => i), total: 45, page: 0, size: 20 })
  })

  it('reprend la taille de page mémorisée, 20 si elle est illisible', async () => {
    localStorage.setItem(KEY, '50')
    expect(usePagedHistory(KEY, server(0)).size.value).toBe(50)
    localStorage.setItem(KEY, 'abc')
    expect(usePagedHistory(KEY, server(0)).size.value).toBe(20)
  })

  it('ne reprend que les tailles proposées par la pagination, 20 sinon', () => {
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

  it('propose 20, 50 et 100 lignes par page', () => {
    expect(PAGE_SIZES).toEqual([20, 50, 100])
  })

  it('change de page', async () => {
    const fetchPage = server(45)
    const h = usePagedHistory(KEY, fetchPage)
    h.setPage(2)
    await flushPromises()
    expect(fetchPage).toHaveBeenLastCalledWith(2, 20)
    expect(h.page.value).toBe(2)
    expect(h.history.value!.items).toEqual([40, 41, 42, 43, 44])
  })

  it('change de taille en gardant la première ligne affichée visible, et mémorise la taille', async () => {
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

  it('revient à la dernière page quand la page courante est devenue vide', async () => {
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

  it("garde une première page vide, et une page vide d'un historique vide", async () => {
    const fetchPage = server(0)
    const h = usePagedHistory(KEY, fetchPage)
    await h.load()
    expect(h.history.value).toEqual({ items: [], total: 0, page: 0, size: 20 })
    h.page.value = 3
    await h.load()
    expect(fetchPage).toHaveBeenCalledTimes(2)
    expect(h.history.value).toEqual({ items: [], total: 0, page: 3, size: 20 })
  })

  it('laisse load() rejeter, et affiche les erreurs des changements de page et de taille', async () => {
    const h = usePagedHistory<number>(KEY, () => Promise.reject(new Error('backend arrêté')))
    await expect(h.load()).rejects.toThrow('backend arrêté')
    expect(toasts()).toEqual([])
    h.setPage(1)
    await flushPromises()
    h.setSize(50)
    await flushPromises()
    expect(toasts()).toEqual([
      ['error', 'backend arrêté'],
      ['error', 'backend arrêté'],
    ])
  })
})
