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
  /** given for a card that opens above its anchor and not beside it: the card never goes below it */
  floor?: number
}

/** place of a card, as its style */
export interface Place {
  left: string
  top: string
  /** only for a card that has a floor: beyond this height, its description scrolls */
  maxHeight?: string
}

/** gap between a card and its anchor, or the window above which it opens, in px */
export const GAP = 10

/** distance between two cards that would open at the same place, in px: the band of the one below stays in view */
const SHIFT = 24

/** `value` moved by `distance`: forwards while it stays under `last`, otherwise backwards, never before `first` */
const shifted = (value: number, distance: number, first: number, last: number) =>
  value + distance <= last ? value + distance : Math.max(first, value - distance)

/** highest place of a card: the top of the room, or the ceiling when it is lower */
const highest = ({ room, ceiling }: Pick<FloatingMeasures, 'room' | 'ceiling'>) =>
  Math.max(room.top, ceiling ?? room.top)

/** lowest place of the bottom of a card: the bottom of the room, or the floor when it is higher */
const lowest = ({ room, floor }: Pick<FloatingMeasures, 'room' | 'floor'>) =>
  Math.min(room.bottom, floor ?? room.bottom)

/** height of the space where a card can be, whatever its own height */
export const freeHeight = (measures: Pick<FloatingMeasures, 'room' | 'ceiling' | 'floor'>) =>
  lowest(measures) - highest(measures)

/** height limit of a card that has a floor: the whole space above it; none for the others */
const heightLimit = (measures: Pick<FloatingMeasures, 'room' | 'ceiling' | 'floor'>) =>
  measures.floor === undefined ? {} : { maxHeight: `${freeHeight(measures)}px` }

/**
 * Opening place of a floating card, as the style of the card: on the right of its anchor and level with its top, on the
 * left when the right is too narrow, higher when the card would pass the bottom. It stays inside the room, whose left
 * and top edges win: a card taller than the room starts at the top and passes the bottom, its description is never cut.
 * With a floor, the card opens above it, level with the left of its anchor. It never covers what is below: a card
 * taller than this space takes its height, and its description scrolls.
 * A place in `taken`, those of the cards already open, is left for the next free one, shifted step by step inside the
 * room; without a free one, the card covers the other.
 */
export function floatingPlace({
  anchor,
  card,
  room,
  ceiling,
  floor,
  gap,
  taken = [],
}: FloatingMeasures & { gap: number; taken?: Place[] }): Place {
  const firstTop = highest({ room, ceiling })
  const lastLeft = room.right - card.width
  const lastTop = lowest({ room, floor }) - card.height
  const onRight = anchor.right + gap
  const beside = { left: onRight <= lastLeft ? onRight : anchor.left - gap - card.width, top: anchor.top }
  const wanted = floor === undefined ? beside : { left: anchor.left, top: lastTop }
  const left = Math.max(room.left, Math.min(wanted.left, lastLeft))
  const top = Math.max(firstTop, Math.min(wanted.top, lastTop))
  const places = [0, ...taken.map((_, i) => (i + 1) * SHIFT)].map((distance) => ({
    left: shifted(left, distance, room.left, lastLeft),
    top: shifted(top, distance, firstTop, lastTop),
  }))
  const isFree = (p: { left: number; top: number }) =>
    !taken.some((t) => Math.abs(parseFloat(t.left) - p.left) < 1 && Math.abs(parseFloat(t.top) - p.top) < 1)
  const free = places.find(isFree) ?? places[0]
  return { left: `${free.left}px`, top: `${free.top}px`, ...heightLimit({ room, ceiling, floor }) }
}

/**
 * Place of an open card whose height has changed: the same one, or higher when the card would pass the bottom of the
 * room, or its floor, with the same limits as at its opening.
 */
export function raisedPlace(place: Place, measures: Omit<FloatingMeasures, 'anchor'>): Place {
  const lastTop = lowest(measures) - measures.card.height
  const top = Math.min(parseFloat(place.top), Math.max(highest(measures), lastTop))
  return { left: place.left, top: `${top}px`, ...heightLimit(measures) }
}

/**
 * Measures of a rendered card, in the pixels of the page: those of its style, which the zoom of the page enlarges and
 * in which `useDraggableCard` moves it. They count from `origin`, the positioned element that places the card. The room
 * is the one where the card can be moved. The top of `bar`, when there is one, is the ceiling. The floor is just above
 * the top of `under`, the window above which the card opens, when there is one.
 */
export function measureFloating(
  card: HTMLElement,
  anchor: Element,
  origin: Element,
  bar?: Element,
  under?: Element,
): FloatingMeasures {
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
    floor: under && y(under.getBoundingClientRect().top) - GAP,
  }
}
