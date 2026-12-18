import { nextTick, type Ref } from 'vue'
import type { ItemRecord } from './api'

/**
 * flèches haut / bas sur une liste d'objets : sélectionne l'objet précédent ou suivant de `navigable()` (objets
 * affichés et sélectionnables, dans l'ordre), borné au premier et au dernier ; sans sélection, les deux prennent le
 * premier. La liste défile pour garder la ligne `rowSelector` de `listEl` visible (sans animation : la répétition de
 * touche doit suivre). Une liste déroulante (`SELECT`) garde ses flèches ; sans objet, rien ne se passe.
 */
export function useListKeys(
  navigable: () => ItemRecord[],
  selected: Ref<ItemRecord | null>,
  listEl: Ref<HTMLElement | null>,
  rowSelector: string,
) {
  return function onKey(e: KeyboardEvent) {
    const list = navigable()
    if (!list.length || (e.target as HTMLElement).tagName === 'SELECT') return
    const i = selected.value ? list.findIndex((r) => r.id === selected.value!.id) : -1
    if (e.key === 'ArrowDown') selected.value = list[Math.min(list.length - 1, i + 1)]
    else if (e.key === 'ArrowUp') selected.value = list[Math.max(0, i - 1)]
    else return
    e.preventDefault()
    void nextTick(() => listEl.value!.querySelector(rowSelector)!.scrollIntoView({ block: 'nearest' }))
  }
}
