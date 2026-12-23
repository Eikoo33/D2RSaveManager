import { ref, watch, type Ref } from 'vue'
import { store, toastError } from './store'

/**
 * loading of the copies of an item under its card, shared by `UniquePanel` and `RunewordPanel`: `key()` gives what to
 * ask for (null: nothing to ask for), `fetch(key)` calls the API. Loaded again when the key changes and at each
 * revision. An answer that arrives after a change of key is out of date and ignored. A failure is shown as an error
 * message.
 */
export function useCopiesLoading<K, T>(key: () => K | null, fetch: (key: K) => Promise<T>) {
  const info = ref(null) as Ref<T | null>
  const loading = ref(false)

  async function load() {
    const asked = key()
    info.value = null
    if (asked == null) return
    loading.value = true
    try {
      const res = await fetch(asked)
      if (key() === asked) info.value = res
    } catch (e) {
      toastError(e)
    } finally {
      loading.value = false
    }
  }
  watch([key, () => store.revision], load, { immediate: true })

  return { info, loading }
}
