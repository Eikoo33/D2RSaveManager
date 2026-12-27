import { shallowRef } from 'vue'
import { overlaySearch } from './overlaySearch'
import { shortcutState, type ShortcutState } from './overlayShortcut'

/** Key of the list of the copies: Up, Down, then Enter. The list never has the keyboard, the panel sends it */
export interface CopyKey {
  type: 'previousCopy' | 'nextCopy' | 'chooseCopy'
}

/** What the window of the overlay tells its page: a closed list. Only an address changes the view, never an order. */
export type ShellOrder =
  /** the shortcut that works, at each change and in answer to `askShortcut` */
  | ({ type: 'shortcut' } & ShortcutState)
  /** to the panel: no card shows this item any more (its key), neither the one of the whole row nor one of a copy */
  | { type: 'cardClosed'; itemId: string }
  /** to the panel: this list of copies (`copiesId`) has closed, or another one has taken its place */
  | { type: 'copiesClosed'; itemId: string }
  /** to the list of the copies: a key typed in the panel */
  | CopyKey
  /** to the band and to the cards: at each opening and at each fold, and in answer to `askPanel` */
  | { type: 'panel'; open: boolean }

/** whether the panel is open, for the band and the cards; null as long as the window has told nothing */
export const panelOpen = shallowRef<boolean | null>(null)

/** open list of copies (`copiesId`), null without a list. The panel sets it when it asks for the list */
export const openCopiesList = shallowRef<string | null>(null)

/** last key given to the list of the copies: a new object for each one, even for the same key twice */
export const copyKey = shallowRef<CopyKey | null>(null)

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
    case 'previousCopy':
    case 'nextCopy':
    case 'chooseCopy':
      copyKey.value = order
      break
    case 'panel':
      panelOpen.value = order.open
  }
}
