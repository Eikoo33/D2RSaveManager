import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { api, ApiError, type BufferedItem, type BufferView, type ItemRecord, type Status } from './api'
import { bufferEntryOf, followBuffer, moveBuffer, toggleBuffer } from './moveBuffer'
import { clearPicks, isPicked, togglePick } from './selection'
import { store } from './store'

/** la charme d'Azula, dans son inventaire */
const CHARM = {
  id: '/Azula#4',
  item: { name: 'Ruby Small Charm' },
  ownerId: '/Azula',
  location: 'inventory',
} as ItemRecord
const ENTRY: BufferedItem = {
  reference: '/Azula.d2s|character|1012-1034|4104371330|e83120aeac99aa76',
  name: 'Ruby Small Charm',
  itemId: '/Azula#4',
  ownerId: '/Azula',
  folder: '',
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 2,
  y: 0,
  invWidth: 1,
  invHeight: 1,
  equipSlots: [],
  contentHash: 'e83120aeac99aa76',
  duplicateId: false,
  item: CHARM.item,
}
const view = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  store.toasts.splice(0)
  moveBuffer.entries = []
  moveBuffer.unverified = []
  moveBuffer.notices = []
  moveBuffer.loadError = null
  clearPicks()
})

describe("objet dans le tampon, d'après son id", () => {
  it("donne l'objet du tampon qui a cet id, là où il est maintenant", () => {
    moveBuffer.entries = [ENTRY]
    expect(bufferEntryOf('/Azula#4')).toEqual(ENTRY)
    expect(bufferEntryOf('/Azula#5')).toBeUndefined()
  })
})

describe('bouton du tampon : mettre ou retirer un objet', () => {
  it("met un objet absent du tampon, applique la vue reçue et le confirme d'un toast", async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(view({ entries: [ENTRY] }))
    await toggleBuffer(CHARM)
    expect(add).toHaveBeenCalledWith('/Azula#4')
    expect(moveBuffer.entries).toEqual([ENTRY])
    expect(toasts()).toEqual([['ok', 'Ruby Small Charm put in the buffer']])
  })

  it("le confirme en français", async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'addToBuffer').mockResolvedValue(view({ entries: [ENTRY] }))
    await toggleBuffer(CHARM)
    expect(toasts()).toEqual([['ok', 'Objet mis dans le tampon : Ruby Small Charm']])
  })

  it("garde cochée l'objet choisi pour « Move to… » : le tampon et la sélection sont indépendants", async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(view({ entries: [ENTRY] }))
    const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(view())
    togglePick(CHARM)
    await toggleBuffer(CHARM)
    expect(add).toHaveBeenCalledOnce()
    expect(isPicked('/Azula#4')).toBe(true)
    await toggleBuffer(CHARM)
    expect(remove).toHaveBeenCalledOnce()
    expect(isPicked('/Azula#4')).toBe(true)
  })

  it("dit dans un toast d'erreur pourquoi l'objet n'entre pas, en le nommant", async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(
      new ApiError(409, 'SOURCE_NOT_ALLOWED', 'Items cannot leave the belt.'),
    )
    await toggleBuffer(CHARM)
    expect(toasts()).toEqual([['error', 'Ruby Small Charm: Items cannot leave the belt.']])
    expect(moveBuffer.entries).toEqual([])
  })

  it('retire du tampon, par sa référence, un objet qui y est déjà, sans toast', async () => {
    moveBuffer.entries = [ENTRY]
    const add = vi.spyOn(api, 'addToBuffer')
    const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(view())
    await toggleBuffer(CHARM)
    expect(remove).toHaveBeenCalledWith(ENTRY.reference)
    expect(add).not.toHaveBeenCalled()
    expect(moveBuffer.entries).toEqual([])
    expect(toasts()).toEqual([])
  })

  it("dit dans un toast d'erreur pourquoi l'objet ne sort pas du tampon, en le nommant", async () => {
    moveBuffer.entries = [ENTRY]
    vi.spyOn(api, 'removeFromBuffer').mockRejectedValue(
      new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'),
    )
    await toggleBuffer(CHARM)
    expect(toasts()).toEqual([['error', 'Ruby Small Charm: This reference is not in the buffer.']])
    expect(moveBuffer.entries).toEqual([ENTRY])
  })
})

describe('lecture du tampon par les vues qui le montrent', () => {
  /** vue qui suit le tampon */
  const Follower = defineComponent({
    setup() {
      followBuffer()
      return () => h('div')
    },
  })

  it("lit le tampon à l'ouverture de chaque vue", async () => {
    const read = vi.spyOn(api, 'buffer').mockResolvedValue(view({ entries: [ENTRY] }))
    const first = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    expect(moveBuffer.entries).toEqual([ENTRY])
    const second = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    first.unmount()
    second.unmount()
  })

  it('le relit une seule fois quand les sauvegardes changent, quel que soit le nombre de vues ouvertes', async () => {
    const read = vi.spyOn(api, 'buffer').mockResolvedValue(view())
    const views = [mount(Follower), mount(Follower), mount(Follower)]
    await flushPromises()
    read.mockClear()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    for (const v of views) v.unmount()
  })

  it('ne le relit plus quand toutes les vues sont fermées', async () => {
    const read = vi.spyOn(api, 'buffer').mockResolvedValue(view())
    const first = mount(Follower)
    const second = mount(Follower)
    await flushPromises()
    first.unmount()
    read.mockClear()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    second.unmount()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
  })
})
