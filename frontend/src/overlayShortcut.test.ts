import { describe, expect, it } from 'vitest'
import { isModifier, shortcutOf } from './overlayShortcut'

/** Shortcut of the overlay written from the keys pressed: its text, or nothing when the overlay does not take it. */

const press = (code: string, held: KeyboardEventInit = {}) => new KeyboardEvent('keydown', { code, ...held })
const ctrl = { ctrlKey: true }
const alt = { altKey: true }
const shift = { shiftKey: true }

describe('text of a shortcut', () => {
  it.each([
    ['Space', ctrl, 'Ctrl+Space'],
    ['Tab', ctrl, 'Ctrl+Tab'],
    ['KeyA', alt, 'Alt+A'],
    ['KeyZ', { ...ctrl, ...shift }, 'Ctrl+Shift+Z'],
    ['Digit1', { ...alt, ...shift }, 'Alt+Shift+1'],
    ['F1', ctrl, 'Ctrl+F1'],
    ['F4', ctrl, 'Ctrl+F4'],
    ['F12', { ...shift, ...alt, ...ctrl }, 'Ctrl+Alt+Shift+F12'],
  ])('%s with %o is %s', (code, held, text) => {
    expect(shortcutOf(press(code, held))).toBe(text)
  })

  it('names the key by its place on the keyboard, not by the character it writes', () => {
    expect(shortcutOf(press('KeyE', { ...ctrl, ...alt, key: '€' }))).toBe('Ctrl+Alt+E')
    expect(shortcutOf(press('Digit1', { ...ctrl, key: '&' }))).toBe('Ctrl+1')
  })
})

describe('refused keys', () => {
  it.each([
    ['a key alone', 'KeyA', {}],
    ['Shift alone with a key', 'KeyA', shift],
    ['Escape', 'Escape', ctrl],
    ['Enter', 'Enter', ctrl],
    ['a function key after F12', 'F13', ctrl],
    ['a key of the numeric pad', 'Numpad1', ctrl],
    ['an arrow', 'ArrowUp', ctrl],
    ['a key without a name', '', ctrl],
    ['the Windows key with the others', 'KeyA', { ...ctrl, metaKey: true }],
    ['Alt and Tab, of Windows', 'Tab', alt],
    ['Alt, Shift and Tab, of Windows', 'Tab', { ...alt, ...shift }],
    ['Alt and F4, of Windows', 'F4', alt],
  ])('%s', (_, code, held) => {
    expect(shortcutOf(press(code, held))).toBeNull()
  })
})

describe('modifiers', () => {
  it.each(['ControlLeft', 'ControlRight', 'AltLeft', 'AltRight', 'ShiftLeft', 'ShiftRight', 'MetaLeft'])(
    '%s waits for a key',
    (code) => expect(isModifier(press(code))).toBe(true),
  )

  it('no other key does', () => {
    expect(['KeyA', 'Space', 'Escape'].filter((code) => isModifier(press(code)))).toEqual([])
  })
})
