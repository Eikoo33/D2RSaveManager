/** @module-tag unit */
import { afterEach, describe, expect, it } from 'vitest'
import { followLastInput } from './lastInput'

const root = document.documentElement
const press = (key: string) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }))
const point = () => document.body.dispatchEvent(new Event('pointerdown', { bubbles: true }))

describe('what moved the focus last', () => {
  afterEach(() => root.removeAttribute('data-pointer-focus'))

  it('is the pointer after a press, until Tab: another key, such as Escape, does not move the focus', () => {
    followLastInput()
    expect(root.hasAttribute('data-pointer-focus')).toBe(false)

    point()
    expect(root.hasAttribute('data-pointer-focus')).toBe(true)
    press('Escape')
    press(' ')
    press('ArrowDown')
    expect(root.hasAttribute('data-pointer-focus')).toBe(true)

    press('Tab')
    expect(root.hasAttribute('data-pointer-focus')).toBe(false)
  })

  it('is known even when a component keeps the event for itself', () => {
    followLastInput()
    const menu = document.body.appendChild(document.createElement('div'))
    for (const type of ['pointerdown', 'keydown']) menu.addEventListener(type, (e) => e.stopPropagation())

    menu.dispatchEvent(new Event('pointerdown', { bubbles: true }))
    expect(root.hasAttribute('data-pointer-focus')).toBe(true)
    menu.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }))
    expect(root.hasAttribute('data-pointer-focus')).toBe(false)
    menu.remove()
  })
})
