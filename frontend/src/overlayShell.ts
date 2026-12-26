import { receiveMessage } from './overlayFakeShell'
import { shortcutState, type ShortcutState } from './overlayShortcut'

/**
 * Bridge between a page of the overlay and its window (the native shell, `d2r-overlay.exe`). It is the only module that
 * talks to the shell. In an ordinary browser, there is no shell: overlayFakeShell.ts stands in for it.
 */

/** what the page asks its window: a closed list, posted as JSON text */
export type PageMessage =
  /** opens the panel, or folds it when it is open */
  | { type: 'toggle' }
  | { type: 'fold' }
  | { type: 'openSearch' }
  | { type: 'openSettings' }
  | { type: 'openCard'; itemId: string }
  /** the five below are sent by a card, for itself: the window knows which card sends them */
  | { type: 'closeCard' }
  /** the pin of the card changes with its address, never by the page itself */
  | { type: 'pinCard' }
  | { type: 'unpinCard' }
  /** starts a move of the card (overlayMove.ts) */
  | { type: 'grabCard' }
  /** distance of the pointer from the point where the card was grabbed, in whole logical pixels */
  | { type: 'moveCard'; x: number; y: number }
  /** the four below are sent by the panel. The first one closes the cards that are not pinned */
  | { type: 'closeCards' }
  /** the window answers with the order `shortcut` */
  | { type: 'askShortcut' }
  /** a setting of the overlay has just been saved: the window reads them again at once */
  | { type: 'settingsSaved' }
  /** stops the overlay */
  | { type: 'quit' }
  /** height of the surface shown, in logical pixels: the window takes it (overlayHeight.ts) */
  | { type: 'contentHeight'; height: number }

/** what the window tells its page: the shortcut that works, at each change and in answer to `askShortcut` */
export type ShellOrder = { type: 'shortcut' } & ShortcutState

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

/** `sender`: item of the card that sends a message for itself, for the fake shell alone: one page has all its cards */
export function sendToShell(message: PageMessage, sender?: string) {
  if (window.ipc) window.ipc.postMessage(JSON.stringify(message))
  else receiveMessage(message, sender)
}

/** opens the entry point of the shell, which tells the shortcut that works. Returns the function that closes it */
export function followShell(): () => void {
  window.overlayShell = {
    receive(order) {
      if (order.type === 'shortcut') shortcutState.value = order
    },
  }
  return () => delete window.overlayShell
}
