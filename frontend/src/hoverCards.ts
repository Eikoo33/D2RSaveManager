import { computed, onMounted, shallowRef } from 'vue'
import { useCardAutoClose } from './cardAutoClose'
import { useFloatingCards, type FloatingCard } from './floatingCards'
import { itemDrag } from './itemDrag'

/** item of a card, as the page describes it */
export interface HoveredItem<S> {
  /** its API id */
  id: string
  /** where it was hovered: the page finds it again there, after a new read and among its elements */
  source: S
}

/** where an item is, and its content: they tell an item that has just been moved, whose id can change with its place */
export interface ItemSpot {
  ownerId: string
  location: string
  x: number
  y: number
  contentHash: string
}
/** item just moved: the place it leaves, and the one where it arrives, known once the move is done */
export interface MovedItem {
  from?: ItemSpot
  to?: ItemSpot
}
/** items just moved; `reached`: the pointer has been on the item since its arrival */
let moved: (MovedItem & { reached?: boolean })[] = []
/**
 * These items have just been moved, or are about to be: the first time the pointer is on one of them, it opens no card.
 * Replaces the items given before.
 */
export function justMoved(items: MovedItem[]) {
  moved = items.map((item) => ({ ...item }))
}

/** what the cards of the hovered items need from their page */
export interface HoverPage<S, T extends HoveredItem<S>> {
  /** positioned element of the page: it places the cards, which never open above its top */
  root: () => Element
  /** the item of this source, as it is now; undefined when there is none */
  describe: (source: S) => T | undefined
  /** elements that the page draws where this source was hovered: the one with the id of the item opens its card */
  openers: (source: S) => Iterable<HTMLElement>
  /** selector of the element beside which the card opens: the one that opens it, or one around it */
  anchor: string
  /** window above which the card of this source opens, without ever covering it; none: beside its anchor */
  above?: (source: S) => Element | undefined
  /** selector of what can be clicked outside the cards without closing them: what opens a card, at least */
  keep: string
  /** id of the item read at this spot, undefined when there is none; left out by a page without moves */
  idAt?: (spot: ItemSpot) => string | undefined
}

/**
 * Floating cards of the hovered items of a page, over `useFloatingCards`. The page calls `hover` with the source of the
 * item, and `refresh` when its items have been read again. It draws `cards` with `v-for`, keyed by `card.item.key`.
 */
export function useHoverCards<S, T extends HoveredItem<S>>(page: HoverPage<S, T>) {
  /** `key`: number of the card, since another reading can give the id of its item to another item */
  type Shown = T & { key: number }
  const describe = (source: S, key: number): Shown | undefined => {
    const item = page.describe(source)
    return item && { ...item, key }
  }
  const readAgain = ({ source, key }: Shown) => describe(source, key)
  const cardOf = (id: string): FloatingCard<Shown> | undefined => cards.value.find((c) => c.item.id === id)

  const { cards, front, open, closeUnpinned, refresh, follow, bind, elementOf } = useFloatingCards<Shown>({
    origin: page.root,
    bar: page.root,
    // only where the item was hovered: the page can draw it elsewhere too
    opener: (id) => [...page.openers(cardOf(id)!.item.source)].find((el) => el.dataset.itemId === id),
    anchor: (opener) => opener?.closest(page.anchor) ?? page.root(),
    above: (id) => page.above?.(cardOf(id)!.item.source),
    keep: page.keep,
  })

  /** item whose card closed by itself: it stays the one shown */
  const left = shallowRef<Shown>()
  useCardAutoClose({
    root: page.root,
    cards,
    elementOf,
    close: (card) => {
      if (card === front.value) left.value = card.item
      cards.value = cards.value.filter((c) => c !== card)
    },
  })

  /** the user takes this open card: it comes to the front, without the focus, and its item is the one shown */
  function take(card: FloatingCard<Shown>) {
    left.value = undefined
    bind(card).onMousedown()
  }

  const idAt = (spot?: ItemSpot) => spot && page.idAt?.(spot)
  /**
   * The pointer is on this item, or on none. A moved item is forgotten, and opens its card at the next hover, once the
   * pointer has been on it then has left it, or is on another item. Nothing counts before its arrival: every panel has
   * read it away from its former place, and one at its new place, in any order.
   */
  function pointAt(pointed?: string) {
    moved = moved.filter((item) => {
      if (idAt(item.from)) return true
      // if it goes back there later, it is no longer a moved item
      item.from = undefined
      const id = idAt(item.to)
      if (!id) return true
      if (id !== pointed) return !pointed && !item.reached
      item.reached = true
      return true
    })
  }

  let lastKey = 0
  /**
   * An item is hovered: the only place that decides whether its card opens. Nothing during a drag. A card already open
   * comes to the front, without the focus. A source without an item closes the card that is not pinned. Nothing for an
   * item just moved, until the pointer has left it.
   */
  function hover(source: S) {
    if (itemDrag.item) return
    const item = describe(source, ++lastKey)
    if (!item) return closeUnpinned()
    pointAt(item.id)
    if (moved.some(({ from, to }) => [idAt(from), idAt(to)].includes(item.id))) return
    const already = cardOf(item.id)
    if (already) return take(already)
    left.value = undefined
    open(item)
  }

  // on the page only: the mouse over a window above it, such as "Move to…", does not tell that it has left the item
  onMounted(() =>
    page.root().addEventListener('mousemove', ({ target }) =>
      pointAt((target as Element).closest<HTMLElement>('[data-item-id]')?.dataset.itemId),
    ),
  )

  return {
    cards,
    /** id of the item to mark: the one of the card in front, or the last one whose card closed by itself */
    shownId: computed(() => (left.value ?? front.value?.item)?.id),
    hover,
    closeUnpinned,
    /** the items have been read again: each card shows its item as it is now, and closes when the item is gone */
    refresh() {
      refresh(readAgain)
      left.value = left.value && readAgain(left.value)
    },
    follow,
    bind: (card: FloatingCard<Shown>) => ({
      ...bind(card),
      onFocusin: () => take(card),
      onMousedown: () => take(card),
    }),
  }
}
