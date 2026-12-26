import { overlaySearch } from './overlaySearch'
import { shortcutState, type ShortcutState } from './overlayShortcut'

/** What the window of the overlay tells its page: a closed list. Only an address changes the view, never an order. */
export type ShellOrder =
  /** the shortcut that works, at each change and in answer to `askShortcut` */
  | ({ type: 'shortcut' } & ShortcutState)
  /** to the panel: a card has closed, or has taken another item. `itemId` is the key of the item that it showed */
  | { type: 'cardClosed'; itemId: string }

/** does what an order asks. One out of the list does nothing: the shell may be newer than the page */
export function receiveOrder(order: ShellOrder) {
  switch (order.type) {
    case 'shortcut':
      shortcutState.value = order
      break
    case 'cardClosed':
      if (overlaySearch.selected === order.itemId) overlaySearch.selected = null
  }
}
