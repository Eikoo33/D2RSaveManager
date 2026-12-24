import { reactive } from 'vue'
import type { PageMessage } from './overlayShell'
import type { OverlayView } from './overlayViews'

/**
 * Stand-in for the windows of the overlay in an ordinary browser: one page shows every view (OverlayStage), and this
 * module opens and closes them as the native shell does.
 */
export const fakeShell = reactive({
  /** false: only the band shows */
  open: false,
  /** what the panel shows: the search, or the settings. Folded, it keeps the last one for the next opening */
  content: 'panel' as 'panel' | 'settings',
  /** id of the item of the open card, one at a time */
  card: null as string | null,
})

function fold() {
  fakeShell.open = false
  fakeShell.card = null
}

/** shows a view alone, with what it needs around it: a card stands beside the open panel */
export function showView(view: OverlayView) {
  if (view.name === 'band') return fold()
  fakeShell.open = true
  fakeShell.content = view.name === 'settings' ? 'settings' : 'panel'
  fakeShell.card = view.name === 'card' ? view.itemId : null
}

/**
 * Does what a message of the page asks, by the rules of the native shell: folded, only `toggle` does something; folding
 * closes the card, and the next opening shows the last view again, the search or the settings.
 */
export function receiveMessage(message: PageMessage) {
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
      fakeShell.card = message.itemId
      break
    case 'closeCard':
      fakeShell.card = null
      break
  }
}
