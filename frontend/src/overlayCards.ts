import { openCopiesList, openedCard } from './overlayOrders'
import { sendToShell } from './overlayShell'
import type { CardId } from './overlayViews'

/** What the views of the panel of the overlay ask its window about the cards and the list of the copies. */

export function closeCopiesList() {
  if (openCopiesList.value === null) return
  sendToShell({ type: 'closeCopies' })
  // at once, not when the window says it: the keys are for the panel again
  openCopiesList.value = null
}

/** opens a card, which takes the place of the last one that is not pinned, and closes the list of the copies */
export function openCard(card: CardId) {
  closeCopiesList()
  openedCard.value = card
  sendToShell({ type: 'openCard', ...card })
}

export function closeOpenedCard() {
  openedCard.value = null
  sendToShell({ type: 'closeCards' })
}

/** a row with a single copy, or the line of a reference card, has opened this card: a second click on it closes it */
export const isOpened = ({ itemId, copy }: CardId) =>
  openedCard.value?.itemId === itemId && openedCard.value.copy === copy
