import { nextTick, type Ref } from 'vue'

/**
 * Moves the choice by one line, down (1) or up (-1), in a list of lines, items most often: selects the previous or next
 * item of `navigable()` (items shown and selectable, in order), bounded to the first and the last one. When this list
 * holds no selected item, it goes on from the position `resume(step)`, which can be just after its end; at -1, the
 * default, both ways take the first item. The list scrolls to keep the row `rowSelector` of `listEl` visible (no
 * animation: it must follow the key repeat). Tells whether there was an item: without any, nothing happens.
 */
export function useListSteps<T extends { id: string }>(
  navigable: () => T[],
  selected: Ref<T | null>,
  listEl: Ref<HTMLElement | null>,
  rowSelector: string,
  resume: (step: 1 | -1) => number = () => -1,
) {
  return function move(step: 1 | -1): boolean {
    const list = navigable()
    if (!list.length) return false
    const chosen = list.findIndex((r) => r.id === selected.value?.id)
    const i = chosen === -1 ? resume(step) : chosen
    selected.value = list[Math.max(0, Math.min(list.length - 1, i + step))]
    void nextTick(() => listEl.value!.querySelector(rowSelector)!.scrollIntoView({ block: 'nearest' }))
    return true
  }
}

/** up / down arrows on the list of `useListSteps`, whose parameters it takes. A drop-down list (`SELECT`) keeps its arrows */
export function useListKeys<T extends { id: string }>(...list: Parameters<typeof useListSteps<T>>) {
  const move = useListSteps(...list)
  return function onKey(e: KeyboardEvent) {
    if ((e.target as HTMLElement).tagName === 'SELECT') return
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return
    if (move(e.key === 'ArrowDown' ? 1 : -1)) e.preventDefault()
  }
}
