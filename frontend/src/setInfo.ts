import { ref, shallowRef, watch } from 'vue'
import { api, type SetInfo } from './api'
import { store } from './store'

/**
 * Loading of the pieces of a set and of their owners, shared by `SetPanel` and `OverlayCard`: `setKey()` gives the set
 * to ask for (nothing for an item outside a set). Loaded again when the set changes and at each revision.
 * `failure` holds the last request that failed: the caller tells it to the user.
 */
export function useSetInfo(setKey: () => string | null | undefined) {
  const info = ref<SetInfo | null>(null)
  const loading = ref(false)
  const failure = shallowRef<{ key: string; error: unknown } | null>(null)

  // one answer per set, forgotten at each new scan
  const cache = new Map<string, SetInfo>()
  /** last request of each set since the last scan: the answer and the failure of an older one are dropped */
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
    if (key !== lastKey) info.value = null
    lastKey = key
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
      if (isShown()) info.value = res
    } catch (error) {
      if (isLast()) failure.value = { key, error }
    } finally {
      if (isLast() && isShown()) loading.value = false
    }
  }
  watch(() => [setKey(), store.revision], load, { immediate: true })

  return { info, loading, failure }
}

/** number of pieces of the set owned at least once */
export const ownedPieces = (set: SetInfo) => set.members.filter((m) => m.owners.length > 0).length
