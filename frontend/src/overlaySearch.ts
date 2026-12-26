import { reactive } from 'vue'
import { api, type ItemPage } from './api'

/** rows asked: the list is for a quick look above the game, a more precise text gives the others */
const PAGE_SIZE = 100

/**
 * Quick filters, in the order of the panel, with what each one asks the search. A base is a weapon or a piece of
 * armour: the runes and the gems have the quality `normal` too.
 */
export const QUICK_FILTERS = {
  all: {},
  unique: { quality: 'unique' },
  set: { quality: 'set' },
  runeword: { quality: 'runeword' },
  magicRare: { quality: 'rare,magic', sort: 'quality' },
  bases: { quality: 'superior,normal,inferior', category: 'weap,tors,helm,shld,glov,boot,belt', sort: 'quality' },
}
export type QuickFilter = keyof typeof QUICK_FILTERS

/**
 * Search of the panel of the overlay. It lives as long as the page, not as the panel: the text, the
 * filter and the results are still there when the panel shows again.
 */
export const overlaySearch = reactive({
  q: '',
  filter: 'all' as QuickFilter,
  /**
   * key of the chosen row (`ItemGroup.key`): it stays chosen as long as the results hold it, and through a failed
   * search
   */
  selected: null as string | null,
  /**
   * answer to the last search: null while the text is blank or a command, before the first answer and after a failure
   */
  results: null as ItemPage | null,
  /** why the last search failed, empty when it did not */
  error: '',
})

let requestId = 0

/** true when a text, without its outer spaces, is a command and not a search */
export const isCommand = (text: string) => text.startsWith('/')

/**
 * Searches the text, under the filter, with the engine of the Items tab. A blank text or a command searches nothing.
 */
export async function searchOverlay() {
  const id = ++requestId
  const q = overlaySearch.q.trim()
  let results: typeof overlaySearch.results = null
  let error = ''
  try {
    if (q && !isCommand(q)) {
      results = await api.items({ q, ...QUICK_FILTERS[overlaySearch.filter], page: 0, size: PAGE_SIZE })
    }
  } catch (e) {
    error = (e as Error).message
  }
  if (id !== requestId) return
  Object.assign(overlaySearch, { results, error })
  if (!error && !results?.entries.some((g) => g.key === overlaySearch.selected)) overlaySearch.selected = null
}
