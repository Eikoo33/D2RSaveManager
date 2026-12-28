/** @module-tag unit */
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { ItemRecord } from './api'
import { endItemDrag, itemDrag, startRecordDrag } from './itemDrag'

const record = (item: object, compact = false) => ({ id: 'c1:7', ownerId: '/Azula', compact, item }) as ItemRecord

function dragEvent() {
  const dataTransfer = { setData: vi.fn(), effectAllowed: 'all' }
  return { event: { dataTransfer } as unknown as DragEvent, dataTransfer }
}

describe('drag of a read item', () => {
  afterEach(endItemDrag)

  it('takes the item with its id, its inventory size and its equipment slots', () => {
    const { event, dataTransfer } = dragEvent()
    startRecordDrag(event, record({ invWidth: 2, invHeight: 3, equipSlots: [4, 5] }))
    expect(dataTransfer.setData).toHaveBeenCalledWith('text/plain', 'c1:7')
    expect(dataTransfer.effectAllowed).toBe('move')
    expect(itemDrag.item).toEqual({ id: 'c1:7', width: 2, height: 3, equipSlots: [4, 5], stayIn: null })
  })

  it('gives one cell to the item of unknown size', () => {
    startRecordDrag(dragEvent().event, record({ invWidth: null, invHeight: null, equipSlots: [] }))
    expect(itemDrag.item).toEqual({ id: 'c1:7', width: 1, height: 1, equipSlots: [], stayIn: null })
  })

  it('keeps the owner of a compact item, which does not leave its file', () => {
    startRecordDrag(dragEvent().event, record({ invWidth: 1, invHeight: 1, equipSlots: [] }, true))
    expect(itemDrag.item?.stayIn).toBe('/Azula')
  })
})
