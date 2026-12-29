/**
 * Scroll positions of a tab behind another one. The tabs are kept alive, but the browser forgets the position of an
 * element that leaves the page. `App` calls `keepScroll` just before a tab leaves, and `putBackScroll` once it is back,
 * before the browser draws: every area that scrolls is found by itself, whatever the component that draws it.
 *
 * An element whose content can be replaced behind another tab says what it shows in `data-shows`: its position is put
 * back only when it still shows the same thing. An element removed meanwhile is forgotten with its position.
 */
interface Position {
  top: number
  left: number
  shows: string | null
}

let positions = new WeakMap<Element, Position>()
const shownBy = (el: Element) => el.getAttribute('data-shows')

/** keeps the position of every element inside `root` */
export function keepScroll(root: Element) {
  for (const el of root.querySelectorAll('*')) {
    const { scrollTop: top, scrollLeft: left } = el
    if (top || left) positions.set(el, { top, left, shows: shownBy(el) })
    else positions.delete(el)
  }
}

/** puts the elements inside `root` back at their position */
export function putBackScroll(root: Element) {
  for (const el of root.querySelectorAll('*')) {
    const kept = positions.get(el)
    if (kept?.shows === shownBy(el)) el.scrollTo(kept.left, kept.top)
  }
}

/** forgets every position: the tabs behind the one shown start at their top */
export function forgetScroll() {
  positions = new WeakMap()
}
