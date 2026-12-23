import { computed, onBeforeUnmount, onMounted, ref, type Ref } from 'vue'

/** part of the window where the element can be seen: what scrolls or cuts its content around it limits it */
export function visibleRoom(el: HTMLElement) {
  const room = { left: 0, top: 0, right: innerWidth, bottom: innerHeight }
  for (let around = el.parentElement; around; around = around.parentElement) {
    if (!/auto|scroll|hidden|clip/.test(getComputedStyle(around).overflow)) continue
    const box = around.getBoundingClientRect()
    room.left = Math.max(room.left, box.left)
    room.top = Math.max(room.top, box.top)
    room.right = Math.min(room.right, box.right)
    room.bottom = Math.min(room.bottom, box.bottom)
  }
  return room
}

/** zoom of the page around the element: the window measures after it, a style counts before it; older browsers: 1 */
export const cssZoom = (el: Element) => el.currentCSSZoom || 1

/** translation from the place that the page gives to the card, null as long as it has not been moved */
export type Offset = { x: number; y: number } | null

/**
 * Floating card that the pointer moves by its top band; `card` is the template ref of the card, `floating` tells
 * whether it floats (a card docked in its page does not move). The band calls `startDrag` on `pointerdown`, the card
 * takes `style` (its translation) and tells `dragging` while it is moved. It stops at the edges of the window, and of
 * the part of the page that scrolls around it, which would cut its band. It keeps its place until it is closed; a
 * window made smaller or a card that grows brings it back inside, and so does `keepInside`, to call when the content of
 * the card changes. A page that takes the card away and shows it again keeps its move in `offset`.
 * Pointer only: there is no keyboard way.
 */
export function useDraggableCard(
  card: Ref<HTMLElement | null>,
  floating: () => boolean,
  offset: Ref<Offset> = ref(null),
) {
  const dragging = ref(false)
  const style = computed(() => offset.value && { transform: `translate(${offset.value.x}px, ${offset.value.y}px)` })

  /** function that translates the card by a distance of the pointer from its current place, kept inside the window */
  function mover() {
    const el = card.value!
    const box = el.getBoundingClientRect()
    const room = visibleRoom(el)
    const from = offset.value ?? { x: 0, y: 0 }
    const zoom = cssZoom(el)
    // the left and top edges win: a card taller than its room keeps its band in view
    const kept = (distance: number, before: number, after: number) =>
      Math.max(-before, Math.min(distance, after)) / zoom
    return (x: number, y: number) => {
      offset.value = {
        x: from.x + kept(x, box.left - room.left, room.right - box.right),
        y: from.y + kept(y, box.top - room.top, room.bottom - box.bottom),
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
  const growth = new ResizeObserver(keepInside)
  onMounted(() => {
    keepInside()
    window.addEventListener('resize', keepInside)
    growth.observe(card.value!)
  })
  onBeforeUnmount(() => {
    window.removeEventListener('resize', keepInside)
    growth.disconnect()
  })

  return { dragging, style, startDrag, keepInside }
}
