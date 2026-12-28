/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord, Status } from './api'
import { copyDifferences } from './copyDifferences'
import { store } from './store'

const copy = (id: string, properties: string[], item: Partial<DescribedItem> = {}) =>
  ({ id, item: { defense: null, properties, ...item } }) as ItemRecord

const differences = (...copies: ItemRecord[]) => Object.fromEntries(copyDifferences(copies))

beforeEach(() => {
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
})

describe('lines that differ between the copies of a group', () => {
  it('keeps, in the order of the item, the properties that are not on every copy', () => {
    expect(
      differences(
        copy('a', ['Level 12 Aura', '+35% Faster Cast Rate', '+2 to Critical Strike']),
        copy('b', ['Level 15 Aura', '+35% Faster Cast Rate', '+4 to Critical Strike']),
      ),
    ).toEqual({ a: ['Level 12 Aura', '+2 to Critical Strike'], b: ['Level 15 Aura', '+4 to Critical Strike'] })
  })

  it('keeps a line that a single copy does not have, on the copies that have it', () => {
    expect(differences(copy('a', ['Socketed']), copy('b', ['Socketed']), copy('c', []))).toEqual({
      a: ['Socketed'],
      b: ['Socketed'],
      c: [],
    })
  })

  it('has no line for identical copies, whatever the order of their properties', () => {
    expect(differences(copy('a', ['x', 'y'], { defense: 98 }), copy('b', ['y', 'x'], { defense: 98 }))).toEqual({
      a: [],
      b: [],
    })
  })

  it('writes a different defense first, in the language of the items', () => {
    expect(differences(copy('a', ['x'], { defense: 141 }), copy('b', ['y'], { defense: 98 }))).toEqual({
      a: ['Defense: 141', 'x'],
      b: ['Defense: 98', 'y'],
    })
  })

  it('writes the defense of the only copy that has one', () => {
    expect(differences(copy('a', [], { defense: 0 }), copy('b', []))).toEqual({ a: ['Defense: 0'], b: [] })
  })

  it('ignores the durability and the requirements', () => {
    expect(
      differences(
        copy('a', [], { durability: 12, maxDurability: 33, levelReq: 59, strengthReq: 155, dexterityReq: 93 }),
        copy('b', [], { durability: 20, maxDurability: 40, levelReq: 62, strengthReq: 103, dexterityReq: 40 }),
      ),
    ).toEqual({ a: [], b: [] })
  })
})
