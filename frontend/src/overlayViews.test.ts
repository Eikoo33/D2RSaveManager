import { describe, expect, it } from 'vitest'
import { viewOf } from './overlayViews'

describe('view of an overlay window, read in the hash of its address', () => {
  it.each([
    ['#/band', { name: 'band' }],
    ['#/panel', { name: 'panel' }],
    ['#/settings', { name: 'settings' }],
    ['#/card/char%3AEikar%2F12', { name: 'card', itemId: 'char:Eikar/12' }],
  ])('reads %s', (hash, view) => {
    expect(viewOf(hash)).toEqual(view)
  })

  // an empty view would be an invisible window that takes the clicks of the game
  it.each(['', '#', '#/unknown', '#/panel/more', '#/card/', '#/card', '#/card/%E0%A4%A'])(
    'shows the band for %j, which is not the address of a view',
    (hash) => {
      expect(viewOf(hash)).toEqual({ name: 'band' })
    },
  )
})
