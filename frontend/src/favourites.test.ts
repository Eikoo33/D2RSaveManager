import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import {
  api,
  ApiError,
  type BufferedItem,
  type FavouriteItem,
  type FavouritesBufferResult,
  type FavouritesView,
  type ItemRecord,
  type Status,
} from './api'
import {
  addToFavouriteList,
  addToList,
  createFavouriteList,
  createList,
  deleteList,
  favourites,
  favouritesToBuffer,
  followFavourites,
  itemCount,
  listNames,
  listsOf,
  outcomeParts,
  putBackInList,
  removeFromList,
  renameList,
  toggleFavourite,
} from './favourites'
import { moveBuffer } from './moveBuffer'
import { store } from './store'

const toasts = () => store.toasts.map((t) => [t.kind, t.text])

/** item of a list, with the items of the last scan that have its identifier */
const entry = (id: string, ...copies: string[]): FavouriteItem =>
  ({ id, name: `Item ${id}`, copies: copies.map((c) => ({ id: c }) as ItemRecord), lastSeen: null }) as FavouriteItem
/** the ring of Shael, whose identifier is held by two items (copy made outside the application) */
const RING = entry('1a2b3c4d', '/Shael.d2s#1a2b3c4d', '/Mule.d2s#1a2b3c4d')
const VIEW: FavouritesView = {
  lists: [
    { name: 'Build', entries: [entry('0000beef', '0000beef'), RING] },
    { name: 'Runes', entries: [RING] },
    { name: 'Empty', entries: [] },
  ],
}

/** view that follows the favourites */
const Follower = defineComponent({
  setup() {
    followFavourites()
    return () => h('div')
  },
})

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  store.toasts.splice(0)
  favourites.lists = []
})

describe('reading of the favourites by the views that show them', { tags: ['component'] }, () => {
  it('reads the lists when a view opens: their names, and the lists of each copy of an item', async () => {
    const read = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    const view = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    expect(listNames()).toEqual(['Build', 'Runes', 'Empty'])
    expect(listsOf('/Mule.d2s#1a2b3c4d')).toEqual(['Build', 'Runes'])
    expect(listsOf('/Shael.d2s#1a2b3c4d')).toEqual(['Build', 'Runes'])
    expect(listsOf('0000beef')).toEqual(['Build'])
    expect(listsOf('00000000')).toEqual([])
    view.unmount()
  })

  it('reads them only when the first view opens, then when one opens after all were closed', async () => {
    const read = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    const first = mount(Follower)
    const second = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    first.unmount()
    const third = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    second.unmount()
    third.unmount()
    const again = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    again.unmount()
  })

  it('reads them again once when the saves change, however many views are open', async () => {
    const read = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    const first = mount(Follower)
    const second = mount(Follower)
    await flushPromises()
    read.mockClear()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    first.unmount()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    second.unmount()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
  })
  it('shows a failure of the reading in an error toast and keeps the lists', async () => {
    favourites.lists = VIEW.lists
    vi.spyOn(api, 'favourites').mockRejectedValue(new ApiError(500, 'IO', 'Unreadable folder'))
    const view = mount(Follower)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Unreadable folder']])
    expect(favourites.loadError).toBe('Unreadable folder')
    expect(favourites.lists).toEqual(VIEW.lists)
    view.unmount()
  })
})

describe('number of items of a list', { tags: ['unit'] }, () => {
  it.each([
    ['en', ['2 items', '1 item', '0 items']],
    ['fr', ['2 objets', '1 objet', '0 objet']],
  ])('is written with its word, singular or plural, in %s', (language, texts) => {
    store.status = { language } as Status
    expect(VIEW.lists.map(itemCount)).toEqual(texts)
  })
})

describe('adding and removing an item of a list', { tags: ['unit'] }, () => {
  /** a copy of the ring, on the row of the mule */
  const record = { id: '/Mule.d2s#1a2b3c4d', item: { name: 'Ring' } } as ItemRecord

  it('adds the item by its id and applies the lists received', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    await toggleFavourite('Runes', record, true)
    expect(add).toHaveBeenCalledWith('Runes', '/Mule.d2s#1a2b3c4d')
    expect(listsOf('/Mule.d2s#1a2b3c4d')).toEqual(['Build', 'Runes'])
  })
  it('removes the item by the game identifier of the item of the list that has this copy', async () => {
    favourites.lists = VIEW.lists
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [VIEW.lists[0]] })
    await toggleFavourite('Runes', record, false)
    expect(remove).toHaveBeenCalledWith('Runes', '1a2b3c4d')
    expect(listNames()).toEqual(['Build'])
  })
  it('shows the refusal of the backend in an error toast and keeps the lists', async () => {
    favourites.lists = VIEW.lists
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(409, 'COMPACT_ITEM_NOT_FAVOURITE', 'Compact item'))
    await toggleFavourite('Empty', record, true)
    expect(toasts()).toEqual([['error', 'Compact item']])
    expect(favourites.lists).toEqual(VIEW.lists)
  })
})

describe('creation of a list', { tags: ['unit'] }, () => {
  const record = { id: '/Mule.d2s#1a2b3c4d', item: { name: 'Ring' } } as ItemRecord

  it('creates the list, then adds the item of the row to it', async () => {
    const created = { lists: [...VIEW.lists, { name: 'New', entries: [] }] }
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(created)
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: [{ name: 'New', entries: [RING] }] })
    await createFavouriteList('New', record)
    expect(create).toHaveBeenCalledWith('New')
    expect(add).toHaveBeenCalledWith('New', '/Mule.d2s#1a2b3c4d')
    expect(create.mock.invocationCallOrder[0]).toBeLessThan(add.mock.invocationCallOrder[0])
    expect(listsOf('/Mule.d2s#1a2b3c4d')).toEqual(['New'])
  })
  it('creates an empty list when no item is given', async () => {
    vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [{ name: 'New', entries: [] }] })
    const add = vi.spyOn(api, 'addFavourite')
    await createFavouriteList('New')
    expect(add).not.toHaveBeenCalled()
    expect(listNames()).toEqual(['New'])
  })
  it('shows a refused name in an error toast, without adding anything', async () => {
    const taken = new ApiError(409, 'FAVOURITE_LIST_EXISTS', 'List already there')
    vi.spyOn(api, 'createFavouriteList').mockRejectedValue(taken)
    const add = vi.spyOn(api, 'addFavourite')
    await createFavouriteList('runes', record)
    expect(toasts()).toEqual([['error', 'List already there']])
    expect(add).not.toHaveBeenCalled()
  })
})

describe('adding the selected items to a list', { tags: ['unit'] }, () => {
  const record = (id: string, name: string, compact = false) => ({ id, item: { name }, compact }) as ItemRecord
  const SHAKO = record('/Bob.d2s#0000beef', 'Shako')
  const RING_MULE = record('/Mule.d2s#1a2b3c4d', 'Ring')
  const RING_SHAEL = record('/Shael.d2s#1a2b3c4d', 'Ring')
  const BER = record('/Bob.d2s#2', 'Ber Rune', true)

  it('adds one by one the items that are not in it, then sums up what became of each one', async () => {
    favourites.lists = [{ name: 'Runes', entries: [] }]
    const add = vi
      .spyOn(api, 'addFavourite')
      .mockResolvedValueOnce({ lists: [{ name: 'Runes', entries: [RING] }] })
      .mockResolvedValueOnce({ lists: [{ name: 'Runes', entries: [RING, entry('0000beef', '/Bob.d2s#0000beef')] }] })
    await addToFavouriteList('Runes', [RING_MULE, BER, RING_SHAEL, SHAKO])
    expect(add.mock.calls).toEqual([
      ['Runes', '/Mule.d2s#1a2b3c4d'],
      ['Runes', '/Bob.d2s#0000beef'],
    ])
    expect(listsOf('/Bob.d2s#0000beef')).toEqual(['Runes'])
    expect(toasts()).toEqual([
      ['ok', 'Added to Runes: Ring, Shako. Already in the list: Ring. Cannot be a favourite: Ber Rune.'],
    ])
  })
  it('adds nothing when each item is already in it or cannot be a favourite: the toast informs', async () => {
    store.status = { language: 'fr' } as Status
    favourites.lists = VIEW.lists
    const add = vi.spyOn(api, 'addFavourite')
    await addToFavouriteList('Runes', [RING_MULE, BER])
    expect(add).not.toHaveBeenCalled()
    expect(toasts()).toEqual([['info', 'Déjà dans la liste : Ring. Ne peut pas être un favori : Ber Rune.']])
  })
  it('creates the list first when asked, then adds the items to it', async () => {
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [{ name: 'New', entries: [] }] })
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: [{ name: 'New', entries: [RING] }] })
    await addToFavouriteList('New', [RING_MULE], true)
    expect(create).toHaveBeenCalledWith('New')
    expect(add).toHaveBeenCalledWith('New', '/Mule.d2s#1a2b3c4d')
    expect(create.mock.invocationCallOrder[0]).toBeLessThan(add.mock.invocationCallOrder[0])
    expect(toasts()).toEqual([['ok', 'Added to New: Ring.']])
  })
  it('stops at the first refusal of the backend: an error toast, without a summary', async () => {
    favourites.lists = [{ name: 'Runes', entries: [] }]
    const add = vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'Item not found'))
    await addToFavouriteList('Runes', [SHAKO, RING_MULE])
    expect(add).toHaveBeenCalledOnce()
    expect(toasts()).toEqual([['error', 'Item not found']])
  })
  it('adds nothing to a list whose creation is refused', async () => {
    const taken = new ApiError(409, 'FAVOURITE_LIST_EXISTS', 'List already there')
    vi.spyOn(api, 'createFavouriteList').mockRejectedValue(taken)
    const add = vi.spyOn(api, 'addFavourite')
    await addToFavouriteList('runes', [SHAKO], true)
    expect(add).not.toHaveBeenCalled()
    expect(toasts()).toEqual([['error', 'List already there']])
  })
})

describe('changes of the lists that throw their refusal (Favourites sub-tab)', { tags: ['unit'] }, () => {
  const refused = new ApiError(409, 'FAVOURITE_LIST_EXISTS', 'List already there')
  const AFTER: FavouritesView = { lists: [{ name: 'Gear', entries: [RING] }] }

  it('apply the lists received, each one by its route', async () => {
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(AFTER)
    const rename = vi.spyOn(api, 'renameFavouriteList').mockResolvedValue(AFTER)
    const remove = vi.spyOn(api, 'deleteFavouriteList').mockResolvedValue(AFTER)
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(AFTER)
    const take = vi.spyOn(api, 'removeFavourite').mockResolvedValue(AFTER)
    for (const [change, spy, args] of [
      [() => createList('Gear'), create, ['Gear']],
      [() => renameList('Build', 'Gear'), rename, ['Build', 'Gear']],
      [() => deleteList('Build'), remove, ['Build']],
      [() => addToList('Gear', '/Mule.d2s#1a2b3c4d'), add, ['Gear', '/Mule.d2s#1a2b3c4d']],
      [() => putBackInList('Gear', '/Mule.d2s#1a2b3c4d', 0), add, ['Gear', '/Mule.d2s#1a2b3c4d', 0]],
      [() => removeFromList('Gear', '1a2b3c4d'), take, ['Gear', '1a2b3c4d']],
    ] as const) {
      favourites.lists = VIEW.lists
      await change()
      expect(spy).toHaveBeenCalledWith(...args)
      expect(listNames()).toEqual(['Gear'])
    }
    expect(toasts()).toEqual([])
  })
  it('throw the refusal of the backend, without a toast, and keep the lists', async () => {
    favourites.lists = VIEW.lists
    vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(refused)
    await expect(renameList('Build', 'Runes')).rejects.toBe(refused)
    expect(toasts()).toEqual([])
    expect(favourites.lists).toEqual(VIEW.lists)
  })
})

describe('putting a list in the buffer', { tags: ['unit'] }, () => {
  const buffered = { reference: 'ref|ring', name: 'Ring', itemId: '/Mule.d2s#1a2b3c4d' } as BufferedItem
  const result = (over: Partial<FavouritesBufferResult>): FavouritesBufferResult => ({
    favourites: { lists: [{ name: 'Runes', entries: [RING] }] },
    buffer: { entries: [buffered], removed: [], unverified: [] },
    added: [],
    alreadyInBuffer: [],
    notFound: [],
    firstCopyOnly: [],
    ...over,
  })
  beforeEach(() => {
    moveBuffer.entries = []
    moveBuffer.notices = []
  })

  it('shows the new buffer, applies the lists received, and gives what became of the items', async () => {
    favourites.lists = VIEW.lists
    const put = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue(
      result({
        added: ['Ring', 'Shako'],
        alreadyInBuffer: ['Arachnid Mesh'],
        notFound: ['Bul-Kathos Wedding Band'],
        firstCopyOnly: ['Shako'],
      }),
    )
    const outcome = await favouritesToBuffer('Runes', ['1a2b3c4d', '0badc0de'])
    expect(put).toHaveBeenCalledWith('Runes', ['1a2b3c4d', '0badc0de'])
    expect(moveBuffer.entries).toEqual([buffered])
    expect(listNames()).toEqual(['Runes'])
    expect(outcomeParts(outcome)).toEqual([
      { kind: 'added', key: 'favourites.added', names: ['Ring', 'Shako'] },
      { kind: 'alreadyInBuffer', key: 'favourites.alreadyInBuffer', names: ['Arachnid Mesh'] },
      { kind: 'notFound', key: 'favourites.notFoundNames', names: ['Bul-Kathos Wedding Band'] },
      { kind: 'firstCopyOnly', key: 'favourites.firstCopyOnly', names: ['Shako'] },
    ])
    expect(toasts()).toEqual([])
  })
  it('gives only the parts that name an item', async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue(result({ notFound: ['Bul-Kathos Wedding Band'] }))
    expect(outcomeParts(await favouritesToBuffer('Runes', ['deadbeef'])).map((p) => p.kind)).toEqual(['notFound'])
  })
  it('throws the refusal of the backend, without a toast, and keeps the lists', async () => {
    favourites.lists = VIEW.lists
    const refused = new ApiError(404, 'FAVOURITE_LIST_NOT_FOUND', 'Unknown list')
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(refused)
    await expect(favouritesToBuffer('Runes', ['deadbeef'])).rejects.toBe(refused)
    expect(toasts()).toEqual([])
    expect(favourites.lists).toEqual(VIEW.lists)
  })
})
