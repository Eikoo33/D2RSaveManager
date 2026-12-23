import { useFloatingCards, type FloatingCard } from './floatingCards'
import { itemDrag } from './itemDrag'

/** item of a card, as the page describes it */
export interface HoveredItem<S> {
  /** its API id */
  id: string
  /** where it was hovered: the page finds it again there, after a new read and among its elements */
  source: S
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
   * comes to the front, without the focus. A source without an item closes the card that is not pinned.
   */
  function hover(source: S) {
    if (itemDrag.item) return
    const item = describe(source, ++lastKey)
    if (!item) return closeUnpinned()
    const already = cardOf(item.id)
    if (already) bind(already).onMousedown()
    else open(item)
  }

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
