import { ref, watch } from 'vue'
import { api, type Facet } from './api'
import { itemLang } from './i18n'
import { store } from './store'

/** filters of the Items tab without a value: the starting state, which "Reset filters" restores (the sort stays) */
export const NO_FILTER = {
  q: '',
  category: '',
  /** base code within the category (cm1, cm2, cm3 for the charms) */
  code: '',
  quality: '',
  scope: 'all' as 'all' | 'active' | 'archived',
  owner: '',
  ethereal: false,
  /** only the items of the move buffer */
  buffered: false,
  minSockets: '' as '' | number,
}

export type ItemFilterValues = typeof NO_FILTER

/** category that offers a filter by base type (size of the charms) */
export const SUB_TYPE_CATEGORY = 'char'

/**
 * Same value of a filter: the key of a base type joins the bases found, so "cm3" (grand charm) and "cm3,cs2" (with the
 * Sunder charm) are the same size. The other keys have no comma.
 */
export function sameValue(a: string, b: string): boolean {
  const keys = b.split(',')
  return a.split(',').some((key) => keys.includes(key))
}

/**
 * The values of `reference`, in its order, with their number of items in `served` (0 when the search finds none), then
 * the values served that `reference` does not know yet.
 */
export function withReference(reference: Facet[], served: Facet[]): Facet[] {
  return [
    ...reference.map((value) => ({ ...value, count: served.find((s) => sameValue(s.key, value.key))?.count ?? 0 })),
    ...served.filter((s) => !reference.some((value) => sameValue(s.key, value.key))),
  ]
}

/**
 * Every value that the filters can take in the saves, read by searches without text nor filter: when the view opens,
 * after each scan and when the item language changes. The API gives the base types only inside a category: they have
 * their own search. A failure keeps the values already read, without a message: the search of the tab reports it.
 */
export function useReferenceValues() {
  const reference = ref({ qualities: [] as Facet[], categories: [] as Facet[], codes: [] as Facet[] })
  let requestId = 0

  async function read() {
    const id = ++requestId
    const all = { ...NO_FILTER, page: 0, size: 1 }
    try {
      const [{ qualities, categories }, { codes = [] }] = await Promise.all([
        api.items(all),
        api.items({ ...all, category: SUB_TYPE_CATEGORY }),
      ])
      if (id === requestId) reference.value = { qualities, categories, codes }
    } catch {
      // reported by the search of the tab
    }
  }
  watch([() => store.revision, itemLang], read, { immediate: true })

  return reference
}
