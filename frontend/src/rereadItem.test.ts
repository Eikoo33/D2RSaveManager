/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { ItemRecord } from './api'
import { rereadItem } from './rereadItem'

const record = (over: Partial<ItemRecord> = {}) =>
  ({
    id: '1a2b3c4d',
    ownerId: '/Azula',
    location: 'stash',
    x: 2,
    y: 3,
    contentHash: 'aaaa',
    ...over,
  }) as ItemRecord

describe('item found again in a new read of its owner', () => {
  it('follows a game identifier, even moved or changed', () => {
    const moved = record({ location: 'inventory', x: 0, y: 0, contentHash: 'bbbb' })
    const other = record({ id: '99999999' })
    expect(rereadItem(record(), [other, moved])).toBe(moved)
  })

  it.each([
    ['a compact item whose number has changed', '/Azula#4', '/Azula#5'],
    ['an identifier now held by another save too', '1a2b3c4d', '/Azula#1a2b3c4d'],
    ['an identifier that no other save holds any more', '/Azula#1a2b3c4d', '1a2b3c4d'],
  ])('finds at its place, by its content, %s', (_, before, after) => {
    const now = record({ id: after })
    // the old number now names another item
    const other = record({ id: before.includes('#') ? before : '99999999', x: 5, contentHash: 'cccc' })
    expect(rereadItem(record({ id: before }), [other, now])).toBe(now)
  })

  it.each([
    ['its number names an item of another content', { contentHash: 'bbbb' }],
    ['it has moved to another location', { location: 'cube' }],
    ['it has moved to another column', { x: 4 }],
    ['it has moved to another row', { y: 4 }],
  ])('does not find an item without a game identifier when %s', (_, over) => {
    const before = record({ id: '/Azula#4' })
    expect(rereadItem(before, [{ ...before, ...over }])).toBeUndefined()
  })

  it('does not find the item of another owner', () => {
    expect(rereadItem(record(), [record({ ownerId: '/Bob' })])).toBeUndefined()
  })
})
