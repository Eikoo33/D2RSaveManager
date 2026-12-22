import { computed, onBeforeUnmount, onMounted, ref, type Ref } from 'vue'

/**
 * Floating card that the pointer moves by its top band; `card` is the template ref of the card, `floating` tells
 * whether it floats (a card docked in its page does not move). The band calls `startDrag` on `pointerdown`, the card
 * takes `style` (its translation) and tells `dragging` while it is moved. It stops at the edges of the window and keeps
 * its place until it is closed; a window made smaller brings it back inside. Pointer only: there is no keyboard way.
 */
export function useDraggableCard(card: Ref<HTMLElement | null>, floating: () => boolean) {
  /** translation from the place that the page gives to the card, null as long as it has not been moved */
  const offset = ref<{ x: number; y: number } | null>(null)
  const dragging = ref(false)
  const style = computed(() => offset.value && { transform: `translate(${offset.value.x}px, ${offset.value.y}px)` })

  /** function that translates the card by a distance of the pointer from its current place, kept inside the window */
  function mover() {
    const el = card.value!
    const box = el.getBoundingClientRect()
    const from = offset.value ?? { x: 0, y: 0 }
    // the translation is counted before the zoom of the page, the pointer after it; an older browser has no such field
    const zoom = el.currentCSSZoom || 1
    // the left and top edges win: a card taller than the window keeps its band in view
    const kept = (distance: number, before: number, after: number) =>
      Math.max(-before, Math.min(distance, after)) / zoom
    return (x: number, y: number) => {
      offset.value = {
        x: from.x + kept(x, box.left, innerWidth - box.right),
        y: from.y + kept(y, box.top, innerHeight - box.bottom),
      }
    }
  }

  function startDrag(down: PointerEvent) {
    // the links and the buttons of the band keep their click
    const control = (down.target as Element).closest('button, a, [role="link"]')
    if (!floating() || down.button !== 0 || control) return
    const band = down.currentTarget as HTMLElement
    const translate = mover()
    const move = (e: PointerEvent) => translate(e.clientX - down.clientX, e.clientY - down.clientY)
    const stop = () => {
      dragging.value = false
      band.removeEventListener('pointermove', move)
      band.removeEventListener('pointerup', stop)
      band.removeEventListener('pointercancel', stop)
    }
    band.setPointerCapture(down.pointerId)
    dragging.value = true
    band.addEventListener('pointermove', move)
    band.addEventListener('pointerup', stop)
    band.addEventListener('pointercancel', stop)
  }

  function keepInside() {
    if (offset.value) mover()(0, 0)
  }
  onMounted(() => window.addEventListener('resize', keepInside))
  onBeforeUnmount(() => window.removeEventListener('resize', keepInside))

  return { dragging, style, startDrag }
}
