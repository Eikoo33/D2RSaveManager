import { onMounted, onUnmounted, type Ref } from 'vue'
import { sendToShell } from './overlayShell'

/**
 * Tells the window of the overlay the height of its surface (message `contentHeight`), first when it is shown, then at
 * each change: the window takes this height and never hides an empty part of the game. The height is in logical pixels,
 * rounded up so that the last line is never cut. To call in the `setup` of the view that holds the surface.
 */
export function usePostedHeight(surface: Readonly<Ref<HTMLElement | null>>) {
  let posted = 0
  const observer = new ResizeObserver(() => {
    const height = Math.ceil(surface.value!.getBoundingClientRect().height)
    if (height === posted) return
    posted = height
    sendToShell({ type: 'contentHeight', height })
  })
  onMounted(() => observer.observe(surface.value!))
  onUnmounted(() => observer.disconnect())
}
