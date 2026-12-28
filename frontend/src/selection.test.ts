/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import {
  clearPicks,
  isPickable,
  isPicked,
  pickCount,
  pickedItems,
  prunePicks,
  togglePick,
  unpick,
} from './selection'

/** item of an owner, at a location */
const rec = (id: string, location = 'inventory', ownerId = '/Azula') => ({ id, location, ownerId }) as ItemRecord

beforeEach(clearPicks)

describe('items that can be picked for a move', () => {
  it.each(['equipped', 'mercenary', 'inventory', 'stash', 'cube', 'stash-tab-1', 'stash-tab-12'])(
    'an item of "%s" can be picked',
    (location) => {
      expect(isPickable(rec('a', location))).toBe(true)
    },
  )

  it.each(['belt', 'corpse', 'golem', 'cursor', 'other', 'stash-runes', 'stash-gems', 'stash-materials'])(
    'an item of "%s" cannot be picked',
    (location) => {
      expect(isPickable(rec('a', location))).toBe(false)
    },
  )
})

describe('selection of the items to move', () => {
  it('picks an item, then removes it on the second call', () => {
    togglePick(rec('/Azula#1'))
    expect(isPicked('/Azula#1')).toBe(true)
    expect(isPicked('/Azula#2')).toBe(false)
    expect(pickCount()).toBe(1)

    togglePick(rec('/Azula#1'))
    expect(isPicked('/Azula#1')).toBe(false)
    expect(pickCount()).toBe(0)
  })

  it('keeps items of several owners, and empties at once', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Bob#4', 'stash', '/Bob'))
    expect(pickCount()).toBe(2)

    clearPicks()
    expect(pickCount()).toBe(0)
    expect(isPicked('/Bob#4')).toBe(false)
  })
})

describe('picked items, to move them', () => {
  it('gives them back in the order in which they were picked, as they were picked', () => {
    const shako = rec('/Bob#4', 'stash', '/Bob')
    const ring = rec('/Azula#1')
    togglePick(shako)
    togglePick(ring)

    expect(pickedItems()).toEqual([shako, ring])
  })

  it('removes a single one, without touching the others', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Azula#2'))

    unpick('/Azula#1')

    expect(isPicked('/Azula#1')).toBe(false)
    expect(pickedItems().map((r) => r.id)).toEqual(['/Azula#2'])
  })
})

describe('selection after a reload', () => {
  it('empties entirely if a picked item of the reloaded owner has disappeared', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Azula#2'))
    togglePick(rec('/Bob#4', 'stash', '/Bob'))

    prunePicks('/Azula', [rec('/Azula#1')])

    expect(pickCount()).toBe(0)
  })

  it('stays as it is if the picked items of the reloaded owner are still there', () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Bob#4', 'stash', '/Bob'))

    prunePicks('/Azula', [rec('/Azula#1'), rec('/Azula#2')])

    expect(isPicked('/Azula#1')).toBe(true)
    expect(isPicked('/Bob#4')).toBe(true)
  })

  it('only looks at the picked items of the reloaded owner', () => {
    togglePick(rec('/Bob#4', 'stash', '/Bob'))

    prunePicks('/Azula', [])

    expect(isPicked('/Bob#4')).toBe(true)
  })
})
