/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { Settings } from './api'
import { config } from './config'
import { fakeShell, receiveMessage, showView } from './overlayFakeShell'
import { copyKey, openCopiesList, openedCard, panelOpen } from './overlayOrders'
import { overlaySearch } from './overlaySearch'
import type { PageMessage } from './overlayShell'
import { shortcutState } from './overlayShortcut'
import type { CardId } from './overlayViews'

beforeEach(() => {
  // the panel keeps its last view once folded: back to the search
  showView({ name: 'panel' })
  showView({ name: 'band' })
})

/**
 * a card written in short: "a" for the card of the item a, without a copy, "a/1" for the one of the copy 1 of a,
 * "a/1/2" for the pair of the copies 1 and 2 of a
 */
function cardOf(text: string): CardId {
  const [itemId, copy, other] = text.split('/')
  return { itemId, copy, ...(other && { with: other }) }
}
/** the panel is open, with these cards, the oldest one first; one that ends with "!" is pinned */
function openCards(...texts: string[]) {
  receiveMessage({ type: 'toggle' })
  for (const text of texts) {
    const card = cardOf(text.replace('!', ''))
    receiveMessage({ type: 'openCard', ...card })
    if (text.endsWith('!')) receiveMessage({ type: 'pinCard' }, card)
  }
}
const cards = () =>
  fakeShell.cards.map(
    ({ itemId, copy, with: other, pinned }) => [itemId, copy, other].filter(Boolean).join('/') + (pinned ? '!' : ''),
  )

describe('messages received by the fake shell', () => {
  it('opens the panel on the search, then folds it, at each toggle', () => {
    receiveMessage({ type: 'toggle' })
    expect(fakeShell).toEqual({ stopped: false, open: true, content: 'panel', cards: [], copies: null })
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
    { type: 'escape' },
    { type: 'openSearch' },
    { type: 'openSettings' },
    { type: 'openCard', itemId: 'b' },
    { type: 'closeCard' },
    { type: 'unpinCard' },
    { type: 'openCopies', itemId: 'b' },
    { type: 'closeCopies' },
  ])('stays folded on %o, and its pinned card stays', (message) => {
    openCards('a!')
    receiveMessage({ type: 'fold' })
    receiveMessage(message, { itemId: 'a' })
    expect(fakeShell).toEqual({
      stopped: false,
      open: false,
      content: 'panel',
      cards: [{ itemId: 'a', pinned: true }],
      copies: null,
    })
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
    receiveMessage({ type: 'openCopies', itemId: 'b' })
    receiveMessage({ type: 'quit' })
    expect(fakeShell).toMatchObject({ stopped: true, open: false, cards: [], copies: null })
    showView({ name: 'panel' })
    expect(fakeShell).toMatchObject({ stopped: false, open: true })
  })
})

describe('cards of the fake shell', () => {
  it.each([
    ['takes the place of the card not pinned', ['a'], ['b']],
    ['leaves the pinned cards', ['a!', 'c'], ['a!', 'b']],
    ['opens one more card when they are all pinned', ['a!', 'c!'], ['a!', 'c!', 'b']],
    ['closes the other cards not pinned when its card is open', ['a!', 'b!', 'c'], ['a!', 'b!']],
    ['keeps its card not pinned', ['a!', 'b'], ['a!', 'b']],
  ])('a new item %s', (_, before, after) => {
    openCards(...before)
    receiveMessage({ type: 'openCard', itemId: 'b' })
    expect(cards()).toEqual(after)
  })

  it.each([
    ['takes the place of the card of another copy', ['b/2'], ['b/1']],
    ['stands beside the pinned cards of other copies', ['b/2!', 'b/3!'], ['b/2!', 'b/3!', 'b/1']],
    ['closes the other cards not pinned when its card is open', ['b/1!', 'b/2'], ['b/1!']],
  ])('the card of a copy %s', (_, before, after) => {
    openCards(...before)
    receiveMessage({ type: 'openCard', itemId: 'b', copy: '1' })
    expect(cards()).toEqual(after)
  })

  it.each([
    ['a copy, whose card stays', ['a/1!'], 'a/1/2', ['a/1!', 'a/1/2']],
    ['a copy compared with another one', ['a/1/3!', 'a/1/2'], 'a/1/2', ['a/1/3!', 'a/1/2']],
    ['a copy, whose card not pinned gives its place', ['a/1/2'], 'a/1', ['a/1']],
  ])('a pair is a card of its own: %s', (_, before, opened, after) => {
    openCards(...before)
    receiveMessage({ type: 'openCard', ...cardOf(opened) })
    expect(cards()).toEqual(after)
  })

  it.each([
    ['b', ['d!', 'b']],
    ['a', ['a', 'd!']],
  ])('an item closes every other card not pinned when there are several: %s', (itemId, after) => {
    openCards('a!', 'd!', 'c')
    receiveMessage({ type: 'unpinCard' }, { itemId: 'a' })
    receiveMessage({ type: 'openCard', itemId })
    expect(cards()).toEqual(after)
  })

  it.each<[PageMessage, string[]]>([
    [{ type: 'closeCard' }, ['b']],
    [{ type: 'unpinCard' }, ['a', 'b']],
    [{ type: 'pinCard' }, ['a!', 'b']],
    [{ type: 'grabCard' }, ['a!', 'b']],
    [{ type: 'moveCard', x: 5, y: 5 }, ['a!', 'b']],
  ])('%o acts on the card that sends it alone', (message, after) => {
    openCards('a!', 'b')
    receiveMessage(message, { itemId: 'a' })
    expect(cards()).toEqual(after)
  })

  it.each<[PageMessage, string, string[]]>([
    [{ type: 'closeCard' }, 'a/3', ['a/1!', 'a/2']],
    [{ type: 'closeCard' }, 'a/1', ['a/3!', 'a/2']],
    [{ type: 'unpinCard' }, 'a/1', ['a/3!', 'a/1', 'a/2']],
    [{ type: 'pinCard' }, 'a/2', ['a/3!', 'a/1!', 'a/2!']],
    [{ type: 'closeCard' }, 'a/1/2', ['a/3!', 'a/1!', 'a/2']],
  ])('%o acts on the card %s alone, not on another card of the same item', (message, sender, after) => {
    openCards('a/3!', 'a/1!', 'a/2')
    receiveMessage(message, cardOf(sender))
    expect(cards()).toEqual(after)
  })

  it('closeCards, from the panel, closes the cards that are not pinned and leaves the panel open', () => {
    openCards('a!', 'c', 'b!')
    receiveMessage({ type: 'unpinCard' }, { itemId: 'b' })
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

describe('list of the copies of the fake shell', () => {
  /** the panel asks for the list of an item, as it does on a click */
  function askCopies(itemId: string) {
    openCopiesList.value = itemId
    receiveMessage({ type: 'openCopies', itemId })
  }
  const list = () => [fakeShell.copies, openCopiesList.value]
  beforeEach(() => {
    receiveMessage({ type: 'toggle' })
    askCopies('a')
  })
  afterEach(() => (openCopiesList.value = null))

  it('opens for the item asked, and stays open with the card of a copy', () => {
    receiveMessage({ type: 'openCard', itemId: 'a', copy: '1' })
    expect(list()).toEqual(['a', 'a'])
  })

  it('takes another item, which the order of the former one does not close', () => {
    askCopies('b')
    expect(list()).toEqual(['b', 'b'])
  })

  it('closes when the same item is asked again, and tells it to the panel', () => {
    askCopies('a')
    expect(list()).toEqual([null, null])
  })

  it('closes first on Escape, which then folds the overlay', () => {
    receiveMessage({ type: 'escape' })
    expect(list()).toEqual([null, null])
    expect(fakeShell.open).toBe(true)
    receiveMessage({ type: 'escape' })
    expect(fakeShell.open).toBe(false)
  })

  it.each(['previousCopy', 'nextCopy', 'chooseCopy'] as const)('gets the key %s of the panel', (type) => {
    receiveMessage({ type })
    expect(copyKey.value).toEqual({ type })
    expect(list()).toEqual(['a', 'a'])
  })

  it.each(['closeCopies', 'fold', 'toggle'] as const)('closes on %s, and tells it to the panel', (type) => {
    receiveMessage({ type })
    expect(list()).toEqual([null, null])
  })

  // the page of the panel is gone too
  it('closes with the overlay that stops, and tells nothing', () => {
    receiveMessage({ type: 'quit' })
    expect(list()).toEqual([null, 'a'])
  })

  it.each<PageMessage>([
    { type: 'openSettings' },
    { type: 'closeCards' },
  ])('stays open on %o', (message) => {
    receiveMessage(message)
    expect(list()).toEqual(['a', 'a'])
  })

  it('follows the address, which closes it or opens the one of another item, for the panel too', () => {
    showView({ name: 'copies', itemId: 'b' })
    expect(list()).toEqual(['b', 'b'])
    showView({ name: 'settings' })
    expect(list()).toEqual([null, null])
  })

  // sent just before a fold and received after it: the panel would otherwise give its arrows to a list never opened
  it('does not open once folded, and tells it to the panel', () => {
    receiveMessage({ type: 'fold' })
    askCopies('a')
    expect(list()).toEqual([null, null])
  })

  it('tells nothing when no list is open', () => {
    receiveMessage({ type: 'closeCopies' })
    openCopiesList.value = 'a'
    receiveMessage({ type: 'closeCopies' })
    expect(openCopiesList.value).toBe('a')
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

  it.each<[PageMessage, CardId | undefined]>([
    [{ type: 'closeCard' }, { itemId: 'a' }],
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

  it.each<[string, string[], PageMessage, CardId | undefined]>([
    [
      'the card of a copy takes the place of the one of another copy',
      ['a/2'],
      { type: 'openCard', itemId: 'a', copy: '1' },
      undefined,
    ],
    ['the card of a copy closes beside the one of another copy', ['a/2!', 'a/1'], { type: 'closeCard' }, cardOf('a/1')],
    ['the panel folds with a pinned card of a copy', ['a/1!', 'a/2'], { type: 'fold' }, undefined],
  ])('stays as long as a card shows its item: %s', (_, open, message, sender) => {
    openCards(...open)
    overlaySearch.selected = 'a'
    receiveMessage(message, sender)
    expect(overlaySearch.selected).toBe('a')
  })

  it('is left when the last card of its item closes', () => {
    openCards('a/2!', 'a/1')
    overlaySearch.selected = 'a'
    receiveMessage({ type: 'closeCard' }, cardOf('a/2'))
    receiveMessage({ type: 'closeCard' }, cardOf('a/1'))
    expect(overlaySearch.selected).toBeNull()
  })

  it('is the one of the new card, not the one of the card that it replaces', () => {
    openCards('a')
    overlaySearch.selected = 'b'
    receiveMessage({ type: 'openCard', itemId: 'b' })
    expect(overlaySearch.selected).toBe('b')
  })
})

describe('row of a pair, when a card of the fake shell closes', () => {
  const opened = () => openedCard.value
  afterEach(() => (openedCard.value = null))

  it('is left with its pair, even beside a card of the same item', () => {
    openCards('a/1!', 'a/1/2')
    openedCard.value = cardOf('a/1/2')
    receiveMessage({ type: 'closeCard' }, cardOf('a/1/2'))
    expect(opened()).toBeNull()
  })

  it.each([
    ['the card of its copy', ['a/1/2!', 'a/1'], 'a/1'],
    ['another pair of its copy', ['a/1/2!', 'a/1/3'], 'a/1/3'],
  ])('stays when %s closes', (_, open, closed) => {
    openCards(...open)
    openedCard.value = cardOf('a/1/2')
    receiveMessage({ type: 'closeCard' }, cardOf(closed))
    expect(opened()).toEqual(cardOf('a/1/2'))
  })

  it('does not keep the row of the search, whose card closes', () => {
    openCards('a/1/2!', 'a/1')
    overlaySearch.selected = 'a'
    receiveMessage({ type: 'closeCard' }, cardOf('a/1'))
    expect(overlaySearch.selected).toBeNull()
  })

  it('leaves the row of the search, whose card stays, when the pair closes', () => {
    openCards('a/1!', 'a/1/2')
    overlaySearch.selected = 'a'
    receiveMessage({ type: 'closeCard' }, cardOf('a/1/2'))
    expect(overlaySearch.selected).toBe('a')
    overlaySearch.selected = null
  })
})

describe('view asked to the fake shell', () => {
  beforeEach(() => {
    showView({ name: 'copies', itemId: 'old' })
    receiveMessage({ type: 'openCard', itemId: 'old' })
  })

  it.each([
    [{ name: 'band' }, { stopped: false, open: false, content: 'panel', cards: [], copies: null }],
    [{ name: 'panel' }, { stopped: false, open: true, content: 'panel', cards: [], copies: null }],
    [{ name: 'settings' }, { stopped: false, open: true, content: 'settings', cards: [], copies: null }],
    [{ name: 'copies', itemId: 'a' }, { stopped: false, open: true, content: 'panel', cards: [], copies: 'a' }],
    [
      { name: 'card', itemId: 'a', pinned: false },
      { stopped: false, open: true, content: 'panel', cards: [{ itemId: 'a', pinned: false }], copies: null },
    ],
    [
      { name: 'card', itemId: 'a', copy: '1', pinned: true },
      { stopped: false, open: true, content: 'panel', cards: [{ itemId: 'a', copy: '1', pinned: true }], copies: null },
    ],
  ] as const)('opens what %o needs, and nothing else', (view, state) => {
    showView(view)
    expect(fakeShell).toEqual(state)
  })
})
