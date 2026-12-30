import { onBeforeUnmount, ref, type Ref } from 'vue'
import { floatingAround, openWindows } from './escape'

/**
 * Home-made drop-down list, shared by SizeSelect, ExportMenu, FavouriteButtons, MoveSelectionBar, OverlayCardActions
 * and CollectionProgressChart; `root` is the template reference of the element that holds the button and the list. `show()`
 * opens it, `close()` closes it, and so do a press elsewhere in the page and Escape. The page is listened to only while
 * the list is open; a component that goes away open stops listening to it.
 */
export function useDropdown(root: Ref<HTMLElement | null>) {
  const open = ref(false)

  function onOutside(e: MouseEvent) {
    if (!root.value!.contains(e.target as Node)) close()
  }
  /**
   * Escape while the list does not have the focus: heard before everything else (capture), it closes the list alone. It
   * is left to the list that has the focus, whose component closes it, and to another menu that has the focus. Nothing
   * closes under an open window, unless this window holds the list
   */
  function onEscape(e: KeyboardEvent) {
    if (e.key !== 'Escape') return
    if ([...openWindows(), floatingAround(e.target)].some((box) => box && !box.contains(root.value))) return
    e.stopPropagation()
    // the browser would empty the search field that has the focus: one key does one thing
    e.preventDefault()
    close()
  }
  function show() {
    open.value = true
    document.addEventListener('mousedown', onOutside)
    document.addEventListener('keydown', onEscape, true)
  }
  function close() {
    open.value = false
    document.removeEventListener('mousedown', onOutside)
    document.removeEventListener('keydown', onEscape, true)
  }
  onBeforeUnmount(close)

  return { open, show, close }
}
