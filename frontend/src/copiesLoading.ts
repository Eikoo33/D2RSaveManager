import { ref, watch, type Ref } from 'vue'
import { store, toastError } from './store'

/**
 * loading of the copies of an item under its card, shared by `UniquePanel` and `RunewordPanel`: `key()` gives what to
 * ask for (null: nothing to ask for), `fetch(key)` calls the API. Loaded again when the key changes and at each
 * revision. A new key forgets the former answer at once. A new revision keeps it until the next one arrives, so that
 * nothing blinks. Only the last request started counts: the answer or the failure of an older one is dropped. A failure
 * is shown as an error message.
 */
export function useCopiesLoading<K, T>(key: () => K | null, fetch: (key: K) => Promise<T>) {
  const info = ref(null) as Ref<T | null>
  const loading = ref(false)
  /** key of the last request */
  let lastKey: K | null = null
  /** number of the last request */
  let lastRequest = 0

  async function load() {
    const request = ++lastRequest
    const asked = key()
    if (asked !== lastKey) info.value = null
    lastKey = asked
    loading.value = asked != null
    if (asked == null) return
    try {
      const res = await fetch(asked)
      if (request === lastRequest) info.value = res
    } catch (e) {
      if (request === lastRequest) toastError(e)
    } finally {
      if (request === lastRequest) loading.value = false
    }
  }
  watch([key, () => store.revision], load, { immediate: true })

  return { info, loading }
}
