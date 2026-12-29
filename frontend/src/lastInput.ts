/**
 * Marks the page with `data-pointer-focus` while a press of the pointer moved the focus last, until Tab moves it. The
 * browser cannot tell: after any key, Escape included, `:focus-visible` matches an element focused with the mouse too.
 * Heard before everything else (capture): a component may keep the event for itself
 */
export function followLastInput() {
  const root = document.documentElement
  document.addEventListener('pointerdown', () => root.setAttribute('data-pointer-focus', ''), true)
  document.addEventListener('keydown', (e) => e.key === 'Tab' && root.removeAttribute('data-pointer-focus'), true)
}
