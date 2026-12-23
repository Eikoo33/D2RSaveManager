import { nextTick, type Ref } from 'vue'
import type { ItemRecord } from './api'

/**
 * up / down arrows on a list of items: selects the previous or next item of `navigable()` (items shown and selectable,
 * in order), bounded to the first and the last one. When this list holds no selected item, they go on from the position
 * `resume(step)` (`step`: 1 down, -1 up), which can be just after its end; at -1, both take the first item. The list
 * scrolls to keep the row `rowSelector` of `listEl` visible (no animation: it must follow the key repeat). A drop-down
 * list (`SELECT`) keeps its arrows; without an item, nothing happens.
 */
export function useListKeys(
  navigable: () => ItemRecord[],
  selected: Ref<ItemRecord | null>,
  listEl: Ref<HTMLElement | null>,
  rowSelector: string,
  resume: (step: 1 | -1) => number,
) {
  return function onKey(e: KeyboardEvent) {
    const list = navigable()
    if (!list.length || (e.target as HTMLElement).tagName === 'SELECT') return
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return
    const step = e.key === 'ArrowDown' ? 1 : -1
    const chosen = list.findIndex((r) => r.id === selected.value?.id)
    const i = chosen === -1 ? resume(step) : chosen
    selected.value = list[Math.max(0, Math.min(list.length - 1, i + step))]
    e.preventDefault()
    void nextTick(() => listEl.value!.querySelector(rowSelector)!.scrollIntoView({ block: 'nearest' }))
  }
}
