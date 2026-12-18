import { ref, type Ref } from 'vue'
import type { RunPage } from './api'
import { toastError } from './store'

/** tailles de page proposées par `HistoryPager` ; une taille mémorisée hors de cette liste est ignorée */
export const PAGE_SIZES = [20, 50, 100]

/**
 * historique paginé (onglets Sauvegardes et Scans) : 20 lignes par défaut, taille mémorisée dans le navigateur sous
 * `storageKey`, reprise seulement si elle fait partie de `PAGE_SIZES` (l'API refuse une taille hors de 1 à 100).
 * `fetchPage` lit une page de l'API ; `load()` relit la page courante et rejette si l'API échoue,
 * `setPage()` et `setSize()` (ceux de `HistoryPager`) affichent l'erreur.
 */
export function usePagedHistory<T>(storageKey: string, fetchPage: (page: number, size: number) => Promise<RunPage<T>>) {
  const history = ref(null) as Ref<RunPage<T> | null>
  const page = ref(0)
  const stored = Number(localStorage.getItem(storageKey))
  const size = ref(PAGE_SIZES.includes(stored) ? stored : 20)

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
