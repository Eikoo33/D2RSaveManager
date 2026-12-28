/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord } from './api'
import { groupKey } from './itemGroups'

const rec = (item: Partial<DescribedItem>) =>
  ({ id: '/Eikar#3', item: { uniqueId: null, setItemId: null, runeword: false, ...item } }) as ItemRecord

describe('key of the row of the search that holds an item', () => {
  // the rule of `group_key` of the backend (`item_search.rs`)
  it.each([
    ['a unique', { uniqueId: 248 }, 'unique:248'],
    ['the first unique of the table', { uniqueId: 0 }, 'unique:0'],
    ['a set item', { setItemId: 0 }, 'set:0'],
    ['a runeword', { runeword: true, name: 'Spirit', category: 'shld' }, 'runeword:spirit:shld'],
    ['an accent', { runeword: true, name: 'Énigme', category: 'tors' }, 'runeword:enigme:tors'],
    ['a ligature, kept', { runeword: true, name: 'Cœur du chêne', category: 'weap' }, 'runeword:cœur du chene:weap'],
    ['an apostrophe', { runeword: true, name: 'L’appel\u00A0aux armes', category: 'weap' }, "runeword:l'appel aux armes:weap"],
    ['any other item, by its own id', { name: 'Ber Rune' }, 'item:/Eikar#3'],
  ])('is the one of the backend: %s', (_, item, key) => {
    expect(groupKey(rec(item))).toBe(key)
  })
})
