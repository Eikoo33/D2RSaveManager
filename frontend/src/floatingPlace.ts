import { cssZoom, visibleRoom } from './draggableCard'

type Box = Pick<DOMRectReadOnly, 'left' | 'top' | 'right' | 'bottom'>

/** what decides the place of the card: every number has the same origin and the same unit */
export interface FloatingMeasures {
  /** what the card describes: the grid of the item, its tile or its line */
  anchor: Box
  card: { width: number; height: number }
  /** part of the page where the card can be seen */
  room: Box
  /** the card never opens above it */
  ceiling?: number
}

/**
 * Opening place of a floating card, as the style of the card: on the right of its anchor and level with its top, on the
 * left when the right is too narrow, higher when the card would pass the bottom. It stays inside the room, whose left
 * and top edges win: a card taller than the room starts at the top and passes the bottom, its description is never cut.
 */
export function floatingPlace({ anchor, card, room, ceiling, gap }: FloatingMeasures & { gap: number }) {
  const onRight = anchor.right + gap
  const lastLeft = room.right - card.width
  const left = onRight <= lastLeft ? onRight : Math.min(anchor.left - gap - card.width, lastLeft)
  const top = Math.min(anchor.top, room.bottom - card.height)
  return {
    left: `${Math.max(room.left, left)}px`,
    top: `${Math.max(room.top, ceiling ?? room.top, top)}px`,
  }
}

/**
 * Measures of a rendered card, in the pixels of the page: those of its style, which the zoom of the page enlarges and
 * in which `useDraggableCard` moves it. They count from `origin`, the positioned element that places the card. The room
 * is the one where the card can be moved. The top of `bar`, when there is one, is the ceiling.
 */
export function measureFloating(card: HTMLElement, anchor: Element, origin: Element, bar?: Element): FloatingMeasures {
  const zoom = cssZoom(card)
  const from = origin.getBoundingClientRect()
  // a position counts from the inside of the border, and moves with what the element scrolls
  const x = (left: number) => (left - from.left) / zoom - origin.clientLeft + origin.scrollLeft
  const y = (top: number) => (top - from.top) / zoom - origin.clientTop + origin.scrollTop
  const inPage = (box: Box) => ({
    left: x(box.left),
    top: y(box.top),
    right: x(box.right),
    bottom: y(box.bottom),
  })
  const { width, height } = card.getBoundingClientRect()
  return {
    anchor: inPage(anchor.getBoundingClientRect()),
    card: { width: width / zoom, height: height / zoom },
    room: inPage(visibleRoom(card)),
    ceiling: bar && y(bar.getBoundingClientRect().top),
  }
}
