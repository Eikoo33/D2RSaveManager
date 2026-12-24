import { reactive } from 'vue'
import { api, ApiError, type ItemPage } from './api'
import { itemLang } from './i18n'
import { store } from './store'

/** rows asked: the list is for a quick look above the game, a more precise text gives the others */
const PAGE_SIZE = 50

/** a search of the API: it takes one quality and one type of items at a time, empty for all of them */
const of = (quality: string, category = '') => ({ quality, category })

/** a base is a weapon or a piece of armour: the runes and the gems have the quality `normal` too */
const BASE_CATEGORIES = ['weap', 'tors', 'helm', 'shld', 'glov', 'boot', 'belt']

/** Quick filters, in the order of the panel, with the searches that each one makes. */
export const QUICK_FILTERS = {
  all: [of('')],
  unique: [of('unique')],
  set: [of('set')],
  runeword: [of('runeword')],
  magicRare: [of('rare'), of('magic')],
  bases: ['superior', 'normal', 'inferior'].flatMap((quality) => BASE_CATEGORIES.map((type) => of(quality, type))),
}
export type QuickFilter = keyof typeof QUICK_FILTERS

/**
 * Search of the panel of the overlay. It lives as long as the page, not as the panel: the text, the
 * filter and the results are still there when the panel shows again.
 */
export const overlaySearch = reactive({
  q: '',
  filter: 'all' as QuickFilter,
  /** key of the chosen row (`ItemGroup.key`): it stays chosen as long as the results hold it */
  selected: null as string | null,
  /** answer to the last search: null while the text is blank, before the first answer and after a failure */
  results: null as Pick<ItemPage, 'entries' | 'entryTotal'> | null,
  /** refusal of the backend; its silence is `store.offline` */
  error: '',
})

let requestId = 0

/** The first rows by name. The rows of several searches are mixed. */
async function find(q: string) {
  const pages = await Promise.all(
    QUICK_FILTERS[overlaySearch.filter].map((filter) => api.items({ q, ...filter, page: 0, size: PAGE_SIZE })),
  )
  const entries = pages.flatMap((p) => p.entries)
  if (pages.length > 1) entries.sort((a, b) => a.items[0].item.name.localeCompare(b.items[0].item.name, itemLang.value))
  return {
    entries: entries.slice(0, PAGE_SIZE),
    entryTotal: pages.reduce((sum, p) => sum + p.entryTotal, 0),
  }
}

/** Searches the text, under the filter, with the engine of the Items tab. A blank text searches nothing. */
export async function searchOverlay() {
  const id = ++requestId
  const q = overlaySearch.q.trim()
  let results: typeof overlaySearch.results = null
  let error = ''
  try {
    if (q) results = await find(q)
  } catch (e) {
    if (id !== requestId) return
    if (e instanceof ApiError && e.code === 'OFFLINE') store.offline = true
    else error = (e as Error).message
  }
  if (id === requestId) Object.assign(overlaySearch, { results, error })
}
