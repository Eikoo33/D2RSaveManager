/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import { itemTypeIcon, recordIcon } from './itemTypeIcons'

describe('icon of the item type', () => {
  it('takes the real image when the project has one', () => {
    const icon = itemTypeIcon('hax', 'weap')
    expect(icon.kind).toBe('image')
    expect(icon.kind === 'image' && icon.src.endsWith('/bases/handaxe.png')).toBe(true)
  })

  it('takes the variant and the unique of the item into account', () => {
    const icon = itemTypeIcon('cm3', 'char', { uniqueId: 400 })
    expect(icon.kind === 'image' && icon.src.endsWith('/charms/hellfiretorch.png')).toBe(true)
  })

  it('draws the pictogram of the category of an item without an image', () => {
    expect(itemTypeIcon('zzz', 'ring')).toEqual({
      kind: 'svg',
      paths: ['M12 9 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z', 'M10 9.4 l2 -4.4 2 4.4'],
    })
  })

  it('shows the image variant of a charm rather than a pictogram', () => {
    const icon = itemTypeIcon('cm1', 'char', { graphic: 1 })
    expect(icon.kind === 'image' && icon.src.endsWith('/charms/smallcharm02.png')).toBe(true)
  })

  it('takes the scroll of the miscellaneous items for an unknown category', () => {
    expect(itemTypeIcon('zzz', 'inconnue')).toEqual(itemTypeIcon('zzz', 'misc'))
    expect(itemTypeIcon('zzz', 'misc')).toEqual({
      kind: 'svg',
      paths: ['M6 5 h11 a2 2 0 0 1 0 4 h-1 v10 h-10 a2 2 0 0 1 0 -4 h1 Z', 'M9 10 h4', 'M9 13 h4'],
    })
  })

  it('takes the real image of the hidden items: tomes, scrolls, keys, quivers, throwing potions, quest…', () => {
    const images = Object.fromEntries(
      ['tbk', 'isc', 'key', 'aqv', 'cqv', 'gpl', 'ops', 'ear', 'bks', 'tr1', 'xyz', 'j34', 'bbb', 'mss', 'qey'].map(
        (code) => {
          const icon = itemTypeIcon(code, 'misc')
          return [code, icon.kind === 'image' && icon.src.replace(/^.*\/bases\//, '')]
        },
      ),
    )
    expect(images).toEqual({
      tbk: 'tome-blue.png',
      isc: 'scroll-red.png',
      key: 'key.png',
      aqv: 'arrows.png',
      cqv: 'bolts.png',
      gpl: 'strangling2.png',
      ops: 'oil.png',
      ear: 'ear.png',
      bks: 'scroll.png',
      tr1: 'horadricscroll.png',
      xyz: 'questpotion.png',
      j34: 'jadefigurine.png',
      bbb: 'lamesenstome.png',
      mss: 'bluecharm.png',
      qey: 'eye.png',
    })
  })

  it('draws the pictogram of their category for the hidden items without an image of the game', () => {
    for (const code of ['bkd', 'g34', 'luv', '0sc']) expect(itemTypeIcon(code, 'misc').kind).toBe('svg')
  })
})

describe('icon of a read item', () => {
  const record = (item: object) => ({ id: 'c1:7', item }) as ItemRecord

  it('is the one of its code and of its category', () => {
    expect(recordIcon(record({ code: 'hax', category: 'weap' }))).toEqual(itemTypeIcon('hax', 'weap'))
  })

  it('takes the unique and the variant of the item into account', () => {
    expect(recordIcon(record({ code: 'cm3', category: 'char', uniqueId: 400 }))).toEqual(
      itemTypeIcon('cm3', 'char', { uniqueId: 400 }),
    )
    expect(recordIcon(record({ code: 'cm1', category: 'char', graphic: 1 }))).toEqual(
      itemTypeIcon('cm1', 'char', { graphic: 1 }),
    )
    expect(recordIcon(record({ code: 'cm1', category: 'char', graphic: 1 }))).not.toEqual(itemTypeIcon('cm1', 'char'))
  })
})
