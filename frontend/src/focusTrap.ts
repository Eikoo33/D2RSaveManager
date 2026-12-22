/** what Tab can reach in a window, when it is neither disabled nor hidden */
const FOCUSABLE = ['a[href]', 'button', 'input', 'select', 'textarea', '[tabindex]']
  .map((selector) => `${selector}:not(:disabled):not([hidden]):not([tabindex="-1"])`)
  .join()

const focusables = (box: HTMLElement) =>
  [...box.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((e) => e.checkVisibility({ visibilityProperty: true }))

/** moves the focus itself where the browser would leave the window: at its two ends, or from outside it */
function keepTabInside(box: HTMLElement, e: KeyboardEvent) {
  const elements = focusables(box)
  const active = document.activeElement!
  const direction = e.shiftKey ? Node.DOCUMENT_POSITION_PRECEDING : Node.DOCUMENT_POSITION_FOLLOWING
  const oneMore = elements.some((other) => active.compareDocumentPosition(other) & direction)
  if (active !== box && box.contains(active) && oneMore) return
  e.preventDefault()
  ;((e.shiftKey ? elements.at(-1) : elements[0]) ?? box).focus()
}

/** open windows, in the order they were opened */
const windows: { box: HTMLElement; above: boolean }[] = []

/** the window on top: the last one opened above the others, otherwise the last one opened */
const topBox = () => (windows.filter((w) => w.above).at(-1) ?? windows.at(-1))?.box

/**
 * Keeps the focus in the window `box` while it is the one on top; `above`: it stays over the windows opened after it.
 * The focus goes to `first`, an element of the window or the window itself. The keys are listened to on the page: the
 * focus is lost when the element that has it goes away or is disabled.
 * Returns what to call once the window is closed. The focus goes back to the element that had it, otherwise to the
 * window under this one.
 */
export function trapFocus(box: HTMLElement, first: HTMLElement, above: boolean): () => void {
  const opener = document.activeElement as HTMLElement
  const entry = { box, above }
  windows.push(entry)
  const onKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Tab' && topBox() === box) keepTabInside(box, e)
  }
  document.addEventListener('keydown', onKeydown)
  if (topBox() === box) first.focus({ preventScroll: true })
  return () => {
    const onTop = topBox() === box
    windows.splice(windows.indexOf(entry), 1)
    document.removeEventListener('keydown', onKeydown)
    if (!onTop) return
    opener.focus({ preventScroll: true })
    const under = topBox()
    if (under && !under.contains(document.activeElement)) under.focus({ preventScroll: true })
  }
}
