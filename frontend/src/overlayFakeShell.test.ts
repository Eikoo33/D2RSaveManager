import { beforeEach, describe, expect, it } from 'vitest'
import { fakeShell, receiveMessage, showView } from './overlayFakeShell'

beforeEach(() => showView({ name: 'band' }))

describe('messages received by the fake shell', () => {
  it('opens the panel on the search, then folds it, at each toggle', () => {
    receiveMessage({ type: 'toggle' })
    expect(fakeShell).toEqual({ open: true, content: 'panel', card: null })
    receiveMessage({ type: 'toggle' })
    expect(fakeShell.open).toBe(false)
  })

  it('folds what is open, and stays folded', () => {
    receiveMessage({ type: 'toggle' })
    receiveMessage({ type: 'fold' })
    receiveMessage({ type: 'fold' })
    expect(fakeShell.open).toBe(false)
  })

  it('opens the settings in the panel, then the search again', () => {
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
  it.each([
    [{ name: 'band' }, { open: false, content: 'panel', card: null }],
    [{ name: 'panel' }, { open: true, content: 'panel', card: null }],
    [{ name: 'settings' }, { open: true, content: 'settings', card: null }],
    [{ name: 'card', itemId: 'a' }, { open: true, content: 'panel', card: 'a' }],
  ] as const)('opens what %o needs', (view, state) => {
    receiveMessage({ type: 'openCard', itemId: 'old' })
    showView(view)
    expect(fakeShell).toEqual(state)
  })
})
