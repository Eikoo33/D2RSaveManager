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
  /** what the panel shows: the search, or the settings */
  content: 'panel' as 'panel' | 'settings',
  /** id of the item of the open card, one at a time */
  card: null as string | null,
})

/** does what a message of the page asks */
export function receiveMessage(message: PageMessage) {
  switch (message.type) {
    case 'toggle':
      fakeShell.open = !fakeShell.open
      break
    case 'fold':
      fakeShell.open = false
      break
    case 'openSearch':
    case 'openSettings':
      fakeShell.open = true
      fakeShell.content = message.type === 'openSettings' ? 'settings' : 'panel'
      break
    case 'openCard':
      fakeShell.card = message.itemId
      break
    case 'closeCard':
      fakeShell.card = null
      break
  }
}

/** shows a view alone, with what it needs around it: a card stands beside the open panel */
export function showView(view: OverlayView) {
  fakeShell.open = view.name !== 'band'
  fakeShell.content = view.name === 'settings' ? 'settings' : 'panel'
  fakeShell.card = view.name === 'card' ? view.itemId : null
}
