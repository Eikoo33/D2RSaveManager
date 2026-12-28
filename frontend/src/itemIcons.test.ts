/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { itemIcon, itemImage } from './itemIcons'

/** folder and file name of the image, without the rest of the URL */
const file = (url: string | undefined) => url?.split('/').slice(-2).join('/')

describe('icons of the runes, gems and materials', () => {
  it('gives the image named by the code', () => {
    expect(file(itemIcon('r01'))).toBe('items/r01.png')
    expect(file(itemIcon('gpv'))).toBe('items/gpv.png')
  })

  it('has none for a weapon or an unknown code', () => {
    expect(itemIcon('hax')).toBeUndefined()
    expect(itemIcon('zzz')).toBeUndefined()
  })
})

describe('real image of an item', () => {
  it('takes the icon of a rune, even if a unique is given', () => {
    expect(file(itemImage('r33', { uniqueId: 0 }))).toBe('items/r33.png')
  })

  it('takes the image of the base of a weapon or of a potion, shared by several codes', () => {
    expect(file(itemImage('hax'))).toBe('bases/handaxe.png')
    expect(file(itemImage('lsd'))).toBe('bases/longsword.png')
    expect(file(itemImage('hp1'))).toBe('bases/minorhealing.png')
  })

  it('lends the image of a potion of the game to the old potions and to the full potions; the Elixir has none', () => {
    expect(file(itemImage('rps'))).toBe('bases/healing.png')
    expect(file(itemImage('bps'))).toBe('bases/mana.png')
    expect(file(itemImage('hpf'))).toBe('bases/superhealing.png')
    expect(file(itemImage('rpl'))).toBe('bases/superhealing.png')
    expect(file(itemImage('mpf'))).toBe('bases/supermana.png')
    expect(file(itemImage('bpl'))).toBe('bases/supermana.png')
    expect(itemImage('elx')).toBeUndefined()
  })

  it('has no image for an unknown code', () => {
    expect(itemImage('zzz')).toBeUndefined()
    expect(itemImage('zzz', { uniqueId: 999, setItemId: 999 })).toBeUndefined()
  })

  it('takes the own image of a unique or of a set piece, the unique first', () => {
    expect(file(itemImage('hax', { uniqueId: 0 }))).toBe('uniques/thegnasher.png')
    expect(file(itemImage('hax', { setItemId: 132 }))).toBe('uniques/banes_spire_graphic3.png')
    expect(file(itemImage('hax', { uniqueId: 0, setItemId: 132 }))).toBe('uniques/thegnasher.png')
  })

  it('keeps the image of the base for a unique or a set without an own image', () => {
    expect(file(itemImage('hax', { uniqueId: 2 }))).toBe('bases/handaxe.png')
    expect(file(itemImage('hax', { setItemId: 0 }))).toBe('bases/handaxe.png')
    expect(file(itemImage('hax', { uniqueId: null, setItemId: null }))).toBe('bases/handaxe.png')
  })

  it('chooses the variant read in the save for a charm, a ring, an amulet or a jewel', () => {
    expect(file(itemImage('cm1'))).toBe('charms/smallcharm01.png')
    expect(file(itemImage('cm1', { graphic: 2 }))).toBe('charms/smallcharm03.png')
    expect(file(itemImage('cm2', { graphic: 1 }))).toBe('charms/mediumcharm02.png')
    expect(file(itemImage('cm3', { graphic: 0 }))).toBe('charms/largecharm03.png')
    expect(file(itemImage('cs2', { graphic: 2 }))).toBe('charms/largecharm01.png')
    expect(file(itemImage('rin', { graphic: 3 }))).toBe('jewelry/ring1.png')
    expect(file(itemImage('amu', { graphic: null }))).toBe('jewelry/amu1.png')
    expect(file(itemImage('jew', { graphic: 5 }))).toBe('jewelry/jewel06.png')
  })

  it('starts the variants again from the first one beyond the last one', () => {
    expect(file(itemImage('rin', { graphic: 5 }))).toBe('jewelry/ring3.png')
    expect(file(itemImage('amu', { graphic: 4 }))).toBe('jewelry/amu2.png')
  })

  it('takes the own image of a unique charm or amulet rather than its variant', () => {
    expect(file(itemImage('cm3', { uniqueId: 400, graphic: 1 }))).toBe('charms/hellfiretorch.png')
    expect(file(itemImage('amu', { uniqueId: 302, graphic: 0 }))).toBe('jewelry/amu2.png')
  })

  it('keeps the variant for a unique without an own image among the charms and the jewelry', () => {
    expect(file(itemImage('rin', { uniqueId: 0, graphic: 1 }))).toBe('jewelry/ring4.png')
    expect(file(itemImage('cm1', { setItemId: 132 }))).toBe('charms/smallcharm01.png')
  })
})
