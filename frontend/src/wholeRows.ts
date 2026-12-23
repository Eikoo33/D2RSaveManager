import { onBeforeUnmount, ref, watch, type Ref } from 'vue'

/**
 * Number of rows that a list shows whole in its height, for a list that neither scrolls nor cuts a row: the rows from
 * this number on are to be hidden with `visibility: hidden`, which keeps their place and takes them out of the reach of
 * the keyboard. `list` is the template ref of the list, positioned (`position: relative`), with one child per row;
 * `rows` gives what the list shows, whose change makes it look at its new rows. The size of the list and of each row is
 * followed: window made higher or narrower, fonts loaded. Every row is shown until the first measure.
 */
export function useWholeRows(list: Ref<HTMLElement | null>, rows: () => unknown): Ref<number> {
  const whole = ref(Infinity)
  const measure = () => {
    const { children, clientHeight } = list.value!
    // the sizes are rounded: a last row that fits can seem 1 px too low
    const cut = [...(children as HTMLCollectionOf<HTMLElement>)].findIndex(
      (row) => row.offsetTop + row.offsetHeight > clientHeight + 1,
    )
    whole.value = cut < 0 ? Infinity : cut
  }
  const sizes = new ResizeObserver(measure)
  // the browser also calls an observer when it starts to look at an element: the new rows are measured at once
  watch(
    [list, rows],
    () => {
      sizes.disconnect()
      if (list.value) for (const el of [list.value, ...list.value.children]) sizes.observe(el)
    },
    { flush: 'post' },
  )
  onBeforeUnmount(() => sizes.disconnect())
  return whole
}
