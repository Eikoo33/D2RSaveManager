import { shallowRef } from 'vue'
import { overlaySearch } from './overlaySearch'
import { shortcutState, type ShortcutState } from './overlayShortcut'

/** What the window of the overlay tells its page: a closed list. Only an address changes the view, never an order. */
export type ShellOrder =
  /** the shortcut that works, at each change and in answer to `askShortcut` */
  | ({ type: 'shortcut' } & ShortcutState)
  /** to the panel: no card shows this item any more (its key), neither the one of the whole row nor one of a copy */
  | { type: 'cardClosed'; itemId: string }
  /** to the panel: the list of the copies of this item has closed, or has taken another item */
  | { type: 'copiesClosed'; itemId: string }
  /** to the band and to the cards: at each opening and at each fold, and in answer to `askPanel` */
  | { type: 'panel'; open: boolean }

/** whether the panel is open, for the band and the cards; null as long as the window has told nothing */
export const panelOpen = shallowRef<boolean | null>(null)

/** key of the item whose list of copies is open, null without a list. The panel sets it when it asks for the list */
export const openCopiesList = shallowRef<string | null>(null)

/** does what an order asks. One out of the list does nothing: the shell may be newer than the page */
export function receiveOrder(order: ShellOrder) {
  switch (order.type) {
    case 'shortcut':
      shortcutState.value = order
      break
    case 'cardClosed':
      if (overlaySearch.selected === order.itemId) overlaySearch.selected = null
      break
    case 'copiesClosed':
      if (openCopiesList.value === order.itemId) openCopiesList.value = null
      break
    case 'panel':
      panelOpen.value = order.open
  }
}
