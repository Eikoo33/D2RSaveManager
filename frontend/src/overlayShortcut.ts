import { shallowRef } from 'vue'

/**
 * Shortcut that opens and folds the overlay (setting `overlayShortcut`), written from the keys that the user presses:
 * `Ctrl+Alt+F5`. The backend accepts this text only: the modifiers in this order, then one key.
 */

/** what the overlay last told about its shortcut, in the form of the setting; null as long as it has told nothing */
export const shortcutState = shallowRef<ShortcutState | null>(null)
export interface ShortcutState {
  /** shortcut that opens the overlay now, null when none does */
  listened: string | null
  /** shortcut of the settings that Windows refused, null when it refused none */
  refused: string | null
}

/** shortcut of a user who has not chosen one */
export const DEFAULT_SHORTCUT = 'Ctrl+Space'

const KEYS = /^([A-Z]|\d|F[1-9]|F1[0-2]|Space|Tab)$/
/** Windows takes Alt with these keys: it changes the window, or closes it */
const TAKEN_WITH_ALT = ['Tab', 'F4']

/**
 * Name of a key, the one that Windows will listen to. `keyCode` is the virtual key of Windows: for a letter or a digit,
 * the code of the character marked on the key, whatever the keyboard. `code` is the place of the key on an American
 * keyboard: it only names the keys that are the same everywhere.
 */
function nameOf(e: KeyboardEvent) {
  const marked = String.fromCharCode(e.keyCode)
  return /[A-Z\d]/.test(marked) ? marked : e.code
}

/** a key that only counts with another one: the combination is not complete */
export const isModifier = (e: KeyboardEvent) => /^(Control|Alt|Shift|Meta)/.test(e.code)

/**
 * Text of the combination pressed, null when the overlay does not take it. Shift alone with a key is refused: a global
 * shortcut `Shift+A` would take the capital A from every program.
 */
export function shortcutOf(e: KeyboardEvent): string | null {
  const key = nameOf(e)
  if (!KEYS.test(key) || e.metaKey || !(e.ctrlKey || e.altKey)) return null
  if (e.altKey && TAKEN_WITH_ALT.includes(key)) return null
  return [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', key].filter(Boolean).join('+')
}
