import { onActivated, onBeforeUnmount, onDeactivated, onMounted, watch, type Ref } from 'vue'
import type { FloatingCard } from './floatingCards'

/** time before a card closes once it is left, in ms */
const DELAY = 2000

/** what the closing of the cards needs from their page */
export interface AutoClosePage<T> {
  /** element of the page that holds the items and the cards */
  root: () => Element
  cards: Ref<FloatingCard<T>[]>
  /** element drawn for a card, undefined while it is not drawn */
  elementOf: (card: FloatingCard<T>) => HTMLElement | undefined
  /** the card has been left for long enough */
  close: (card: FloatingCard<T>) => void
}

/**
 * Closes by itself each card of a page, 2 seconds after it is left. A card is held while it is pinned, while the
 * pointer is on its item (any element with its `data-item-id`) or on the card, and while the keyboard focus is on one
 * of them. A card held again in time stays, and the 2 seconds start again at the next leave. Nothing is counted while
 * the page is taken away by another tab: the 2 seconds start again when it comes back.
 */
export function useCardAutoClose<T extends { id: string }>(page: AutoClosePage<T>) {
  /** element under the pointer, null out of the page */
  let pointed: Element | null = null
  /** another tab has taken the page away */
  let away = false
  /** closings to come, by card */
  const timers = new Map<FloatingCard<T>, number>()

  /** this element is in the card, or in its item */
  const holds = (el: Element | null, card: FloatingCard<T>) =>
    page.elementOf(card)?.contains(el) || el?.closest<HTMLElement>('[data-item-id]')?.dataset.itemId === card.item.id
  /** the item or the card has the focus of the keyboard; the one that a click leaves on them does not count */
  const hasFocus = (card: FloatingCard<T>) =>
    document.activeElement!.matches(':focus-visible') && holds(document.activeElement, card)

  function stop(card: FloatingCard<T>) {
    clearTimeout(timers.get(card))
    timers.delete(card)
  }
  const stopAll = () => [...timers.keys()].forEach(stop)

  /** starts the count of the cards just left, stops the one of the cards held again or closed; the others go on */
  function update() {
    if (away) return
    for (const card of timers.keys()) if (!page.cards.value.includes(card)) stop(card)
    for (const card of page.cards.value) {
      if (card.pinned || holds(pointed, card) || hasFocus(card)) stop(card)
      else if (!timers.has(card)) timers.set(card, window.setTimeout(() => page.close(card), DELAY))
    }
  }
  function pointAt(el: Element | null) {
    pointed = el
    update()
  }

  onMounted(() => {
    const root = page.root()
    root.addEventListener('mouseover', ({ target }) => pointAt(target as Element))
    root.addEventListener('mouseleave', () => pointAt(null))
    root.addEventListener('focusin', update)
    root.addEventListener('focusout', update)
  })
  // a card opens, closes, shows another item, or is pinned or no longer pinned
  watch(() => page.cards.value.map((card) => card.pinned), update, { flush: 'post' })
  onActivated(() => {
    away = false
    update()
  })
  onDeactivated(() => {
    away = true
    // it will be on the tabs when the page comes back, and nothing tells it
    pointed = null
    stopAll()
  })
  onBeforeUnmount(stopAll)
}
