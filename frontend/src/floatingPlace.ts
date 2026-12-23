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

/** place of a card, as its style */
export interface Place {
  left: string
  top: string
}

/** distance between two cards that would open at the same place, in px: the band of the one below stays in view */
const SHIFT = 24

/** `value` moved by `distance`: forwards while it stays under `last`, otherwise backwards, never before `first` */
const shifted = (value: number, distance: number, first: number, last: number) =>
  value + distance <= last ? value + distance : Math.max(first, value - distance)

/** highest place of a card: the top of the room, or the ceiling when it is lower */
const highest = ({ room, ceiling }: Pick<FloatingMeasures, 'room' | 'ceiling'>) =>
  Math.max(room.top, ceiling ?? room.top)

/**
 * Opening place of a floating card, as the style of the card: on the right of its anchor and level with its top, on the
 * left when the right is too narrow, higher when the card would pass the bottom. It stays inside the room, whose left
 * and top edges win: a card taller than the room starts at the top and passes the bottom, its description is never cut.
 * A place in `taken`, those of the cards already open, is left for the next free one, shifted step by step inside the
 * room; without a free one, the card covers the other.
 */
export function floatingPlace({
  anchor,
  card,
  room,
  ceiling,
  gap,
  taken = [],
}: FloatingMeasures & { gap: number; taken?: Place[] }): Place {
  const firstTop = highest({ room, ceiling })
  const lastLeft = room.right - card.width
  const lastTop = room.bottom - card.height
  const onRight = anchor.right + gap
  const left = Math.max(room.left, onRight <= lastLeft ? onRight : Math.min(anchor.left - gap - card.width, lastLeft))
  const top = Math.max(firstTop, Math.min(anchor.top, lastTop))
  const places = [0, ...taken.map((_, i) => (i + 1) * SHIFT)].map((distance) => ({
    left: shifted(left, distance, room.left, lastLeft),
    top: shifted(top, distance, firstTop, lastTop),
  }))
  const isFree = (p: { left: number; top: number }) =>
    !taken.some((t) => Math.abs(parseFloat(t.left) - p.left) < 1 && Math.abs(parseFloat(t.top) - p.top) < 1)
  const free = places.find(isFree) ?? places[0]
  return { left: `${free.left}px`, top: `${free.top}px` }
}

/**
 * Place of an open card whose height has changed: the same one, or higher when the card would pass the bottom of the
 * room, with the same limits as at its opening.
 */
export function raisedPlace(place: Place, measures: Omit<FloatingMeasures, 'anchor'>): Place {
  const lastTop = measures.room.bottom - measures.card.height
  const top = Math.min(parseFloat(place.top), Math.max(highest(measures), lastTop))
  return { left: place.left, top: `${top}px` }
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
