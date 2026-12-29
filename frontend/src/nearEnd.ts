import { onBeforeUnmount, watch, type Ref } from 'vue'

/**
 * Calls `load` when the end of a list that scrolls is near: less than one height of the list under what it shows.
 * `list` is the template ref of the list, `end` the one of an empty element after its last row. The end is looked at
 * only while `ready()` is true. The browser tells where it is each time this starts, so a load that leaves the end near
 * is followed by another one. It also tells when the end comes near later: scroll, group closed, window made higher.
 * Nothing loads while the list has no height, as in a tab that is hidden.
 */
export function useNearEnd(
  list: Ref<HTMLElement | null>,
  end: Ref<HTMLElement | null>,
  ready: () => boolean,
  load: () => void,
) {
  let observer: IntersectionObserver | undefined
  const stop = () => observer?.disconnect()
  watch(
    ready,
    (now) => {
      stop()
      if (!now) return
      observer = new IntersectionObserver(
        (seen) => {
          if (seen.at(-1)!.isIntersecting && list.value!.clientHeight) load()
        },
        { root: list.value, rootMargin: '0px 0px 100% 0px' },
      )
      observer.observe(end.value!)
    },
    { flush: 'post' },
  )
  onBeforeUnmount(stop)
}
