/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { FavouriteLastSeen, ItemRecord, Status } from './api'
import { locationLabel, ownerLabel, recordPlace } from './ownerLabel'
import { store } from './store'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})
afterEach(() => {
  store.status = null
})

describe('name of an owner in the lists', () => {
  it('gives the name alone of an active owner', () => {
    expect(ownerLabel({ name: 'Sorcia', folder: '', archived: false })).toBe('Sorcia')
  })

  it('adds the archive folder of an archived owner', () => {
    expect(ownerLabel({ name: 'Sorcia', folder: 'saison-1', archived: true })).toBe('Sorcia (saison-1)')
  })
})

describe('name of a location, from its key', () => {
  it('names the groups of the sheet', () => {
    const keys = ['inventory', 'stash', 'cube', 'belt', 'mercenary', 'corpse', 'golem', 'cursor', 'other']
    expect(keys.map((k) => locationLabel(k, 0))).toEqual([
      'Inventory',
      'Personal stash',
      'Horadric Cube',
      'Belt',
      'Mercenary',
      'Corpse',
      'Iron Golem',
      'Cursor',
      'Other',
    ])
  })

  it('names the tabs of a shared stash', () => {
    const keys = ['stash-tab-1', 'stash-tab-12', 'stash-runes', 'stash-gems', 'stash-materials']
    expect(keys.map((k) => locationLabel(k, 0))).toEqual(['Tab 1', 'Tab 12', 'Runes', 'Gems', 'Materials'])
  })

  it('names the equipment slot by its number', () => {
    expect([1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((x) => locationLabel('equipped', x))).toEqual([
      'Equipment — Head',
      'Equipment — Amulet',
      'Equipment — Body armor',
      'Equipment — Right hand',
      'Equipment — Left hand',
      'Equipment — Right ring',
      'Equipment — Left ring',
      'Equipment — Belt',
      'Equipment — Boots',
      'Equipment — Gloves',
    ])
  })

  it('names the hands of the weapon set II, in both languages', () => {
    expect([11, 12].map((x) => locationLabel('equipped', x))).toEqual([
      'Equipment — Right hand (weapon set II)',
      'Equipment — Left hand (weapon set II)',
    ])
    store.status = { language: 'fr' } as Status
    expect(locationLabel('equipped', 11)).toBe("Équipement — Main droite (jeu d'armes II)")
  })

  it('names the equipment only for a number outside the game (damaged file)', () => {
    expect([0, 13].map((x) => locationLabel('equipped', x))).toEqual(['Equipment', 'Equipment'])
  })
})

describe('place of an item read', () => {
  const rec = (over: Partial<ItemRecord>) =>
    ({ ownerName: 'Lydia', folder: '', archived: false, location: 'inventory', x: 0, ...over }) as ItemRecord

  it('gives the owner then the place', () => {
    expect(recordPlace(rec({}))).toBe('Lydia · Inventory')
  })

  it('names the archive folder of an archived owner', () => {
    expect(recordPlace(rec({ folder: 'Archive', archived: true }))).toBe('Lydia (Archive) · Inventory')
  })

  it('gives the same text for the last place where a favourite was seen', () => {
    const seen: FavouriteLastSeen = {
      ownerType: 'character',
      ownerId: 'Season 1/Lydia',
      ownerName: 'Lydia',
      folder: 'Season 1',
      archived: true,
      location: 'equipped',
      x: 10,
      y: 0,
    }
    expect(recordPlace(seen)).toBe('Lydia (Season 1) · Equipment — Gloves')
  })
})
