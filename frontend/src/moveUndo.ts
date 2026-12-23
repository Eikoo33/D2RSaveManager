import { watch } from 'vue'
import { t } from './i18n'
import { closeToast, store, toast } from './store'

/** how long the message of a move that can be undone stays */
const OFFER_MS = 10_000

/** id of the message that offers the undo of the last move, 0 when no move can be undone */
let offered = 0

/** the last move can no longer be undone: the message that offers it goes, and its button does nothing */
export function withdrawUndo(): void {
  closeToast(offered)
  offered = 0
}

/**
 * Says that an item has moved, with the button that undoes this move: `undo` runs once. Only the last move can be
 * undone, until its message ends or until the next message. The button checks it too: it can still be clicked while
 * its message fades.
 */
export function offerUndo(text: string, undo: () => void): void {
  const id = toast(text, 'ok', OFFER_MS, {
    label: t('itemMove.undo'),
    run: () => {
      if (offered !== id) return
      offered = 0
      undo()
    },
  })
  offered = id
  setTimeout(() => {
    if (offered === id) withdrawUndo()
  }, OFFER_MS)
}

// any newer message replaces the offer
watch(
  () => store.toasts.at(-1)?.id ?? 0,
  (last) => {
    if (last > offered) withdrawUndo()
  },
  { flush: 'sync' },
)
