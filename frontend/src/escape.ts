/** What Escape may have to close first, and the parts of a sheet that it closes together */
import { inject, onActivated, onBeforeUnmount, onDeactivated, onMounted, provide, type InjectionKey } from 'vue'

/** the open windows, with or without the focus: nothing under them closes */
export const openWindows = () => [...document.querySelectorAll('[aria-modal]')]

/**
 * The window or the floating element that holds the target of the key. A toast floats too, but it has no use for
 * Escape: it does not count
 */
export const floatingAround = (target: EventTarget | null) =>
  (target as Element).closest<HTMLElement>('[aria-modal], .floats:not(.toast)')

/** the target of the key is a search field that holds a text: Escape empties it, and nothing else uses the key */
export const inFilledSearch = (target: EventTarget | null) =>
  !!(target as Element).closest<HTMLInputElement>('input[type="search"]')?.value

/**
 * Escape in a search field that holds a text empties it, whatever the browser does with the key: its own action is
 * prevented. Tells whether it was such a field
 */
export function emptiesSearch(e: KeyboardEvent): boolean {
  if (!inFilledSearch(e.target)) return false
  const field = e.target as HTMLInputElement
  field.value = ''
  field.dispatchEvent(new Event('input', { bubbles: true }))
  e.preventDefault()
  return true
}

/**
 * Escape on a tab of the application, kept alive behind the others: `close` is called when nothing else has a use for
 * the key: neither a card, a menu nor a window that has just closed (it stops the event, or prevents its default
 * action), nor a menu that has the focus, nor a window still open, nor a search field that holds a text, which it
 * empties. Listened to on the window, after everything that listens to the page.
 */
export function useTabEscape(close: () => void) {
  function onEscape(e: KeyboardEvent) {
    if (e.key !== 'Escape' || e.defaultPrevented || openWindows().length || floatingAround(e.target)) return
    if (!emptiesSearch(e)) close()
  }
  const listen = () => window.addEventListener('keydown', onEscape)
  const ignore = () => window.removeEventListener('keydown', onEscape)
  onMounted(listen)
  onActivated(listen)
  onDeactivated(ignore)
  onBeforeUnmount(ignore)
}

/** part of a sheet that Escape can close, beside its floating cards */
interface SheetPart {
  isOpen: () => boolean
  close: () => void
}
const SHEET_PARTS: InjectionKey<Set<SheetPart>> = Symbol('sheetParts')

/** called by a sheet: gives the parts of its descendants that are open when it is asked */
export function provideSheetParts(): () => SheetPart[] {
  const parts = new Set<SheetPart>()
  provide(SHEET_PARTS, parts)
  return () => [...parts].filter((part) => part.isOpen())
}
/** called by a component of a sheet: the sheet closes this part with all that is open in it */
export function useSheetPart(part: SheetPart) {
  const parts = inject(SHEET_PARTS, () => new Set<SheetPart>(), true)
  parts.add(part)
  onBeforeUnmount(() => parts.delete(part))
}
