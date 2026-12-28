import { shallowRef } from 'vue'
import { applyOverlayOpacity } from './overlayOpacity'
import { overlaySearch } from './overlaySearch'
import { shortcutState, type ShortcutState } from './overlayShortcut'
import { type CardId, isSameCard } from './overlayViews'

/** Key of the list of the copies: Up, Down, then Enter. The panel keeps the keyboard, and sends it */
export interface CopyKey {
  type: 'previousCopy' | 'nextCopy' | 'chooseCopy'
}

/** What the window of the overlay tells its page: a closed list. Only an address changes the view, never an order. */
export type ShellOrder =
  /** the shortcut that works, at each change and in answer to `askShortcut` */
  | ({ type: 'shortcut' } & ShortcutState)
  /** to the panel: no card shows this item any more (its key), whatever its copy; with `with`, this pair has closed */
  | ({ type: 'cardClosed' } & CardId)
  /** to the panel: this list of copies (`copiesId`) has closed, or another one has taken its place */
  | { type: 'copiesClosed'; itemId: string }
  /** to the list of the copies: a key typed in the panel */
  | CopyKey
  /** to the band and to the cards: at each opening and at each fold, and in answer to `askPanel` */
  | { type: 'panel'; open: boolean }
  /** to every window but the panel: the opacity that the settings show, saved or not */
  | { type: 'opacity'; percent: number }

/** whether the panel is open, for the band and the cards; null as long as the window has told nothing */
export const panelOpen = shallowRef<boolean | null>(null)

/** open list of copies (`copiesId`), null without a list. The panel sets it when it asks for the list */
export const openCopiesList = shallowRef<string | null>(null)

/**
 * Card opened by a row with a single copy, pair opened by a row of the view Mules, or reference card opened by the line
 * of an entry: a second click on this row or line closes it. Null once no card shows its item, or once its pair is
 * closed.
 */
export const openedCard = shallowRef<CardId | null>(null)

/** last key given to the list of the copies: a new object for each one, even for the same key twice */
export const copyKey = shallowRef<CopyKey | null>(null)

/** an order without `with` says nothing about the pairs of its item */
const isGone = (card: CardId, closed: CardId) =>
  closed.with ? isSameCard(card, closed) : card.itemId === closed.itemId && !card.with

/** does what an order asks. One out of the list does nothing: the shell may be newer than the page */
export function receiveOrder(order: ShellOrder) {
  switch (order.type) {
    case 'shortcut':
      shortcutState.value = order
      break
    case 'cardClosed':
      if (!order.with && overlaySearch.selected === order.itemId) overlaySearch.selected = null
      if (openedCard.value && isGone(openedCard.value, order)) openedCard.value = null
      break
    case 'copiesClosed':
      if (openCopiesList.value === order.itemId) openCopiesList.value = null
      break
    case 'previousCopy':
    case 'nextCopy':
    case 'chooseCopy':
      copyKey.value = order
      break
    case 'panel':
      panelOpen.value = order.open
      break
    case 'opacity':
      applyOverlayOpacity(order.percent)
  }
}
