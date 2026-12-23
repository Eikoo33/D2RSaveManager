import { ref, type Ref } from 'vue'
import type { RunPage } from './api'
import { toastError } from './store'

/** page sizes offered by `HistoryPager`; a remembered size that is not in this list is ignored */
export const PAGE_SIZES = [20, 50, 100]

/**
 * paged history (Backups and Scans tabs): 20 rows by default. The browser remembers the size under `storageKey`; it is
 * used only if it is one of `PAGE_SIZES` (the API refuses a size outside 1 to 100).
 * `fetchPage` reads a page of the API; `load()` reads the current page again and rejects if the API fails,
 * `setPage()` and `setSize()` (those of `HistoryPager`) show the error.
 * Only the last request started counts: the answer or the failure of an older one is dropped.
 */
export function usePagedHistory<T>(storageKey: string, fetchPage: (page: number, size: number) => Promise<RunPage<T>>) {
  const history = ref(null) as Ref<RunPage<T> | null>
  const page = ref(0)
  const stored = Number(localStorage.getItem(storageKey))
  const size = ref(PAGE_SIZES.includes(stored) ? stored : 20)

  /** number of the last request started */
  let lastRequest = 0

  async function load(): Promise<void> {
    const request = ++lastRequest
    let r: RunPage<T>
    try {
      r = await fetchPage(page.value, size.value)
    } catch (e) {
      if (request !== lastRequest) return
      throw e
    }
    if (request !== lastRequest) return
    // page that became empty (shorter history): back to the last page
    if (!r.items.length && r.total && page.value > 0) {
      page.value = Math.max(0, Math.ceil(r.total / size.value) - 1)
      return load()
    }
    history.value = r
  }

  function setPage(p: number) {
    page.value = p
    void load().catch(toastError)
  }

  function setSize(s: number) {
    // keeps the first row shown visible
    page.value = Math.floor((page.value * size.value) / s)
    size.value = s
    localStorage.setItem(storageKey, String(s))
    void load().catch(toastError)
  }

  return { history, page, size, load, setPage, setSize }
}
