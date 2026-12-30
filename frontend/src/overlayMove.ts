import type { PageMessage } from './overlayShell'

/** what ends a move: the release of the pointer, or its loss */
const ENDS = ['pointerup', 'pointercancel', 'lostpointercapture'] as const

/**
 * Card of the overlay that the pointer moves by its head, which calls this function on `pointerdown`. The page moves
 * nothing itself: it sends `grabCard`, then the distance of the pointer from the point of the press, and its window
 * follows. The distance is read on the screen: the page moves with its window, so the place of the pointer in the page
 * hardly changes. The end of the move has no message.
 */
export function moveWindow(down: PointerEvent, send: (message: PageMessage) => void) {
  // the buttons of the head keep their click
  if (down.button !== 0 || (down.target as Element).closest('button')) return
  const head = down.currentTarget as HTMLElement
  let last = { x: 0, y: 0 }
  const move = (e: PointerEvent) => {
    const x = Math.round(e.screenX - down.screenX)
    const y = Math.round(e.screenY - down.screenY)
    // the window that moves under a still pointer makes the browser tell a move too
    if (x === last.x && y === last.y) return
    last = { x, y }
    send({ type: 'moveCard', x, y })
  }
  const stop = () => {
    head.removeEventListener('pointermove', move)
    for (const end of ENDS) head.removeEventListener(end, stop)
  }
  head.setPointerCapture(down.pointerId)
  head.addEventListener('pointermove', move)
  for (const end of ENDS) head.addEventListener(end, stop)
  send({ type: 'grabCard' })
}
