import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { api, ApiError, type BufferedItem, type BufferView, type ItemRecord, type Status } from './api'
import { bufferEntryOf, followBuffer, moveBuffer, toggleBuffer } from './moveBuffer'
import { clearPicks, isPicked, togglePick } from './selection'
import { store } from './store'

/** the charm of Azula, in her inventory */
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

describe('item in the buffer, by its id', { tags: ['unit'] }, () => {
  it('gives the item of the buffer that has this id, where it is now', () => {
    moveBuffer.entries = [ENTRY]
    expect(bufferEntryOf('/Azula#4')).toEqual(ENTRY)
    expect(bufferEntryOf('/Azula#5')).toBeUndefined()
  })
})

describe('button of the buffer: putting or removing an item', { tags: ['unit'] }, () => {
  it('puts an item missing from the buffer, applies the view received and confirms it with a toast', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(view({ entries: [ENTRY] }))
    await toggleBuffer(CHARM)
    expect(add).toHaveBeenCalledWith('/Azula#4')
    expect(moveBuffer.entries).toEqual([ENTRY])
    expect(toasts()).toEqual([['ok', 'Ruby Small Charm put in the buffer']])
  })

  it('confirms it in French', async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'addToBuffer').mockResolvedValue(view({ entries: [ENTRY] }))
    await toggleBuffer(CHARM)
    expect(toasts()).toEqual([['ok', 'Objet mis dans le tampon : Ruby Small Charm']])
  })

  it('keeps the item picked for "Move to…" ticked: the buffer and the selection are independent', async () => {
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

  it('says in an error toast why the item does not go in, and names it', async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(
      new ApiError(409, 'SOURCE_NOT_ALLOWED', 'Items cannot leave the belt.'),
    )
    await toggleBuffer(CHARM)
    expect(toasts()).toEqual([['error', 'Ruby Small Charm: Items cannot leave the belt.']])
    expect(moveBuffer.entries).toEqual([])
  })

  it('removes from the buffer, by its reference, an item that is already there, without a toast', async () => {
    moveBuffer.entries = [ENTRY]
    const add = vi.spyOn(api, 'addToBuffer')
    const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(view())
    await toggleBuffer(CHARM)
    expect(remove).toHaveBeenCalledWith(ENTRY.reference)
    expect(add).not.toHaveBeenCalled()
    expect(moveBuffer.entries).toEqual([])
    expect(toasts()).toEqual([])
  })

  it('says in an error toast why the item does not leave the buffer, and names it', async () => {
    moveBuffer.entries = [ENTRY]
    vi.spyOn(api, 'removeFromBuffer').mockRejectedValue(
      new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'),
    )
    await toggleBuffer(CHARM)
    expect(toasts()).toEqual([['error', 'Ruby Small Charm: This reference is not in the buffer.']])
    expect(moveBuffer.entries).toEqual([ENTRY])
  })
})

describe('reading of the buffer by the views that show it', { tags: ['component'] }, () => {
  /** view that follows the buffer */
  const Follower = defineComponent({
    setup() {
      followBuffer()
      return () => h('div')
    },
  })

  it('reads the buffer when each view opens', async () => {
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

  it('reads it again only once when the saves change, however many views are open', async () => {
    const read = vi.spyOn(api, 'buffer').mockResolvedValue(view())
    const views = [mount(Follower), mount(Follower), mount(Follower)]
    await flushPromises()
    read.mockClear()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    for (const v of views) v.unmount()
  })

  it('no longer reads it once all the views are closed', async () => {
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
