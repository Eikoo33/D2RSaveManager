/** @module-tag unit */
import { afterEach, describe, expect, it, vi } from 'vitest'
import { fakeShell, showView } from './overlayFakeShell'
import { openCopiesList, type ShellOrder } from './overlayOrders'
import { overlaySearch } from './overlaySearch'
import { followShell, hasNativeShell, sendToShell, type PageMessage } from './overlayShell'
import { shortcutState } from './overlayShortcut'

/** the window of the overlay gives its page an `ipc` object; returns what the page posts */
function nativeShell() {
  const postMessage = vi.fn()
  vi.stubGlobal('ipc', { postMessage })
  return postMessage
}

afterEach(() => {
  vi.unstubAllGlobals()
  // the panel keeps its last view once folded: back to the search
  showView({ name: 'panel' })
  showView({ name: 'band' })
})

describe('messages from the page to its window', () => {
  it.each<[PageMessage, string]>([
    [{ type: 'toggle' }, '{"type":"toggle"}'],
    [{ type: 'fold' }, '{"type":"fold"}'],
    [{ type: 'openSearch' }, '{"type":"openSearch"}'],
    [{ type: 'openSettings' }, '{"type":"openSettings"}'],
    [{ type: 'openCard', itemId: 'char:Eikar/12' }, '{"type":"openCard","itemId":"char:Eikar/12"}'],
    [
      { type: 'openCard', itemId: 'unique:7', copy: '/Eikar#12' },
      '{"type":"openCard","itemId":"unique:7","copy":"/Eikar#12"}',
    ],
    // the window refuses a field that is null
    [{ type: 'openCard', itemId: 'unique:7', copy: undefined }, '{"type":"openCard","itemId":"unique:7"}'],
    [{ type: 'openCopies', itemId: 'unique:7' }, '{"type":"openCopies","itemId":"unique:7"}'],
    [{ type: 'closeCopies' }, '{"type":"closeCopies"}'],
    [{ type: 'closeCard' }, '{"type":"closeCard"}'],
    [{ type: 'pinCard' }, '{"type":"pinCard"}'],
    [{ type: 'unpinCard' }, '{"type":"unpinCard"}'],
    [{ type: 'grabCard' }, '{"type":"grabCard"}'],
    [{ type: 'moveCard', x: -16, y: 41 }, '{"type":"moveCard","x":-16,"y":41}'],
    [{ type: 'closeCards' }, '{"type":"closeCards"}'],
    [{ type: 'askShortcut' }, '{"type":"askShortcut"}'],
    [{ type: 'askPanel' }, '{"type":"askPanel"}'],
    [{ type: 'settingsSaved' }, '{"type":"settingsSaved"}'],
    [{ type: 'opacity', percent: 70 }, '{"type":"opacity","percent":70}'],
    [{ type: 'quit' }, '{"type":"quit"}'],
    [{ type: 'contentHeight', height: 520 }, '{"type":"contentHeight","height":520}'],
  ])('posts %o as JSON text', (message, text) => {
    const posted = nativeShell()
    expect(hasNativeShell()).toBe(true)
    sendToShell(message)
    expect(posted.mock.calls).toEqual([[text]])
    expect(fakeShell.open).toBe(false)
  })

  // the window refuses a message with a field that it does not know
  it('never holds the card that sends it, which the window knows', () => {
    const posted = nativeShell()
    sendToShell({ type: 'closeCard' }, { itemId: 'unique:248', copy: '1a2b3c4d' })
    expect(posted.mock.calls).toEqual([['{"type":"closeCard"}']])
  })

  it('go to the fake shell in an ordinary browser', () => {
    expect(hasNativeShell()).toBe(false)
    sendToShell({ type: 'toggle' })
    expect(fakeShell.open).toBe(true)
  })

  it('go to the fake shell with the card that sends them, which it cannot know otherwise', () => {
    showView({ name: 'card', itemId: 'a', pinned: false })
    sendToShell({ type: 'pinCard' }, { itemId: 'a' })
    expect(fakeShell.cards).toEqual([{ itemId: 'a', pinned: true }])
  })
})

describe('orders from the window to its page', () => {
  it('keeps what the window tells about the shortcut, until the page closes', () => {
    const stop = followShell()
    window.overlayShell!.receive({ listened: 'Ctrl+Space', refused: 'Ctrl+Alt+F5', type: 'shortcut' })
    expect(shortcutState.value).toMatchObject({ listened: 'Ctrl+Space', refused: 'Ctrl+Alt+F5' })
    window.overlayShell!.receive({ listened: null, refused: null, type: 'shortcut' })
    expect(shortcutState.value).toMatchObject({ listened: null, refused: null })
    stop()
    expect(window.overlayShell).toBeUndefined()
  })

  // the order also comes when another item takes the place of the one of a card, with the former key
  it.each([
    ['is that card', 'unique:248', null],
    ['is another one', 'set:12', 'set:12'],
  ])('leaves the chosen row of a card that closed only when it %s', (_, selected, left) => {
    overlaySearch.selected = selected
    const stop = followShell()
    window.overlayShell!.receive({ itemId: 'unique:248', type: 'cardClosed' })
    expect(overlaySearch.selected).toBe(left)
    overlaySearch.selected = null
    stop()
  })

  // the order also comes when the list takes another item, with the former key
  it.each([
    ['is that list', 'unique:248', null],
    ['is another one', 'set:12', 'set:12'],
  ])('forgets the list of the copies that closed only when it %s', (_, open, left) => {
    openCopiesList.value = open
    const stop = followShell()
    window.overlayShell!.receive({ itemId: 'unique:248', type: 'copiesClosed' })
    expect(openCopiesList.value).toBe(left)
    openCopiesList.value = null
    stop()
  })

  it('draws the page at the opacity that the settings show', () => {
    const stop = followShell()
    window.overlayShell!.receive({ percent: 70, type: 'opacity' })
    expect(document.documentElement.style.getPropertyValue('--overlay-opacity')).toBe('0.7')
    document.documentElement.removeAttribute('style')
    stop()
  })

  it('ignores an order out of the list', () => {
    const known = { listened: 'Alt+Space', refused: null }
    shortcutState.value = known
    const stop = followShell()
    window.overlayShell!.receive({ type: 'quit' } as unknown as ShellOrder)
    expect(shortcutState.value).toBe(known)
    stop()
  })
})
