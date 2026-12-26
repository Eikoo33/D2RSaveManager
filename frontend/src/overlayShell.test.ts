import { afterEach, describe, expect, it, vi } from 'vitest'
import { fakeShell, showView } from './overlayFakeShell'
import { followShell, hasNativeShell, sendToShell, type PageMessage, type ShellOrder } from './overlayShell'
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
    [{ type: 'closeCard' }, '{"type":"closeCard"}'],
    [{ type: 'pinCard' }, '{"type":"pinCard"}'],
    [{ type: 'unpinCard' }, '{"type":"unpinCard"}'],
    [{ type: 'grabCard' }, '{"type":"grabCard"}'],
    [{ type: 'moveCard', x: -16, y: 41 }, '{"type":"moveCard","x":-16,"y":41}'],
    [{ type: 'closeCards' }, '{"type":"closeCards"}'],
    [{ type: 'askShortcut' }, '{"type":"askShortcut"}'],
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
    sendToShell({ type: 'closeCard' }, 'unique:248')
    expect(posted.mock.calls).toEqual([['{"type":"closeCard"}']])
  })

  it('go to the fake shell in an ordinary browser', () => {
    expect(hasNativeShell()).toBe(false)
    sendToShell({ type: 'toggle' })
    expect(fakeShell.open).toBe(true)
  })

  it('go to the fake shell with the card that sends them, which it cannot know otherwise', () => {
    showView({ name: 'card', itemId: 'a', pinned: false })
    sendToShell({ type: 'pinCard' }, 'a')
    expect(fakeShell.cards).toEqual([{ itemId: 'a', pinned: true }])
  })
})

describe('orders from the window to its page', () => {
  it.each<[ShellOrder, object]>([
    [{ type: 'showSearch' }, { name: 'panel' }],
    [{ type: 'showSettings' }, { name: 'settings' }],
    [{ type: 'showCard', itemId: 'a' }, { name: 'card', itemId: 'a', pinned: false }],
  ])('shows the view of %o', (order, view) => {
    const show = vi.fn()
    const stop = followShell(show)
    window.overlayShell!.receive(order)
    expect(show.mock.calls).toEqual([[view]])
    stop()
    expect(window.overlayShell).toBeUndefined()
  })

  it('keeps what the window tells about the shortcut, without changing the view', () => {
    const show = vi.fn()
    const stop = followShell(show)
    window.overlayShell!.receive({ listened: 'Ctrl+Space', refused: 'Ctrl+Alt+F5', type: 'shortcut' })
    expect(shortcutState.value).toMatchObject({ listened: 'Ctrl+Space', refused: 'Ctrl+Alt+F5' })
    window.overlayShell!.receive({ listened: null, refused: null, type: 'shortcut' })
    expect(shortcutState.value).toMatchObject({ listened: null, refused: null })
    expect(show).not.toHaveBeenCalled()
    stop()
  })

  it('ignores an order out of the list', () => {
    const show = vi.fn()
    const stop = followShell(show)
    window.overlayShell!.receive({ type: 'quit' } as unknown as ShellOrder)
    expect(show).not.toHaveBeenCalled()
    stop()
  })
})
