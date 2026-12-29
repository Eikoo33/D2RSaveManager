import { onActivated, onMounted, type Ref } from 'vue'

/**
 * Keeps the scroll position of a list while its view, kept alive, is behind another tab: the browser forgets it as soon
 * as the list leaves the page, before `onDeactivated`. So it is noted at each scroll, and put back when the view
 * returns, before the browser draws. The function returned puts the list at its top, even behind another tab.
 */
export function useKeptScroll(list: Ref<HTMLElement | null>): () => void {
  let top = 0
  onMounted(() => {
    const el = list.value!
    const note = () => {
      // the event of a last scroll can come once the list has left the page, where its position is 0
      if (el.clientHeight) top = el.scrollTop
    }
    el.addEventListener('scroll', note, { passive: true })
  })
  onActivated(() => {
    list.value!.scrollTop = top
  })
  return () => {
    top = 0
    list.value!.scrollTop = 0
  }
}
