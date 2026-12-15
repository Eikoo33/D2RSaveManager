import { afterEach, describe, expect, it, vi } from 'vitest'
import type { ItemRecord } from './api'
import { endItemDrag, itemDrag, startRecordDrag } from './itemDrag'

const record = (item: object) => ({ id: 'c1:7', item }) as ItemRecord

function dragEvent() {
  const dataTransfer = { setData: vi.fn(), effectAllowed: 'all' }
  return { event: { dataTransfer } as unknown as DragEvent, dataTransfer }
}

describe("glisser d'un objet lu", () => {
  afterEach(endItemDrag)

  it("saisit l'objet avec son id, sa taille d'inventaire et ses emplacements d'équipement", () => {
    const { event, dataTransfer } = dragEvent()
    startRecordDrag(event, record({ invWidth: 2, invHeight: 3, equipSlots: [4, 5] }))
    expect(dataTransfer.setData).toHaveBeenCalledWith('text/plain', 'c1:7')
    expect(dataTransfer.effectAllowed).toBe('move')
    expect(itemDrag.item).toEqual({ id: 'c1:7', width: 2, height: 3, equipSlots: [4, 5] })
  })

  it("donne une case à l'objet de taille inconnue", () => {
    startRecordDrag(dragEvent().event, record({ invWidth: null, invHeight: null, equipSlots: [] }))
    expect(itemDrag.item).toEqual({ id: 'c1:7', width: 1, height: 1, equipSlots: [] })
  })
})
