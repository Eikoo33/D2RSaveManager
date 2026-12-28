/** @module-tag unit */
import { afterEach, describe, expect, it } from 'vitest'
import { trapFocus } from './focusTrap'

const releases: (() => void)[] = []

/** a window added to the page, with the focus inside it */
function openBox(html: string, above = false) {
  const box = document.createElement('div')
  box.tabIndex = -1
  box.innerHTML = html
  document.body.append(box)
  const release = trapFocus(box, box, above)
  releases.push(release)
  return { box, release }
}

const byId = (id: string) => document.getElementById(id)!
const focused = () => document.activeElement!.id

/** presses Tab on the element that has the focus; true when the browser is left to move the focus */
const tab = (shiftKey = false) =>
  document.activeElement!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true }),
  )

afterEach(() => {
  for (const release of releases.splice(0)) release()
  document.body.innerHTML = ''
})

describe('focus kept in a window', () => {
  it('goes from the last element to the first with Tab, and back with Shift+Tab', () => {
    openBox('<button id="a"></button><button id="b"></button><button id="c"></button>')
    byId('c').focus()
    expect([tab(), focused()]).toEqual([false, 'a'])
    expect([tab(true), focused()]).toEqual([false, 'c'])
  })

  it('lets the browser move the focus between two elements, and the other keys alone', () => {
    openBox('<button id="a"></button><button id="b"></button><button id="c"></button>')
    byId('b').focus()
    expect([tab(), tab(true), focused()]).toEqual([true, true, 'b'])
    byId('c').focus()
    const key = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
    expect([byId('c').dispatchEvent(key), focused()]).toEqual([true, 'c'])
  })

  it('goes from the window itself to its first element, or to its last one with Shift+Tab', () => {
    const { box } = openBox('<button id="a"></button><button id="b"></button>')
    expect([tab(), focused()]).toEqual([false, 'a'])
    box.focus()
    expect([tab(true), focused()]).toEqual([false, 'b'])
  })

  // a block that scrolls can take the focus in some browsers without being one of the elements counted
  it('does not leave the window from an element that is not counted, before the first one or after the last', () => {
    const block = (id: string) => `<div id="${id}" tabindex="-1"></div>`
    openBox(`${block('top')}<button id="a"></button>${block('middle')}<button id="b"></button>${block('end')}`)
    byId('top').focus()
    expect([tab(), tab(true), focused()]).toEqual([true, false, 'b'])
    byId('middle').focus()
    expect([tab(), tab(true), focused()]).toEqual([true, true, 'middle'])
    byId('end').focus()
    expect([tab(true), tab(), focused()]).toEqual([true, false, 'a'])
  })

  it('stays on the window when nothing in it takes the focus', () => {
    const { box } = openBox('<p>Text</p>')
    expect(tab()).toBe(false)
    expect(document.activeElement).toBe(box)
  })

  it('comes back into the window when the focus was lost, or went to the page', () => {
    openBox('<button id="a"></button><button id="b"></button>')
    byId('a').focus()
    byId('a').blur()
    expect([tab(), focused()]).toEqual([false, 'a'])
    document.body.insertAdjacentHTML('beforeend', '<button id="page"></button>')
    byId('page').focus()
    expect([tab(true), focused()]).toEqual([false, 'b'])
  })

  it.each([
    '<a id="x" href="#"></a>',
    '<input id="x">',
    '<select id="x"></select>',
    '<textarea id="x"></textarea>',
    '<span id="x" tabindex="0"></span>',
  ])('counts %s', (html) => {
    openBox(`${html}<button id="last"></button>`)
    byId('last').focus()
    tab()
    expect(focused()).toBe('x')
  })

  it.each([
    '<a></a>',
    '<button disabled></button>',
    '<button tabindex="-1"></button>',
    '<input type="file" hidden>',
    '<div style="display: none"><button></button></div>',
    '<div style="visibility: hidden"><button></button></div>',
  ])('does not count %s', (html) => {
    openBox(`${html}<button id="first"></button><button id="last"></button>${html}`)
    byId('last').focus()
    expect([tab(), focused()]).toEqual([false, 'first'])
    expect([tab(true), focused()]).toEqual([false, 'last'])
  })
})

describe('windows over one another', () => {
  it('keeps Tab in the last window opened, then in the one under it once it is closed', () => {
    openBox('<button id="a"></button><button id="b"></button>')
    const over = openBox('<button id="c"></button><button id="d"></button>')
    expect([tab(), focused()]).toEqual([false, 'c'])
    // between two elements of the last window: the one under it does not take the focus back
    expect([tab(), focused()]).toEqual([true, 'c'])
    over.release()
    over.box.remove()
    expect([tab(), focused()]).toEqual([false, 'a'])
  })

  it('keeps the focus in the window above the others, whatever opens or closes under it', () => {
    openBox('<button id="a"></button>', true)
    byId('a').focus()
    const under = openBox('<button id="b"></button>')
    expect(focused()).toBe('a')
    tab()
    expect(focused()).toBe('a')
    under.release()
    expect(focused()).toBe('a')
  })
})

describe('focus given back when the window closes', () => {
  it('returns to the element that had it when the window opened', () => {
    document.body.innerHTML = '<button id="opener"></button>'
    byId('opener').focus()
    const { box, release } = openBox('<button id="a"></button>')
    byId('a').focus()
    release()
    box.remove()
    expect(focused()).toBe('opener')
  })

  it('goes nowhere when this element has left the page', () => {
    document.body.innerHTML = '<button id="opener"></button>'
    byId('opener').focus()
    const { box, release } = openBox('')
    byId('opener').remove()
    box.remove()
    release()
    expect(document.activeElement).toBe(document.body)
  })

  it('goes to the window under it when this element has left the page', () => {
    const under = openBox('<button id="opener"></button>')
    byId('opener').focus()
    const { box, release } = openBox('')
    byId('opener').remove()
    box.remove()
    release()
    expect(document.activeElement).toBe(under.box)
  })
})
