/** What Escape may have to close before the lists, the cards and the character sheet, which share these two rules */

/** the open windows, with or without the focus: nothing under them closes */
export const openWindows = () => [...document.querySelectorAll('[aria-modal]')]

/**
 * The window or the floating element that holds the target of the key. A toast floats too, but it has no use for
 * Escape: it does not count
 */
export const floatingAround = (target: EventTarget | null) =>
  (target as Element).closest<HTMLElement>('[aria-modal], .floats:not(.toast)')
