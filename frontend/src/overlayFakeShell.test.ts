import { beforeEach, describe, expect, it } from 'vitest'
import { fakeShell, receiveMessage, showView } from './overlayFakeShell'
import type { PageMessage } from './overlayShell'

beforeEach(() => {
  // the panel keeps its last view once folded: back to the search
  showView({ name: 'panel' })
  showView({ name: 'band' })
})

describe('messages received by the fake shell', () => {
  it('opens the panel on the search, then folds it, at each toggle', () => {
    receiveMessage({ type: 'toggle' })
    expect(fakeShell).toEqual({ open: true, content: 'panel', card: null })
    receiveMessage({ type: 'toggle' })
    expect(fakeShell.open).toBe(false)
  })

  it.each([
    ['fold', 'settings'],
    ['toggle', 'settings'],
    ['fold', 'panel'],
    ['toggle', 'panel'],
  ] as const)('on %s, closes the card; the next toggle shows the last view again: %s', (type, content) => {
    showView({ name: content })
    receiveMessage({ type: 'openCard', itemId: 'a' })
    receiveMessage({ type })
    expect(fakeShell).toMatchObject({ open: false, card: null })
    receiveMessage({ type: 'toggle' })
    expect(fakeShell).toEqual({ open: true, content, card: null })
  })

  it.each<PageMessage>([
    { type: 'fold' },
    { type: 'openSearch' },
    { type: 'openSettings' },
    { type: 'openCard', itemId: 'a' },
    { type: 'closeCard' },
  ])('stays folded on %o', (message) => {
    receiveMessage(message)
    expect(fakeShell).toEqual({ open: false, content: 'panel', card: null })
  })

  it('opens the settings in the panel, then the search again', () => {
    receiveMessage({ type: 'toggle' })
    receiveMessage({ type: 'openSettings' })
    expect(fakeShell).toMatchObject({ open: true, content: 'settings' })
    receiveMessage({ type: 'openSearch' })
    expect(fakeShell).toMatchObject({ open: true, content: 'panel' })
  })

  it('shows one card at a time, until it is closed', () => {
    receiveMessage({ type: 'toggle' })
    receiveMessage({ type: 'openCard', itemId: 'a' })
    receiveMessage({ type: 'openCard', itemId: 'b' })
    expect(fakeShell).toEqual({ open: true, content: 'panel', card: 'b' })
    receiveMessage({ type: 'closeCard' })
    expect(fakeShell).toEqual({ open: true, content: 'panel', card: null })
  })
})

describe('view asked to the fake shell', () => {
  beforeEach(() => showView({ name: 'card', itemId: 'old' }))

  it.each([
    [{ name: 'band' }, { open: false, content: 'panel', card: null }],
    [{ name: 'panel' }, { open: true, content: 'panel', card: null }],
    [{ name: 'settings' }, { open: true, content: 'settings', card: null }],
    [{ name: 'card', itemId: 'a' }, { open: true, content: 'panel', card: 'a' }],
  ] as const)('opens what %o needs', (view, state) => {
    showView(view)
    expect(fakeShell).toEqual(state)
  })
})
