import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { Settings } from './api'
import { config } from './config'
import { fakeShell, receiveMessage, showView } from './overlayFakeShell'
import { panelOpen } from './overlayOrders'
import { overlaySearch } from './overlaySearch'
import type { PageMessage } from './overlayShell'
import { shortcutState } from './overlayShortcut'

beforeEach(() => {
  // the panel keeps its last view once folded: back to the search
  showView({ name: 'panel' })
  showView({ name: 'band' })
})

/** the panel is open, with these cards, the oldest one first; a key that ends with "!" is pinned */
function openCards(...keys: string[]) {
  receiveMessage({ type: 'toggle' })
  for (const key of keys) {
    const itemId = key.replace('!', '')
    receiveMessage({ type: 'openCard', itemId })
    if (key !== itemId) receiveMessage({ type: 'pinCard' }, itemId)
  }
}
const cards = () => fakeShell.cards.map(({ itemId, pinned }) => itemId + (pinned ? '!' : ''))

describe('messages received by the fake shell', () => {
  it('opens the panel on the search, then folds it, at each toggle', () => {
    receiveMessage({ type: 'toggle' })
    expect(fakeShell).toEqual({ stopped: false, open: true, content: 'panel', cards: [] })
    receiveMessage({ type: 'toggle' })
    expect(fakeShell.open).toBe(false)
  })

  it.each([
    ['fold', 'settings'],
    ['toggle', 'settings'],
    ['fold', 'panel'],
    ['toggle', 'panel'],
  ] as const)('on %s, closes the cards not pinned; the next toggle shows the last view again: %s', (type, content) => {
    openCards('a!', 'b!', 'c')
    receiveMessage({ type: content === 'settings' ? 'openSettings' : 'openSearch' })
    receiveMessage({ type })
    expect(fakeShell.open).toBe(false)
    expect(cards()).toEqual(['a!', 'b!'])
    receiveMessage({ type: 'toggle' })
    expect(fakeShell).toMatchObject({ open: true, content })
    expect(cards()).toEqual(['a!', 'b!'])
  })

  it.each<PageMessage>([
    { type: 'fold' },
    { type: 'openSearch' },
    { type: 'openSettings' },
    { type: 'openCard', itemId: 'b' },
    { type: 'closeCard' },
    { type: 'unpinCard' },
  ])('stays folded on %o, and its pinned card stays', (message) => {
    openCards('a!')
    receiveMessage({ type: 'fold' })
    receiveMessage(message, 'a')
    expect(fakeShell).toEqual({ stopped: false, open: false, content: 'panel', cards: [{ itemId: 'a', pinned: true }] })
  })

  it('opens the settings in the panel, then the search again', () => {
    receiveMessage({ type: 'toggle' })
    receiveMessage({ type: 'openSettings' })
    expect(fakeShell).toMatchObject({ open: true, content: 'settings' })
    receiveMessage({ type: 'openSearch' })
    expect(fakeShell).toMatchObject({ open: true, content: 'panel' })
  })
})

describe('shortcut and stop of the fake shell', () => {
  afterEach(() => void Object.assign(config, { settings: null }))

  it('listens to the shortcut of the settings', () => {
    config.settings = { overlayShortcut: 'Alt+F5' } as Settings
    receiveMessage({ type: 'toggle' })
    receiveMessage({ type: 'askShortcut' })
    expect(shortcutState.value).toMatchObject({ listened: 'Alt+F5', refused: null })
  })

  it('takes at once the shortcut that has just been saved', () => {
    config.settings = { overlayShortcut: 'Alt+F7' } as Settings
    receiveMessage({ type: 'toggle' })
    receiveMessage({ type: 'settingsSaved' })
    expect(shortcutState.value).toMatchObject({ listened: 'Alt+F7', refused: null })
  })

  it('stops with every window, even the pinned cards, until a view is asked', () => {
    openCards('a!', 'b')
    receiveMessage({ type: 'quit' })
    expect(fakeShell).toMatchObject({ stopped: true, open: false, cards: [] })
    showView({ name: 'panel' })
    expect(fakeShell).toMatchObject({ stopped: false, open: true })
  })
})

describe('cards of the fake shell', () => {
  it.each([
    ['takes the place of the card not pinned', ['a'], ['b']],
    ['leaves the pinned cards', ['a!', 'c'], ['a!', 'b']],
    ['opens one more card when they are all pinned', ['a!', 'c!'], ['a!', 'c!', 'b']],
    ['opens nothing when its card is open', ['b!', 'c'], ['b!', 'c']],
  ])('a new item %s', (_, before, after) => {
    openCards(...before)
    receiveMessage({ type: 'openCard', itemId: 'b' })
    expect(cards()).toEqual(after)
  })

  it('a new item takes the place of the last card not pinned when there are several', () => {
    openCards('a!', 'c')
    receiveMessage({ type: 'unpinCard' }, 'a')
    receiveMessage({ type: 'openCard', itemId: 'b' })
    expect(cards()).toEqual(['a', 'b'])
  })

  it.each<[PageMessage, string[]]>([
    [{ type: 'closeCard' }, ['b']],
    [{ type: 'unpinCard' }, ['a', 'b']],
    [{ type: 'pinCard' }, ['a!', 'b']],
    [{ type: 'grabCard' }, ['a!', 'b']],
    [{ type: 'moveCard', x: 5, y: 5 }, ['a!', 'b']],
  ])('%o acts on the card that sends it alone', (message, after) => {
    openCards('a!', 'b')
    receiveMessage(message, 'a')
    expect(cards()).toEqual(after)
  })

  it('closeCards, from the panel, closes the cards that are not pinned and leaves the panel open', () => {
    openCards('a!', 'c', 'b!')
    receiveMessage({ type: 'unpinCard' }, 'b')
    receiveMessage({ type: 'openCard', itemId: 'd' })
    receiveMessage({ type: 'closeCards' })
    expect(cards()).toEqual(['a!'])
    expect(fakeShell.open).toBe(true)
  })

  it.each(['closeCard', 'pinCard', 'unpinCard'] as const)('%s from the panel does nothing', (type) => {
    openCards('a!', 'b')
    receiveMessage({ type })
    expect(cards()).toEqual(['a!', 'b'])
  })
})

describe('state of the panel told by the fake shell', () => {
  it('follows each opening and each fold', () => {
    const told = (type: 'toggle' | 'fold') => {
      receiveMessage({ type })
      return panelOpen.value
    }
    expect([told('toggle'), told('fold'), told('toggle'), told('toggle')]).toEqual([true, false, true, false])
  })

  it.each([
    [{ name: 'band' }, false],
    [{ name: 'settings' }, true],
  ] as const)('follows the address: %o', (view, open) => {
    showView(view)
    expect(panelOpen.value).toBe(open)
  })

  it.each([
    ['band', false],
    ['panel', true],
  ] as const)('is the answer to askPanel, folded or not: %s', (name, open) => {
    showView({ name })
    panelOpen.value = null
    receiveMessage({ type: 'askPanel' })
    expect(panelOpen.value).toBe(open)
  })
})

describe('chosen row of the search, when a card of the fake shell closes', () => {
  afterEach(() => (overlaySearch.selected = null))

  it.each<[PageMessage, string | undefined]>([
    [{ type: 'closeCard' }, 'a'],
    [{ type: 'closeCards' }, undefined],
    [{ type: 'fold' }, undefined],
    [{ type: 'toggle' }, undefined],
    [{ type: 'openCard', itemId: 'b' }, undefined],
  ])('is left on %o', (message, sender) => {
    openCards('a')
    overlaySearch.selected = 'a'
    receiveMessage(message, sender)
    expect(overlaySearch.selected).toBeNull()
  })

  it.each<[PageMessage, string]>([
    [{ type: 'closeCards' }, 'its card is pinned'],
    [{ type: 'openCard', itemId: 'a' }, 'its card is already open'],
    [{ type: 'quit' }, 'the overlay stops'],
  ])('stays on %o when %s', (message) => {
    openCards('a!')
    overlaySearch.selected = 'a'
    receiveMessage(message)
    expect(overlaySearch.selected).toBe('a')
  })

  it('is the one of the new card, not the one of the card that it replaces', () => {
    openCards('a')
    overlaySearch.selected = 'b'
    receiveMessage({ type: 'openCard', itemId: 'b' })
    expect(overlaySearch.selected).toBe('b')
  })
})

describe('view asked to the fake shell', () => {
  beforeEach(() => showView({ name: 'card', itemId: 'old', pinned: true }))

  it.each([
    [{ name: 'band' }, { stopped: false, open: false, content: 'panel', cards: [] }],
    [{ name: 'panel' }, { stopped: false, open: true, content: 'panel', cards: [] }],
    [{ name: 'settings' }, { stopped: false, open: true, content: 'settings', cards: [] }],
    [
      { name: 'card', itemId: 'a', pinned: false },
      { stopped: false, open: true, content: 'panel', cards: [{ itemId: 'a', pinned: false }] },
    ],
    [
      { name: 'card', itemId: 'a', pinned: true },
      { stopped: false, open: true, content: 'panel', cards: [{ itemId: 'a', pinned: true }] },
    ],
  ] as const)('opens what %o needs, and nothing else', (view, state) => {
    showView(view)
    expect(fakeShell).toEqual(state)
  })
})
