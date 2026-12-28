/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { viewOf } from './overlayViews'

const card = (itemId: string, copy: string) => ({ name: 'card', itemId, copy, pinned: false })

describe('view of an overlay window, read in the hash of its address', () => {
  it.each([
    ['#/band', { name: 'band' }],
    ['#/panel', { name: 'panel' }],
    ['#/settings', { name: 'settings' }],
    ['#/card/%C3%89t%C3%A9%20100%25/copy/%2FA-b_c.d~e%231', card('Été 100%', '/A-b_c.d~e#1')],
    ['#/card/unique%3A7/copy/%2FEikar%2312', { name: 'card', itemId: 'unique:7', copy: '/Eikar#12', pinned: false }],
    ['#/card/unique%3A7/copy/1a2b3c4d/pinned', { name: 'card', itemId: 'unique:7', copy: '1a2b3c4d', pinned: true }],
    ['#/card/reference%3Aunique%3A7', { name: 'card', itemId: 'reference:unique:7', pinned: false }],
    ['#/card/reference%3Aset%3A75/pinned', { name: 'card', itemId: 'reference:set:75', pinned: true }],
    ['#/copies/item%3A%2FEikar%230', { name: 'copies', itemId: 'item:/Eikar#0' }],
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
    // only a reference card has no copy in its address
    '#/card/a',
    '#/card/a/pinned',
    '#/card/a/more',
    '#/card/a/pinned/more',
    '#/card/a/copy',
    '#/card/a/copy/',
    '#/card/a/copy/%E0%A4%A',
    '#/card/a/copy/b/more',
    '#/card/a/copy/b/pinned/more',
    '#/card/a/pinned/copy/b',
    '#/copies',
    '#/copies/',
    '#/copies/%E0%A4%A',
    '#/copies/a/more',
  ])('shows the band for %j, which is not the address of a view', (hash) => {
    expect(viewOf(hash)).toEqual({ name: 'band' })
  })
})
