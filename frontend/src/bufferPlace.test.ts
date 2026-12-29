/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { BufferedItem, CharacterInfo } from './api'
import { bufferPlace } from './bufferPlace'

describe('place of an item of the buffer', () => {
  it('gives the class of its owner by its identifier, null until the characters are read', () => {
    const entry = { ownerId: 'Lydia', location: 'inventory' } as BufferedItem
    const lydia = { id: 'Lydia', name: 'Lydia', className: 'Amazone', classId: 0 } as CharacterInfo
    expect(bufferPlace(entry, [lydia], []).ownerClassId).toBe(0)
    expect(bufferPlace(entry, [], []).ownerClassId).toBeNull()
  })
})
