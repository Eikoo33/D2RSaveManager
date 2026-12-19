import { ref, watch, type Ref } from 'vue'
import { store, toastError } from './store'

/**
 * chargement des exemplaires d'un objet sous sa carte, partagé par `UniquePanel` et `RunewordPanel` : `key()` donne
 * ce qu'il faut demander (null : rien à demander), `fetch(key)` appelle l'API. Rechargé quand la clé change et à chaque
 * révision ; une réponse arrivée après un changement de clé est périmée et ignorée ; un échec part en message d'erreur.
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
