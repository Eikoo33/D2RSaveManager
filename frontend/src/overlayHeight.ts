import { onMounted, onUnmounted, watch, type Ref } from 'vue'
import { sendToShell } from './overlayShell'

/** element of a view, as its template reference gives it */
type Shown = Readonly<Ref<HTMLElement | null | undefined>>

/**
 * Height that a surface needs, whatever its window leaves it. A window too low caps the surface (its `max-height`): the
 * surface is measured without this limit, which comes back at once. Each content then keeps its scroll inside its
 * parent.
 */
function wholeHeight(surface: HTMLElement, contents: Shown[]) {
  const parts = contents.flatMap(({ value }) => value?.parentElement ?? [])
  const tops = parts.map((part) => part.scrollTop)
  surface.style.maxHeight = 'none'
  const { height } = surface.getBoundingClientRect()
  surface.style.maxHeight = ''
  parts.forEach((part, i) => (part.scrollTop = tops[i]))
  return Math.ceil(height)
}

/**
 * Tells the window of the overlay the height of its surface (message `contentHeight`), first when it is shown, then at
 * each change: the window takes this height and never hides an empty part of the game. The height is in logical pixels,
 * rounded up so that the last line is never cut. To call in the `setup` of the view that holds the surface. A surface
 * that its window can cap also gives its `contents`: they change without a change of its own size.
 */
export function usePostedHeight(surface: Shown, contents: Shown[] = []) {
  let posted = 0
  const observer = new ResizeObserver(() => {
    const height = wholeHeight(surface.value!, contents)
    if (height === posted) return
    posted = height
    sendToShell({ type: 'contentHeight', height })
  })
  onMounted(() => observer.observe(surface.value!))
  watch(contents, (shown) => shown.forEach((content) => content && observer.observe(content)), { flush: 'post' })
  onUnmounted(() => observer.disconnect())
}
