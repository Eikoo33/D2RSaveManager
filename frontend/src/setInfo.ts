import { ref, watch } from 'vue'
import { api, type SetInfo } from './api'
import { store } from './store'

/**
 * Loading of the pieces of a set and of their owners, shared by `SetPanel` and `OverlayCard`: `setKey()` gives the set
 * to ask for (nothing for an item outside a set). Loaded again when the set changes and at each revision; `load` asks
 * again for the set shown. `failure` says why the set shown could not be read, empty when it was; `onFailure` hears
 * the failure of the last request of each set, even of a set no longer shown.
 */
export function useSetInfo(setKey: () => string | null | undefined, onFailure?: (error: unknown) => void) {
  const info = ref<SetInfo | null>(null)
  const loading = ref(false)
  const failure = ref('')

  // one answer per set, forgotten at each revision
  const cache = new Map<string, SetInfo>()
  /** last request of each set since the last revision: the answer and the failure of an older one are dropped */
  const requests = new Map<string, Promise<SetInfo>>()
  watch(
    () => store.revision,
    () => {
      cache.clear()
      requests.clear()
    },
  )

  /** key of the set loaded last */
  let lastKey: string | null | undefined
  /**
   * loads the pieces of the set shown. Another set forgets at once those of the former one; an answer that comes once
   * another set is shown is kept for later
   */
  async function load() {
    const key = setKey()
    if (key !== lastKey) {
      info.value = null
      failure.value = ''
    }
    lastKey = key
    loading.value = false
    if (!key) return
    const cached = cache.get(key)
    if (cached) {
      info.value = cached
      return
    }
    loading.value = true
    const request = api.set(key)
    requests.set(key, request)
    const isLast = () => requests.get(key) === request
    const isShown = () => setKey() === key
    try {
      const res = await request
      if (!isLast()) return
      cache.set(key, res)
      if (!isShown()) return
      info.value = res
      failure.value = ''
    } catch (e) {
      if (!isLast()) return
      onFailure?.(e)
      if (isShown()) failure.value = (e as Error).message
    } finally {
      if (isLast() && isShown()) loading.value = false
    }
  }
  watch(() => [setKey(), store.revision], load, { immediate: true })

  return { info, loading, failure, load }
}

/** number of pieces of the set owned at least once */
export const ownedPieces = (set: SetInfo) => set.members.filter((m) => m.owners.length > 0).length
