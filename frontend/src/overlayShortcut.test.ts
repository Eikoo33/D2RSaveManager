/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { isModifier, shortcutOf } from './overlayShortcut'

/** Shortcut of the overlay written from the keys pressed: its text, or nothing when the overlay does not take it. */

/** a key pressed on an American keyboard: `keyCode` is the letter or the digit of `code`; `held` may replace it */
const press = (code: string, held: KeyboardEventInit = {}) =>
  new KeyboardEvent('keydown', { code, keyCode: /^(Key|Digit)(.)$/.exec(code)?.[2].charCodeAt(0), ...held })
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

  // Windows listens to the virtual key of a shortcut, which follows the letter marked on the key
  it.each([
    ['A, at the place of Q', 'KeyQ', 65, 'a', 'Ctrl+A'],
    ['Q, at the place of A', 'KeyA', 81, 'q', 'Ctrl+Q'],
    ['M, at the place of the semicolon', 'Semicolon', 77, 'm', 'Ctrl+M'],
    ['1, which writes & without Shift', 'Digit1', 49, '&', 'Ctrl+1'],
    ['0, which writes à without Shift', 'Digit0', 48, 'à', 'Ctrl+0'],
  ])('names the key of a French keyboard by what is marked on it: %s', (_, code, keyCode, key, text) => {
    expect(shortcutOf(press(code, { ...ctrl, keyCode, key }))).toBe(text)
  })
})

describe('refused keys', () => {
  it.each([
    ['a key alone', 'KeyA', {}],
    ['Shift alone with a key', 'KeyA', shift],
    // the browser then gives neither Ctrl nor Alt
    ['AltGr with a key that writes a character', 'KeyE', { key: '€', modifierAltGraph: true }],
    ['Escape', 'Escape', ctrl],
    ['Enter', 'Enter', ctrl],
    ['a function key after F12', 'F13', ctrl],
    ['a key of the numeric pad', 'Numpad1', { ...ctrl, keyCode: 97 }],
    ['the comma of a French keyboard, at the place of M', 'KeyM', { ...ctrl, keyCode: 188 }],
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
