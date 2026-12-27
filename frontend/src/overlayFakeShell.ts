import { reactive } from 'vue'
import { config } from './config'
import { openCopiesList, receiveOrder } from './overlayOrders'
import type { PageMessage } from './overlayShell'
import type { CardId, OverlayView } from './overlayViews'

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
  /** open cards, the oldest one first: at most one per item without a copy, and one per copy */
  cards: [] as (CardId & { pinned: boolean })[],
  /** open list of copies, by the id that its message gave; null without a list */
  copies: null as string | null,
})

type Card = (typeof fakeShell.cards)[number]

/** changes the open cards, and tells the panel each item that none of them shows any more, whole or by a copy */
function setCards(cards: Card[]) {
  const before = fakeShell.cards
  fakeShell.cards = cards
  for (const { itemId } of before) {
    if (!cards.some((c) => c.itemId === itemId)) receiveOrder({ type: 'cardClosed', itemId })
  }
}
const closeCards = (isClosed: (card: Card) => boolean) => setCards(fakeShell.cards.filter((c) => !isClosed(c)))
const isUnpinned = (card: Card) => !card.pinned
/** closes the list of the copies, and tells it to the panel */
function closeCopies() {
  if (fakeShell.copies === null) return
  receiveOrder({ type: 'copiesClosed', itemId: fakeShell.copies })
  fakeShell.copies = null
}
function tellPanel() {
  receiveOrder({ type: 'panel', open: fakeShell.open })
}
function setOpen(open: boolean) {
  fakeShell.open = open
  tellPanel()
}
function fold() {
  setOpen(false)
  closeCopies()
  closeCards(isUnpinned)
}

const isCard = (id?: CardId) => (card: Card) => card.itemId === id?.itemId && card.copy === id.copy

/** a new card replaces the last one that is not pinned. The one of the same item and copy is already there */
function openCard({ itemId, copy }: CardId) {
  if (fakeShell.cards.some(isCard({ itemId, copy }))) return
  const replaced = fakeShell.cards.filter(isUnpinned).at(-1)
  setCards([...fakeShell.cards.filter((c) => c !== replaced), { itemId, copy, pinned: false }])
}

/** one list at most: another item takes its place, the same one closes it */
function toggleCopies(itemId: string) {
  const isOpen = fakeShell.copies === itemId
  closeCopies()
  if (!isOpen) fakeShell.copies = itemId
}

/** shows a view alone, with what it needs around it: a card and a list of copies stand beside the open panel */
export function showView(view: OverlayView) {
  fakeShell.stopped = false
  setOpen(view.name !== 'band')
  fakeShell.cards = view.name === 'card' ? [{ itemId: view.itemId, copy: view.copy, pinned: view.pinned }] : []
  // no click has opened this list: the panel is told here
  openCopiesList.value = fakeShell.copies = view.name === 'copies' ? view.itemId : null
  if (fakeShell.open) fakeShell.content = view.name === 'settings' ? 'settings' : 'panel'
}

/**
 * Does what a message of the page asks, by the rules of the native shell: folded, only `toggle` does something,
 * `askPanel` gets its answer, and a list of copies asked for is told closed; folding closes the list of the copies and
 * the cards not pinned, and the next opening shows the last view again, the search or the settings. `sender` is the
 * card that sends the message: what a card asks for itself does nothing without it.
 */
export function receiveMessage(message: PageMessage, sender?: CardId) {
  if (message.type === 'askPanel') return tellPanel()
  if (!fakeShell.open) {
    if (message.type === 'toggle') setOpen(true)
    // the panel has marked this list as open before it asked
    if (message.type === 'openCopies') receiveOrder({ type: 'copiesClosed', itemId: message.itemId })
    return
  }
  switch (message.type) {
    case 'toggle':
    case 'fold':
      return fold()
    case 'escape':
      return fakeShell.copies === null ? fold() : closeCopies()
    case 'openSearch':
      fakeShell.content = 'panel'
      break
    case 'openSettings':
      fakeShell.content = 'settings'
      break
    case 'openCard':
      return openCard(message)
    case 'openCopies':
      return toggleCopies(message.itemId)
    case 'closeCopies':
      return closeCopies()
    case 'previousCopy':
    case 'nextCopy':
    case 'chooseCopy':
      return receiveOrder(message)
    case 'closeCards':
      return closeCards(isUnpinned)
    case 'askShortcut':
    case 'settingsSaved':
      // it takes the shortcut of the settings at once, whatever Windows would say; the view asks once it has read them
      receiveOrder({ type: 'shortcut', listened: config.settings!.overlayShortcut, refused: null })
      break
    case 'quit':
      Object.assign(fakeShell, { stopped: true, open: false, cards: [], copies: null })
      break
    case 'closeCard':
      closeCards(isCard(sender))
      break
    case 'pinCard':
    case 'unpinCard':
      for (const card of fakeShell.cards.filter(isCard(sender))) card.pinned = message.type === 'pinCard'
  }
}
