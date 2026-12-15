import { ref, type Ref } from 'vue'
import type { RunPage } from './api'
import { toastError } from './store'

/**
 * historique paginé (onglets Sauvegardes et Scans) : 20 lignes par défaut, taille mémorisée dans le navigateur sous
 * `storageKey`. `fetchPage` lit une page de l'API ; `load()` relit la page courante et rejette si l'API échoue,
 * `setPage()` et `setSize()` (ceux de `HistoryPager`) affichent l'erreur.
 */
export function usePagedHistory<T>(storageKey: string, fetchPage: (page: number, size: number) => Promise<RunPage<T>>) {
  const history = ref(null) as Ref<RunPage<T> | null>
  const page = ref(0)
  const size = ref(Number(localStorage.getItem(storageKey)) || 20)

  async function load(): Promise<void> {
    const r = await fetchPage(page.value, size.value)
    // page devenue vide (historique raccourci) : retour à la dernière page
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
    // garde la première ligne affichée visible
    page.value = Math.floor((page.value * size.value) / s)
    size.value = s
    localStorage.setItem(storageKey, String(s))
    void load().catch(toastError)
  }

  return { history, page, size, load, setPage, setSize }
}
