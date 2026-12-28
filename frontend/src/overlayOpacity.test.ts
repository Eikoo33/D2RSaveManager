/** @module-tag unit */
import { afterEach, describe, expect, it } from 'vitest'
import { applyOverlayOpacity } from './overlayOpacity'

const opacity = () => document.documentElement.style.getPropertyValue('--overlay-opacity')

afterEach(() => document.documentElement.removeAttribute('style'))

describe('opacity of the surfaces of the overlay', () => {
  it('is 50 % by default', () => {
    applyOverlayOpacity()
    expect(opacity()).toBe('0.5')
  })

  it.each([
    [10, '0.1'],
    [55, '0.55'],
    [100, '1'],
    [0, '0.1'],
    [300, '1'],
  ])('writes %s as %s, between 10 % and 100 %', (value, written) => {
    applyOverlayOpacity(value)
    expect(opacity()).toBe(written)
  })
})
