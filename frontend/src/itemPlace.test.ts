/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, Status } from './api'
import { itemPlace } from './itemPlace'
import { store } from './store'

const at = (location: string, x: number, y: number) => ({ location, x, y }) as ItemRecord

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('place of an item in its group', () => {
  it('writes the column and the row of an item of a grid, counted from 1', () => {
    expect(['inventory', 'stash', 'cube', 'stash-tab-12'].map((l) => itemPlace(at(l, 3, 1)))).toEqual(
      Array(4).fill('column 4, row 2'),
    )
  })

  it('names the slot of an equipped item, of the character or of its mercenary', () => {
    expect(itemPlace(at('equipped', 1, 0))).toBe('Head')
    expect(itemPlace(at('equipped', 11, 0))).toBe('Right hand (weapon set II)')
    expect(itemPlace(at('mercenary', 3, 0))).toBe('Body armor')
  })

  it('writes nothing for a slot outside the game (damaged file)', () => {
    expect(itemPlace(at('equipped', 13, 0))).toBe('')
  })

  it('writes nothing where an item has no column nor row', () => {
    const places = ['belt', 'corpse', 'golem', 'cursor', 'other', 'stash-runes', 'stash-gems', 'stash-materials']
    expect(places.map((l) => itemPlace(at(l, 0, 0)))).toEqual(Array(8).fill(''))
  })

  it('in French', () => {
    store.status = { language: 'fr' } as Status
    expect(itemPlace(at('inventory', 0, 2))).toBe('colonne 1, ligne 3')
    expect(itemPlace(at('mercenary', 4, 0))).toBe('Main droite')
  })
})
