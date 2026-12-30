/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const KEY = 'd2r.overlay.recentSearches'
const kept = () => JSON.parse(localStorage.getItem(KEY)!)

/** loads the module again, like a page that starts */
async function start() {
  vi.resetModules()
  return import('./overlayRecent')
}

beforeEach(() => localStorage.clear())
afterEach(() => vi.unstubAllGlobals())

describe('recent searches of the overlay', () => {
  it('are none at first, then the last ones, the newest first, still there when the page starts again', async () => {
    const { recentSearches, rememberSearch } = await start()
    expect(recentSearches.value).toEqual([])
    rememberSearch('shako')
    rememberSearch('  faster cast ')
    expect(recentSearches.value).toEqual(['faster cast', 'shako'])
    expect(kept()).toEqual(['faster cast', 'shako'])
    expect((await start()).recentSearches.value).toEqual(['faster cast', 'shako'])
  })

  it('hold a text once, written as the last time, whatever its case', async () => {
    const { recentSearches, rememberSearch } = await start()
    for (const text of ['shako', 'tyrael', 'Shako']) rememberSearch(text)
    expect(recentSearches.value).toEqual(['Shako', 'tyrael'])
  })

  it('are 8 at most: the oldest one leaves', async () => {
    const { recentSearches, rememberSearch } = await start()
    for (let n = 1; n <= 9; n++) rememberSearch(`search ${n}`)
    expect(recentSearches.value).toEqual([9, 8, 7, 6, 5, 4, 3, 2].map((n) => `search ${n}`))
    expect(kept()).toHaveLength(8)
  })

  it.each([
    ['is not JSON', '{shako'],
    ['is not a list', '{"q":"shako"}'],
    ['holds something else than texts', '["shako",3]'],
  ])('are none when what the browser kept %s', async (_, value) => {
    localStorage.setItem(KEY, value)
    expect((await start()).recentSearches.value).toEqual([])
  })

  it('last as long as the page when the browser refuses to keep them', async () => {
    const refuse = () => {
      throw new DOMException('denied', 'SecurityError')
    }
    vi.stubGlobal('localStorage', { getItem: refuse, setItem: refuse })
    const { recentSearches, rememberSearch } = await start()
    expect(recentSearches.value).toEqual([])
    rememberSearch('shako')
    expect(recentSearches.value).toEqual(['shako'])
  })
})
