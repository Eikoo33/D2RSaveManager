import { reactive } from 'vue'
import { api, ApiError, type ItemPage } from './api'
import { store } from './store'

/** rows asked: the list is for a quick look above the game, a more precise text gives the others */
const PAGE_SIZE = 50

/**
 * Search of the panel of the overlay. It lives as long as the page, not as the panel: the text and its results are
 * still there when the panel shows again.
 */
export const overlaySearch = reactive({
  q: '',
  /** answer to the last search: null while the text is blank, before the first answer and after a failure */
  results: null as Pick<ItemPage, 'entries' | 'entryTotal'> | null,
  /** refusal of the backend; its silence is `store.offline` */
  error: '',
})

let requestId = 0

/** Searches the text with the engine of the Items tab. A blank text searches nothing. */
export async function searchOverlay() {
  const id = ++requestId
  const q = overlaySearch.q.trim()
  let results: typeof overlaySearch.results = null
  let error = ''
  try {
    if (q) results = await api.items({ q, quality: '', page: 0, size: PAGE_SIZE })
  } catch (e) {
    if (id !== requestId) return
    if (e instanceof ApiError && e.code === 'OFFLINE') store.offline = true
    else error = (e as Error).message
  }
  if (id === requestId) Object.assign(overlaySearch, { results, error })
}
