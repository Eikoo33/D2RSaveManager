import { reactive } from 'vue'
import { config } from './config'
import type { PageMessage } from './overlayShell'
import { shortcutState } from './overlayShortcut'
import type { OverlayView } from './overlayViews'

/**
 * Stand-in for the windows of the overlay in an ordinary browser: one page shows every view (OverlayStage), and this
 * module opens and closes them as the native shell does. The windows have no place here: a card cannot be moved, and
 * the number of cards has no limit.
 */
export const fakeShell = reactive({
  /** true: no window is left, until the page is loaded again or its address changes */
  stopped: false,
  /** false: only the band and the pinned cards show */
  open: false,
  /** what the panel shows: the search, or the settings. Folded, it keeps the last one for the next opening */
  content: 'panel' as 'panel' | 'settings',
  /** open cards, the oldest one first: at most one per item */
  cards: [] as { itemId: string; pinned: boolean }[],
})

function closeCards() {
  fakeShell.cards = fakeShell.cards.filter((c) => c.pinned)
}
function fold() {
  fakeShell.open = false
  closeCards()
}

/** a new item replaces the last card that is not pinned; its card is already there when it is open */
function openCard(itemId: string) {
  if (fakeShell.cards.some((c) => c.itemId === itemId)) return
  const replaced = fakeShell.cards.filter((c) => !c.pinned).at(-1)
  fakeShell.cards = [...fakeShell.cards.filter((c) => c !== replaced), { itemId, pinned: false }]
}

/** shows a view alone, with what it needs around it: a card stands beside the open panel */
export function showView(view: OverlayView) {
  fakeShell.stopped = false
  fakeShell.open = view.name !== 'band'
  fakeShell.cards = view.name === 'card' ? [{ itemId: view.itemId, pinned: view.pinned }] : []
  if (fakeShell.open) fakeShell.content = view.name === 'settings' ? 'settings' : 'panel'
}

/**
 * Does what a message of the page asks, by the rules of the native shell: folded, only `toggle` does something; folding
 * closes the cards not pinned, and the next opening shows the last view again, the search or the settings. `sender` is
 * the item of the card that sends the message: what a card asks for itself does nothing without it.
 */
export function receiveMessage(message: PageMessage, sender?: string) {
  if (!fakeShell.open) {
    fakeShell.open = message.type === 'toggle'
    return
  }
  switch (message.type) {
    case 'toggle':
    case 'fold':
      return fold()
    case 'openSearch':
      fakeShell.content = 'panel'
      break
    case 'openSettings':
      fakeShell.content = 'settings'
      break
    case 'openCard':
      return openCard(message.itemId)
    case 'closeCards':
      return closeCards()
    case 'askShortcut':
    case 'settingsSaved':
      // it takes the shortcut of the settings at once, whatever Windows would say; the view asks once it has read them
      shortcutState.value = { listened: config.settings!.overlayShortcut, refused: null }
      break
    case 'quit':
      Object.assign(fakeShell, { stopped: true, open: false, cards: [] })
      break
    case 'closeCard':
      fakeShell.cards = fakeShell.cards.filter((c) => c.itemId !== sender)
      break
    case 'pinCard':
    case 'unpinCard':
      for (const card of fakeShell.cards) if (card.itemId === sender) card.pinned = message.type === 'pinCard'
  }
}
