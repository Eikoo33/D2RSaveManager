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
    [0.1, '0.1'],
    [0.8, '0.8'],
    [1, '1'],
    [0, '0.1'],
    [3, '1'],
  ])('writes %s as %s, between 10 % and 100 %', (value, written) => {
    applyOverlayOpacity(value)
    expect(opacity()).toBe(written)
  })
})
