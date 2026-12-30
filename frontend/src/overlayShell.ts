import { receiveMessage } from './overlayFakeShell'
import { type CopyKey, receiveOrder, type ShellOrder } from './overlayOrders'
import type { CardId } from './overlayViews'

/**
 * Bridge between a page of the overlay and its window (the native shell, `d2r-overlay.exe`). It is the only module that
 * talks to the shell. In an ordinary browser, there is no shell: overlayFakeShell.ts stands in for it.
 */

/** what the page asks its window: a closed list, posted as JSON text */
export type PageMessage =
  /** opens the panel, or folds it when it is open */
  | { type: 'toggle' }
  | { type: 'fold' }
  /** Escape in any view: the window closes the list of the copies when it is open, otherwise it folds the overlay */
  | { type: 'escape' }
  | { type: 'openSearch' }
  | { type: 'openSettings' }
  /** with `copy`, the card of this copy (`ItemRecord.id`); without it, a reference card */
  | ({ type: 'openCard' } & CardId)
  /** sent by the panel: opens a list of copies (`itemId` is a `copiesId`), or closes it when it shows already */
  | { type: 'openCopies'; itemId: string }
  /** sent by the panel or by the list itself */
  | { type: 'closeCopies' }
  /** sent by the panel, which has the keyboard, while the list is open: the window gives it to the list as it is */
  | CopyKey
  /** the five below are sent by a card, for itself: the window knows which card sends them */
  | { type: 'closeCard' }
  /** the pin of the card changes with its address, never by the page itself */
  | { type: 'pinCard' }
  | { type: 'unpinCard' }
  /** starts a move of the card (overlayMove.ts) */
  | { type: 'grabCard' }
  /** distance of the pointer from the point where the card was grabbed, in whole logical pixels */
  | { type: 'moveCard'; x: number; y: number }
  /** sent by the band and by the cards, when the page opens: the window answers with the order `panel` */
  | { type: 'askPanel' }
  /** the four below are sent by the panel. The first one closes the cards that are not pinned */
  | { type: 'closeCards' }
  /** the window answers with the order `shortcut` */
  | { type: 'askShortcut' }
  /** a setting of the overlay has just been saved: the window reads them again at once */
  | { type: 'settingsSaved' }
  /** sent by the settings: the opacity that they show, saved or not. The window gives it to the others at once */
  | { type: 'opacity'; percent: number }
  /** stops the overlay */
  | { type: 'quit' }
  /** height of the surface shown, in logical pixels: the window takes it (overlayHeight.ts) */
  | { type: 'contentHeight'; height: number }

declare global {
  interface Window {
    /** given by `wry` to the pages of its windows, missing in an ordinary browser */
    ipc?: { postMessage(message: string): void }
    /** entry point of the shell, which runs `window.overlayShell.receive({ "type": "shortcut", … })` in the page */
    overlayShell?: { receive(order: ShellOrder): void }
  }
}

/** true in a window of the overlay, false in an ordinary browser */
export const hasNativeShell = () => window.ipc !== undefined

/** `sender`: the card that sends a message for itself, for the fake shell alone: one page has all its cards */
export function sendToShell(message: PageMessage, sender?: CardId) {
  if (window.ipc) window.ipc.postMessage(JSON.stringify(message))
  else receiveMessage(message, sender)
}

/** opens the entry point of the shell, which gives its orders there. Returns the function that closes it */
export function followShell(): () => void {
  window.overlayShell = { receive: receiveOrder }
  return () => delete window.overlayShell
}
