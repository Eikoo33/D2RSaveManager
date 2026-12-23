import { reactive } from 'vue'
import { api, ApiError, type ItemPage } from './api'
import { store } from './store'

/** rows asked: the list is for a quick look above the game, a more precise text gives the others */
const PAGE_SIZE = 50

/**
 * Quick filters, in the order of the panel, with the qualities that each one asks. The API takes one quality at a time:
 * a filter on two qualities makes two searches, whose rows follow each other. No filter "Bases": the quality `normal`
 * holds the runes and the gems too.
 */
export const QUICK_FILTERS = {
  all: [''],
  unique: ['unique'],
  set: ['set'],
  runeword: ['runeword'],
  magicRare: ['rare', 'magic'],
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

async function find(q: string) {
  const pages = await Promise.all(
    QUICK_FILTERS[overlaySearch.filter].map((quality) => api.items({ q, quality, page: 0, size: PAGE_SIZE })),
  )
  return {
    entries: pages.flatMap((p) => p.entries),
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
