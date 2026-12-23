import { onMounted } from 'vue'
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
/** items just moved, which the pointer has not left yet */
let moved: ItemSpot[] = []
/**
 * These items have just been moved, or are about to be: none of them opens its card while the pointer stays on it. An
 * item can be given at its former place and at its new one. Replaces the items given before.
 */
export function justMoved(items: ItemSpot[]) {
  moved = items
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
  /** selector of what can be clicked outside the cards without closing them: what opens a card, at least */
  keep: string
  /** id of the item that the page draws at this spot, undefined when there is none; left out by a page without moves */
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
  const cardOf = (id: string): FloatingCard<Shown> | undefined => cards.value.find((c) => c.item.id === id)

  const { cards, front, open, closeUnpinned, refresh, follow, bind } = useFloatingCards<Shown>({
    origin: page.root,
    bar: page.root,
    // only where the item was hovered: the page can draw it elsewhere too
    opener: (id) => [...page.openers(cardOf(id)!.item.source)].find((el) => el.dataset.itemId === id),
    anchor: (opener) => opener?.closest(page.anchor) ?? page.root(),
    keep: page.keep,
  })

  let lastKey = 0
  /**
   * An item is hovered: the only place that decides whether its card opens. Nothing during a drag. A card already open
   * comes to the front, without the focus. A source without an item closes the card that is not pinned. Nothing for an
   * item just moved, which has come under the pointer.
   */
  function hover(source: S) {
    if (itemDrag.item) return
    const item = describe(source, ++lastKey)
    if (!item) return closeUnpinned()
    if (moved.some((spot) => page.idAt?.(spot) === item.id)) return
    const already = cardOf(item.id)
    if (already) bind(already).onMousedown()
    else open(item)
  }

  /**
   * The mouse moves over the page: a moved item that is drawn elsewhere than under the pointer opens its card again at
   * the next hover. The one not drawn yet can still come under the pointer.
   */
  function forgetLeft({ target }: MouseEvent) {
    const pointed = (target as Element).closest<HTMLElement>('[data-item-id]')?.dataset.itemId
    moved = moved.filter((spot) => {
      const id = page.idAt?.(spot)
      return !id || id === pointed
    })
  }
  // on the page only: the mouse over a window above it, such as "Move to…", does not tell that it has left the item
  onMounted(() => page.root().addEventListener('mousemove', forgetLeft as EventListener))

  return {
    cards,
    front,
    hover,
    closeUnpinned,
    /** the items have been read again: each card shows its item as it is now, and closes when the item is gone */
    refresh: () => refresh(({ source, key }) => describe(source, key)),
    follow,
    bind,
  }
}
