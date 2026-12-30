import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  shallowReactive,
  shallowRef,
  type Ref,
  type StyleValue,
  type VNode,
} from 'vue'
import { config } from './config'
import type { Offset } from './draggableCard'
import { emptiesSearch, floatingAround, openWindows } from './escape'
import {
  floatingPlace,
  freeHeight,
  GAP,
  measureFloating,
  raisedPlace,
  type FloatingMeasures,
  type Place,
} from './floatingPlace'

/**
 * Free height under which a card that does not fit has a short band, in px: with the lines of the band, the text of the
 * item would have less than three lines beside the favourite lists and the rolls.
 */
const SHORT_BAND = 420

/** card open on a page: its item, whatever the page shows, told apart by its id */
export interface FloatingCard<T> {
  item: T
  /** stays when another item is chosen, and on a click outside */
  pinned: boolean
  /** reduced to what tells its item */
  folded: boolean
  /** its band leaves out the portrait and the lines, for lack of height (`SHORT_BAND`) */
  short: boolean
  /** the higher, the more recently the card had the focus */
  rank: number
  /** place where the card has opened, or higher since its content has grown */
  place: Place
  /** height of the card for which this place has been chosen, in px */
  height: number
  /** what the card follows, for that place, in px: its floor, or the top of its anchor when it has none */
  level: number
  /** move by its band since then */
  offset: Ref<Offset>
  /** drawn when its page was read again: it is drawn again at the same place */
  held: boolean
}

/** what the cards need from their page */
export interface CardsPage {
  /** positioned element that places the cards */
  origin: () => Element
  /** the cards never open above the top of this element */
  bar?: () => Element
  /** element that opens the card of this item: it gets the focus back; none when the page does not draw it */
  opener: (id: string) => HTMLElement | null | undefined
  /** element beside which the card opens, from the one that opens it */
  anchor: (opener: HTMLElement | null | undefined) => Element
  /** window above which the card of this item opens, without ever covering it; none: it opens beside its anchor */
  above?: (id: string) => Element | undefined
  /** selector of what can be clicked outside the cards without closing them: what opens a card, at least */
  keep: string
  /** the page does not scroll: a card that follows its anchor stays in the window, and its band can be short */
  still?: boolean
  /** what Escape closes, instead of the front card; tells whether it has closed something */
  onEscape?: () => boolean
}

/**
 * Floating item cards of a page, several at the same time. A click on an item calls `open`, which replaces the card not
 * pinned that was opened last; the pinned ones stay. Beyond the number of cards of the settings, the oldest one closes.
 * The page draws `cards` with `v-for`, keyed by the id of the item, in `ItemCardColumn` or `CollectionEntryDetail`, with
 * `v-bind="bind(card)"`.
 * `front` is the card that had the focus last: it is drawn above the others and Escape closes it. A click outside
 * closes the cards that are not pinned. A page that no longer draws its cards keeps them open, and finds them again as
 * they were; meanwhile neither Escape nor a click closes them. A page that has read its items again calls `refresh`: the
 * cards of the items still there stay as they were. It calls `hold` before a reading that takes the cards away. A card
 * that grows goes up to stay in the window. A page that moves its items calls `follow`: the cards stay beside them, or
 * above the window that `above` gives.
 */
export function useFloatingCards<T extends { id: string }>(page: CardsPage) {
  /** open cards, the oldest one first */
  const cards = shallowRef<FloatingCard<T>[]>([])
  /** elements of the cards that the page draws */
  const drawn = new Map<FloatingCard<T>, HTMLElement>()
  /** observers of the size of these elements */
  const growths = new Map<FloatingCard<T>, ResizeObserver>()
  /** card that had the focus when the page was read again */
  let focused: FloatingCard<T> | undefined
  let lastRank = 0
  const front = computed(() =>
    cards.value.reduce<FloatingCard<T> | null>((top, c) => (top && top.rank > c.rank ? top : c), null),
  )
  const lastUnpinned = () => cards.value.filter((c) => !c.pinned).at(-1)

  /** measures of a drawn card, beside or above this anchor */
  const measure = (card: FloatingCard<T>, el: HTMLElement, anchor: Element) =>
    measureFloating(el, anchor, page.origin(), page.bar?.(), page.above?.(card.item.id))
  const levelOf = ({ floor, anchor }: FloatingMeasures) => floor ?? anchor.top

  function bringToFront(card: FloatingCard<T>) {
    if (card !== front.value) card.rank = ++lastRank
  }

  /** opens the card of an item, or brings it to the front with the focus when it is already open */
  function open(item: T) {
    const already = cards.value.find((c) => c.item.id === item.id)
    if (already) {
      bringToFront(already)
      drawn.get(already)?.focus({ preventScroll: true })
      return
    }
    const replaced = lastUnpinned()
    const card = shallowReactive<FloatingCard<T>>({
      item,
      pinned: false,
      folded: false,
      short: false,
      rank: ++lastRank,
      place: { left: '0px', top: '0px' },
      height: 0,
      level: 0,
      offset: ref(null),
      held: false,
    })
    const limit = config.settings?.maxFloatingCards ?? 10
    cards.value = [...cards.value.filter((c) => c !== replaced), card].slice(-limit)
  }

  /** closes a card, what has opened it has the focus again */
  function close(card: FloatingCard<T>) {
    page.opener(card.item.id)?.focus({ preventScroll: true })
    cards.value = cards.value.filter((c) => c !== card)
  }
  function closeUnpinned() {
    cards.value = cards.value.filter((c) => c.pinned)
  }
  /** closes the front card, if the page draws the cards */
  function closeFront() {
    if (!drawn.size) return false
    close(front.value!)
    return true
  }

  /** before a new read of the items, which takes the cards away: remembers the drawn cards and the focused one */
  function hold() {
    // already away for a read that has not ended
    if (!drawn.size) return
    for (const card of drawn.keys()) card.held = true
    focused = [...drawn].find(([, el]) => el.contains(document.activeElement))?.[0]
  }
  /** after a new read of the items: each card shows its item as `find` gives it now, or closes when it gives none */
  function refresh(find: (item: T) => T | undefined) {
    cards.value = cards.value.filter((card) => {
      const item = find(card.item)
      if (item) card.item = item
      return item
    })
  }

  /**
   * Chooses the band of a card on a `still` page. It becomes short when the card fills a low space, and whole when the
   * space is higher again. Only the space decides to come back: a card made lower by its short band keeps it. This card
   * then comes down to its floor.
   */
  function chooseBand(card: FloatingCard<T>, measures: FloatingMeasures) {
    // no height: its tab is going away
    if (!page.still || !measures.card.height) return
    const space = freeHeight(measures)
    const before = card.short
    // less than a pixel is the rounding of the browser
    card.short = space < SHORT_BAND && (before || measures.card.height > space - 1)
    if (card.short && !before && measures.floor !== undefined) void nextTick(() => putOnFloor(card))
  }
  function putOnFloor(card: FloatingCard<T>) {
    const el = drawn.get(card)!
    const measures = measure(card, el, el)
    card.place = raisedPlace({ ...card.place, top: `${measures.floor}px` }, measures)
    card.height = measures.card.height
  }

  /**
   * The size of a card has changed: higher than before, it goes up to stay in the window. A tab left then shown again
   * changes the size too, without a higher card: it stays beside its item. A card that has been moved comes back inside
   * by itself (`useDraggableCard`).
   */
  function keepInside(card: FloatingCard<T>, el: HTMLElement) {
    const measures = measure(card, el, el)
    chooseBand(card, measures)
    // less than a pixel is the rounding of the browser
    if (card.offset.value || measures.card.height < card.height + 1) return
    card.place = raisedPlace(card.place, measures)
    card.height = measures.card.height
  }

  /**
   * The page has moved what opens the cards (window resized, rows hidden): each card follows its anchor. It keeps its
   * height beside it, even out of view, and takes the side that has room; on a `still` page, it goes up to stay in the
   * window. A card that has been moved stays, like the one whose opener is not drawn. A page out of the document
   * (another tab) has no place to give.
   * A card above a window follows the top of this window, and never covers it, even with less space than before.
   */
  function follow() {
    if (!page.origin().isConnected) return
    for (const [card, el] of drawn) {
      if (card.offset.value) continue
      const opener = page.opener(card.item.id)
      const measures = measure(card, el, opener ? page.anchor(opener) : el)
      if (opener) {
        const top = parseFloat(card.place.top) + levelOf(measures) - card.level
        card.place = { left: floatingPlace({ ...measures, gap: GAP }).left, top: `${Math.max(0, top)}px` }
        card.level = levelOf(measures)
      }
      if (!page.still && measures.floor === undefined) continue
      card.place = raisedPlace(card.place, measures)
      chooseBand(card, measures)
      // with more space than before, the card grows, then goes up
      card.height = measures.card.height
    }
  }

  /**
   * Card just drawn: placed beside its anchor, or above its window, unless it had been moved before the page took it
   * away, or it is back after a new read. It takes the focus from what has opened it, not from the control that shows it
   * again; after a new read, the card that had the focus has it again, unless something else took it meanwhile.
   */
  function onDrawn(card: FloatingCard<T>, el: HTMLElement) {
    const opener = page.opener(card.item.id)
    if (!card.offset.value && !card.held) {
      const taken = cards.value.filter((c) => drawn.has(c) && !c.offset.value).map((c) => c.place)
      const measures = measure(card, el, page.anchor(opener))
      card.place = floatingPlace({ ...measures, gap: GAP, taken })
      card.height = measures.card.height
      card.level = levelOf(measures)
      chooseBand(card, measures)
    }
    card.held = false
    drawn.set(card, el)
    const growth = new ResizeObserver(() => keepInside(card, el))
    growth.observe(el)
    growths.set(card, growth)
    const giver = card === focused ? document.body : opener
    if (giver && giver === document.activeElement) el.focus({ preventScroll: true })
    if (card === focused) focused = undefined
  }

  /** attributes and listeners of the component that shows a card */
  function bind(card: FloatingCard<T>) {
    const toFront = () => bringToFront(card)
    const zIndex = cards.value.filter((c) => c.rank <= card.rank).length
    return {
      tabindex: -1,
      // `--card-limit`: the blocks of the card share this height out (.in-view of style.css)
      style: { ...card.place, zIndex, '--card-limit': card.place.maxHeight } as StyleValue,
      offset: card.offset,
      pinned: card.pinned,
      onPin: () => {
        card.pinned = !card.pinned
      },
      // no attribute on the card of a page without a fold
      folded: card.folded || undefined,
      short: card.short || undefined,
      onFold: () => {
        card.folded = !card.folded
        // its next height counts as a growth: the room may have changed while the card was folded
        card.height = 0
      },
      onClose: () => close(card),
      onFocusin: toFront,
      onMousedown: toFront,
      onVnodeMounted: (node: VNode) => onDrawn(card, node.el as HTMLElement),
      onVnodeBeforeUnmount: () => {
        drawn.delete(card)
        growths.get(card)!.disconnect()
        growths.delete(card)
      },
    }
  }

  /** element drawn for this card, undefined while the page does not draw it */
  const elementOf = (card: FloatingCard<T>) => drawn.get(card)
  /** the drawn cards, whatever component draws them */
  const elements = () => [...drawn.values()]

  /**
   * Escape closes the front card, or what the page closes instead, unless a window is open over the page, even without
   * the focus, a menu above the page has the focus, or the page is out of the document (another tab). A search
   * field that holds a text goes first: the key empties it, and nothing closes. What listens after the page, the
   * window that holds it included, does not hear the key that has been used.
   */
  function onEscape(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !page.origin().isConnected) return
    if (openWindows().some((box) => !box.contains(page.origin()))) return
    // the window that the key has just closed may be gone from the page, not from the parents of the target; a card can
    // have the look of what floats: it is not above the page like a menu
    const above = floatingAround(e.target)
    if (above && !above.contains(page.origin()) && !elements().includes(above)) return
    if (emptiesSearch(e) || (page.onEscape ?? closeFront)()) e.stopPropagation()
  }

  const isOutside = ({ target }: MouseEvent) =>
    !(target as Element).closest(page.keep) && !elements().some((el) => el.contains(target as Element))
  /**
   * Click outside the cards: a control that has been clicked keeps the focus. The press counts as much as the click: a
   * text selected in a card can end outside.
   */
  let pressedOutside = false
  function onPress(e: MouseEvent) {
    pressedOutside = isOutside(e)
  }
  function onPageClick(e: MouseEvent) {
    const last = lastUnpinned()
    if (!drawn.size || !last || !pressedOutside || !isOutside(e)) return
    if (document.activeElement === document.body) close(last)
    closeUnpinned()
  }
  /** the window that holds the page hears the key before it closes itself; without a window, the document */
  let keys: Element | Document
  onMounted(() => {
    keys = page.origin().closest('[aria-modal]') ?? document
    keys.addEventListener('keydown', onEscape as EventListener)
    document.addEventListener('mousedown', onPress)
    document.addEventListener('click', onPageClick)
  })
  onBeforeUnmount(() => {
    keys.removeEventListener('keydown', onEscape as EventListener)
    document.removeEventListener('mousedown', onPress)
    document.removeEventListener('click', onPageClick)
  })

  return { cards, front, open, close, closeFront, closeUnpinned, hold, refresh, follow, bind, elementOf }
}
