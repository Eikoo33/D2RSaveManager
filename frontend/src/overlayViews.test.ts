import { describe, expect, it } from 'vitest'
import { viewOf } from './overlayViews'

describe('view of an overlay window, read in the hash of its address', () => {
  it.each([
    ['#/band', { name: 'band' }],
    ['#/panel', { name: 'panel' }],
    ['#/settings', { name: 'settings' }],
    ['#/card/%2FEikar%230', { name: 'card', itemId: '/Eikar#0', pinned: false }],
    ['#/card/%2FEikar%230/pinned', { name: 'card', itemId: '/Eikar#0', pinned: true }],
    ['#/card/%C3%89t%C3%A9%20100%25%2FA-b_c.d~e%231', { name: 'card', itemId: 'Été 100%/A-b_c.d~e#1', pinned: false }],
  ])('reads %s', (hash, view) => {
    expect(viewOf(hash)).toEqual(view)
  })

  // an empty view would be an invisible window that takes the clicks of the game
  it.each([
    '',
    '#',
    '#/unknown',
    '#/panel/more',
    '#/card/',
    '#/card',
    '#/card/%E0%A4%A',
    '#/card//pinned',
    '#/card/a/more',
    '#/card/a/pinned/more',
  ])('shows the band for %j, which is not the address of a view', (hash) => {
    expect(viewOf(hash)).toEqual({ name: 'band' })
  })
})
