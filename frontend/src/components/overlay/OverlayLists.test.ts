/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterInfo,
  type FavouritesView,
  type GameMode,
  type ItemRecord,
  type StashInfo,
  type Status,
} from '../../api'
import { favourites } from '../../favourites'
import { entry, GRIP, list, page, RING, SHAKO, VIEW } from '../../favourites.fixture'
import { foundItems } from '../../foundItems'
import { stubIntersectionObserver } from '../../intersectionObserver.fixture'
import { moveBuffer } from '../../moveBuffer'
import { openCopiesList, openedCard, receiveOrder } from '../../overlayOrders'
import { overlayPanelView } from '../../overlayPanelView'
import { overlaySearch } from '../../overlaySearch'
import { store } from '../../store'
import OverlayPanel from './OverlayPanel.vue'

enableAutoUnmount(afterEach)

const buffered = (over: Partial<BufferedItem>): BufferedItem =>
  ({
    reference: 'r1',
    name: 'Venom Grip',
    itemId: '1a2b3c4d',
    ownerId: '/Eikar',
    folder: '',
    location: 'inventory',
    locationLabel: 'Inventory',
    x: 0,
    y: 0,
    item: GRIP.copies[0].item,
    ...over,
  }) as BufferedItem
const buffer = (entries: BufferedItem[], over: Partial<BufferView> = {}): BufferView => ({
  entries,
  removed: [],
  unverified: [],
  ...over,
})

let posted: unknown[]
/** opens the panel on a part of the view Lists */
async function open(part: 'favourites' | 'buffer') {
  Object.assign(overlayPanelView, { tab: 'lists', part })
  const w = mount(OverlayPanel, { attachTo: document.body })
  await flushPromises()
  posted.length = 0
  return w
}
const click = async (w: Pick<VueWrapper, 'get'>, selector: string) => {
  await w.get(selector).trigger('click')
  await flushPromises()
}
/** types in the field, and waits for the list to follow */
const type = async (w: VueWrapper, text: string) => {
  vi.useFakeTimers()
  await w.get('input').setValue(text)
  await vi.advanceTimersByTimeAsync(220)
  vi.useRealTimers()
}
const rows = (w: VueWrapper) => w.findAll('.list-row')
const names = (w: VueWrapper) => w.findAll('.list-row .item-name').map((name) => name.text())
const pressed = (w: VueWrapper) => w.findAll('.lists [aria-pressed="true"]').map((b) => b.text())
const errors = (w: VueWrapper) => w.findAll('.lists .error-text').map((e) => e.text())
const empty = (w: VueWrapper) => w.findAll('.lists .empty').map((e) => e.text())
/** owner and place of each copy of a row */
const places = (row: ReturnType<typeof rows>[number]) =>
  row.findAll('.where').map((where) => where.findAll('.owner, .badge, .place').map((e) => e.text()))
/** the backend answers its status, which the page reads regularly */
async function answerStatus() {
  store.status = { ...store.status! }
  await flushPromises()
}

beforeEach(() => {
  posted = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  const gameMode: GameMode = { gameKind: 'rotw', hardcore: false }
  store.status = {
    language: 'en',
    itemLanguage: 'en',
    muleRegex: '^Mule',
    gameMode,
    gameModes: [gameMode],
  } as Status
  store.offline = false
  Object.assign(overlaySearch, { q: '', filter: 'all', results: null, selected: null, error: '' })
  Object.assign(foundItems, { text: '', ids: null, awaited: false, error: null })
  store.revision++
  Object.assign(overlayPanelView, { tab: 'search', part: 'favourites', list: null })
  Object.assign(favourites, { lists: [], loadError: null })
  Object.assign(moveBuffer, { entries: [], unverified: [], notices: [], loadError: null })
  openCopiesList.value = null
  openedCard.value = null
  vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
  vi.spyOn(api, 'buffer').mockResolvedValue(buffer([buffered({})]))
  // the search behind the view follows the text too
  vi.spyOn(api, 'items').mockResolvedValue({ ...page([]), entries: [] })
  vi.spyOn(api, 'catalogue').mockResolvedValue([])
  vi.spyOn(api, 'characters').mockResolvedValue([
    { id: '/Eikar', name: 'Eikar', folder: '', archived: false },
    { id: '/MuleOne', name: 'MuleOne', folder: '', archived: false },
    { id: 'Old/Lydia', name: 'Lydia', folder: 'Old', archived: true },
  ] as CharacterInfo[])
  vi.spyOn(api, 'stashes').mockResolvedValue([{ id: 'softcore', name: 'Shared stash' }] as StashInfo[])
})
afterEach(() => vi.unstubAllGlobals())

describe('parts of the view Lists', () => {
  it('are the favourites and the move buffer, one at a time; the field keeps the keyboard', async () => {
    const w = await open('favourites')
    const parts = () => w.findAll('.parts button').map((b) => [b.text(), b.attributes('aria-pressed')])
    expect(parts()).toEqual([
      ['Favourites', 'true'],
      ['Move buffer', 'false'],
    ])
    await click(w, '.parts button:last-child')
    expect(parts()).toEqual([
      ['Favourites', 'false'],
      ['Move buffer', 'true'],
    ])
    expect(names(w)).toEqual(['Venom Grip'])
    expect(document.activeElement).toBe(w.get('input').element)
  })
})

describe('favourites in the overlay', () => {
  it('show the lists, and the items of the first one with the place of each copy', async () => {
    const w = await open('favourites')
    expect(w.findAll('.list-names button').map((b) => b.text())).toEqual(['Build', 'runes'])
    expect(pressed(w)).toEqual(['Favourites', 'Build'])
    expect(names(w)).toEqual(['Venom Grip', 'Harlequin Crest', 'Bul-Kathos Wedding Band'])
    const [grip, shako] = rows(w)
    expect(grip.get('.item-name').classes()).toContain('q-unique')
    expect(rows(w)[2].get('.base').text()).toBe('Demonhide Gloves')
    expect(grip.find('.type-icon').exists()).toBe(true)
    expect(places(grip)).toEqual([['Eikar', 'Personal stash']])
    expect(places(shako)).toEqual([
      ['Eikar', 'Personal stash'],
      ['Lydia', 'Archive', 'Personal stash'],
    ])
  })

  // the snapshot kept by the list is in the language of the day it was added, and does not know the runewords
  it('describe an item as its copy in the saves', async () => {
    const [copy] = GRIP.copies
    const item = { ...copy.item, name: 'Esprit', baseName: 'Monarque', quality: 'normal', runeword: true }
    const spirit = entry({ name: 'Spirit', quality: 'normal', copies: [{ ...copy, item }] })
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [spirit])] })
    const w = await open('favourites')
    expect(names(w)).toEqual(['Esprit'])
    expect(w.get('.list-row .item-name').classes()).toContain('q-runeword')
    expect(w.get('.list-row .base').text()).toBe('Monarque')
  })

  it('do not repeat a base that has the name of its item', async () => {
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [entry({ name: 'Ring', baseName: 'Ring' })])] })
    expect((await open('favourites')).find('.base').exists()).toBe(false)
  })

  it('show an item gone from the saves dimmed, without a card, with the last place where it was seen', async () => {
    const seen = entry({
      id: 'feedf00d',
      name: 'Wisp Projector',
      lastSeen: {
        ownerType: 'character',
        ownerId: '/Eikar',
        ownerName: 'Eikar',
        folder: '',
        archived: false,
        location: 'inventory',
        x: 0,
        y: 0,
      },
    })
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [RING, seen, GRIP])] })
    const w = await open('favourites')
    expect(rows(w).map((r) => r.classes('missing'))).toEqual([true, true, false])
    expect(rows(w).map((r) => r.findAll('.not-found').map((e) => e.text()))).toEqual([
      ['Not found'],
      ['Not found — last seen: Eikar · Inventory'],
      [],
    ])
    expect(rows(w).map((r) => r.findAll('.copy').length)).toEqual([0, 0, 1])
  })

  it('open the list clicked, still open when the panel shows again; the first one when it is gone', async () => {
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [GRIP]), list('Trade', [SHAKO])] })
    const w = await open('favourites')
    await click(w, '.list-names button:last-child')
    expect(pressed(w)).toEqual(['Favourites', 'Trade'])
    expect(names(w)).toEqual(['Harlequin Crest'])
    w.unmount()
    const again = await open('favourites')
    expect(names(again)).toEqual(['Harlequin Crest'])
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [GRIP])] })
    await answerStatus()
    expect(names(again)).toEqual(['Venom Grip'])
    expect(pressed(again)).toEqual(['Favourites', 'Build'])
  })

  it('say that a list is empty, or that there is no list, once they are read', async () => {
    let answer = (_: FavouritesView) => {}
    vi.mocked(api.favourites).mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open('favourites')
    expect(empty(w)).toEqual([])
    answer({ lists: [] })
    await flushPromises()
    expect(empty(w)).toEqual(['No favourite list yet. Create one in the application.'])
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build')] })
    await answerStatus()
    expect(empty(w)).toEqual(['This list is empty.'])
  })

  it('remove an item from the open list alone', async () => {
    vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [list('Build', [SHAKO, RING])] })
    const w = await open('favourites')
    const cross = rows(w)[0].get('button.remove')
    expect(cross.attributes()).toMatchObject({ title: 'Remove from the list', 'aria-label': 'Remove from the list' })
    await click(w, 'button.remove')
    expect(vi.mocked(api.removeFavourite).mock.calls).toEqual([['Build', '1a2b3c4d']])
    expect(names(w)).toEqual(['Harlequin Crest', 'Bul-Kathos Wedding Band'])
    expect(posted).toEqual([])
    expect(document.activeElement).toBe(w.get('input').element)
  })

  // nothing could put it back: the card of an item in the saves can
  it('ask before they remove an item gone from the saves', async () => {
    vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [list('Build', [GRIP, SHAKO])] })
    const w = await open('favourites')
    const lost = () => rows(w)[2]
    await click(lost(), 'button.remove')
    expect(lost().get('.confirm').text()).toContain('It is not found in the saves: this cannot be undone.')
    await click(lost(), '.confirm .cancel')
    expect(w.find('.confirm').exists()).toBe(false)
    expect(api.removeFavourite).not.toHaveBeenCalled()
    await click(lost(), 'button.remove')
    await click(lost(), '.confirm .danger')
    expect(vi.mocked(api.removeFavourite).mock.calls).toEqual([['Build', 'deadbeef']])
    expect(names(w)).toEqual(['Venom Grip', 'Harlequin Crest'])
    expect(w.find('.confirm').exists()).toBe(false)
  })

  it('have no button that creates, renames or deletes a list, nor puts one in the buffer', async () => {
    const w = await open('favourites')
    expect(w.findAll('.lists button:not(.copy, .remove)').map((b) => b.text())).toEqual([
      'Favourites',
      'Move buffer',
      'Build',
      'runes',
    ])
  })
})

describe('move buffer in the overlay', () => {
  it('says that nothing moves while the game runs, then shows its items with their owner and place', async () => {
    const spirit = { ...GRIP.copies[0].item, name: 'Spirit', baseName: 'Monarch', quality: 'normal', uniqueId: null }
    vi.mocked(api.buffer).mockResolvedValue(
      buffer([
        buffered({}),
        buffered({ reference: 'r2', itemId: '2', ownerId: '/MuleOne', item: { ...spirit, runeword: true } }),
        buffered({ reference: 'r3', itemId: '3', ownerId: 'Old/Lydia', folder: 'Old' }),
        buffered({ reference: 'r4', itemId: '4', ownerId: 'softcore', location: 'stash-tab-2', locationLabel: 'Tab 2' }),
      ]),
    )
    const w = await open('buffer')
    expect(w.get('.lists .note').text()).toBe(
      'Nothing moves while the game runs. Quit the game, then drop these items from the Transfer tab of the application.',
    )
    expect(names(w)).toEqual(['Venom Grip', 'Spirit', 'Venom Grip', 'Venom Grip'])
    expect(rows(w)[1].get('.item-name').classes()).toContain('q-runeword')
    expect(rows(w)[1].get('.base').text()).toBe('Monarch')
    expect(rows(w).map(places)).toEqual([
      [['Eikar', 'Inventory']],
      [['MuleOne', 'Mule', 'Inventory']],
      [['Lydia', 'Old', 'Inventory']],
      [['Shared stash', 'Tab 2']],
    ])
  })

  it('says that it is empty, once it is read', async () => {
    let answer = (_: BufferView) => {}
    vi.mocked(api.buffer).mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open('buffer')
    expect(empty(w)).toEqual([])
    answer(buffer([]))
    await flushPromises()
    expect(empty(w)).toEqual(['The buffer is empty. Open the card of an item to put it here.'])
  })

  it('removes an item, and has no button that empties it', async () => {
    vi.mocked(api.buffer).mockResolvedValue(buffer([buffered({}), buffered({ reference: 'r2', itemId: '2' })]))
    vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(buffer([buffered({})]))
    const w = await open('buffer')
    expect(rows(w)[1].get('button.remove').attributes('title')).toBe('Remove from the buffer')
    await click(rows(w)[1] as never, 'button.remove')
    expect(vi.mocked(api.removeFromBuffer).mock.calls).toEqual([['r2']])
    expect(rows(w)).toHaveLength(1)
    expect(w.findAll('.lists button:not(.copy, .remove)').map((b) => b.text())).toEqual(['Favourites', 'Move buffer'])
  })

  // the backend tells it once, to the first page that reads the buffer
  it('keeps the message of an item that has left the buffer until it is closed', async () => {
    const removed = [{ name: 'Shako', reason: 'missing' as const, message: 'Not in the saves any more.' }]
    vi.mocked(api.buffer).mockResolvedValueOnce(buffer([], { removed }))
    const w = await open('buffer')
    await answerStatus()
    expect(w.get('.notice').text()).toContain('Removed from the buffer: Shako. Not in the saves any more.')
    await click(w, '.notice button[aria-label="Close"]')
    expect(w.find('.notice').exists()).toBe(false)
  })

  it('names an item whose save cannot be read, which can be removed', async () => {
    const unverified = [{ reference: 'r9', name: 'Shako', file: 'Eikar.d2s' }]
    vi.mocked(api.buffer).mockResolvedValue(buffer([], { unverified }))
    vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(buffer([]))
    const w = await open('buffer')
    await answerStatus()
    expect(empty(w)).toEqual([])
    expect(w.findAll('.notice span').map((n) => n.text())).toEqual([
      'Not checked: Shako (Eikar.d2s cannot be read), kept in the buffer.',
    ])
    await click(w, '.notice button[aria-label="Remove from the buffer"]')
    expect(vi.mocked(api.removeFromBuffer).mock.calls).toEqual([['r9']])
    expect(w.find('.notice').exists()).toBe(false)
  })

  it('gives the id of an owner whose name cannot be read, says why, then reads it again', async () => {
    vi.mocked(api.characters).mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    const w = await open('buffer')
    expect(places(rows(w)[0])).toEqual([['/Eikar', 'Inventory']])
    expect(errors(w)).toEqual(['Unreadable'])
    await answerStatus()
    expect(places(rows(w)[0])).toEqual([['Eikar', 'Inventory']])
    expect(errors(w)).toEqual([])
  })
})

describe('filter of the lists', () => {
  it('keeps the favourites with a copy found, and an item gone from the saves by its name or base', async () => {
    vi.spyOn(api, 'itemIds').mockResolvedValue([SHAKO.copies[1].id])
    const w = await open('favourites')
    await type(w, 'demonhide')
    expect(names(w)).toEqual(['Harlequin Crest', 'Bul-Kathos Wedding Band'])
    await type(w, 'kathos')
    expect(names(w)).toEqual(['Harlequin Crest', 'Bul-Kathos Wedding Band'])
    await type(w, 'shako')
    expect(names(w)).toEqual(['Harlequin Crest'])
    // the whole item found keeps its copies
    expect(places(rows(w)[0])).toHaveLength(2)
  })

  it('waits for the answer before it filters an item gone from the saves', async () => {
    let answer = (_: string[]) => {}
    vi.spyOn(api, 'itemIds').mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open('favourites')
    await type(w, 'shako')
    expect(names(w)).toHaveLength(3)
    answer([])
    await flushPromises()
    expect(names(w)).toEqual([])
    expect(empty(w)).toEqual(['No item matches the search.'])
  })

  it('does not say that nothing matches in an empty list', async () => {
    vi.spyOn(api, 'itemIds').mockResolvedValue([])
    overlayPanelView.list = 'runes'
    const w = await open('favourites')
    await type(w, 'shako')
    expect(empty(w)).toEqual(['This list is empty.'])
  })

  it('keeps the items found of the buffer, and every message', async () => {
    const unverified = [{ reference: 'u', name: 'Magefist', file: 'Azula.d2s' }] as BufferView['unverified']
    vi.mocked(api.buffer).mockResolvedValue(
      buffer([buffered({}), buffered({ reference: 'r2', itemId: 'other' })], { unverified }),
    )
    const itemIds = vi.spyOn(api, 'itemIds').mockResolvedValue(['other'])
    const w = await open('buffer')
    await type(w, 'grip')
    expect(rows(w)).toHaveLength(1)
    itemIds.mockResolvedValue([])
    await type(w, 'zzz')
    expect(rows(w)).toHaveLength(0)
    expect(empty(w)).toEqual(['No item matches the search.'])
    expect(w.get('.lists').text()).toContain('Magefist')
  })

  it('does not say that nothing matches in an empty buffer', async () => {
    vi.spyOn(api, 'itemIds').mockResolvedValue([])
    vi.mocked(api.buffer).mockResolvedValue(buffer([]))
    const w = await open('buffer')
    await type(w, 'zzz')
    expect(empty(w)).toEqual(['The buffer is empty. Open the card of an item to put it here.'])
  })

  it.each(['favourites', 'buffer'] as const)('keeps the rows under the reason of a failure: %s', async (part) => {
    vi.spyOn(api, 'itemIds').mockRejectedValue(new Error('Unreadable'))
    const w = await open(part)
    const before = names(w)
    await type(w, 'shako')
    expect([errors(w), names(w)]).toEqual([['Unreadable'], before])
  })

  it.each(['favourites', 'buffer'] as const)('awaits its first answer when it opens with a text: %s', async (part) => {
    vi.spyOn(api, 'itemIds').mockReturnValue(new Promise(() => {}))
    overlaySearch.q = 'shako'
    const w = await open(part)
    expect([names(w), empty(w)]).toEqual([[], ['Loading…']])
  })
})

describe('long lists', () => {
  const LONG = Array.from({ length: 50 }, (_, n) => `i${n}`)
  const favouriteView = (ids: string[]) => ({
    lists: [list('Build', ids.map((id) => entry({ id, copies: [{ ...GRIP.copies[0], id }] })))],
  })
  const bufferOf = (ids: string[]) => buffer(ids.map((id) => buffered({ reference: id, itemId: id })))
  let end: ReturnType<typeof stubIntersectionObserver>
  beforeEach(() => {
    end = stubIntersectionObserver()
    vi.mocked(api.favourites).mockResolvedValue(favouriteView(LONG))
    vi.mocked(api.buffer).mockResolvedValue(bufferOf(LONG))
  })
  /** the player comes near the last row drawn */
  async function goDown() {
    end.seen()
    await flushPromises()
  }

  it.each(['favourites', 'buffer'] as const)('draw their first rows, then more on the way down: %s', async (part) => {
    const w = await open(part)
    expect(rows(w)).toHaveLength(20)
    await goDown()
    expect(rows(w)).toHaveLength(40)
    await goDown()
    expect(rows(w)).toHaveLength(50)
  })

  it.each(['favourites', 'buffer'] as const)(
    'keep the rows drawn, the chosen one and their place when the saves change: %s',
    async (part) => {
      const w = await open(part)
      await goDown()
      await rows(w)[30].get('.copy').trigger('click')
      const scrolled = w.get('.lists .rows').element
      scrolled.scrollTop = 900
      store.revision++
      await flushPromises()
      expect(rows(w)).toHaveLength(40)
      expect(w.findAll('.copy').findIndex((copy) => copy.attributes('aria-current') === 'true')).toBe(30)
      expect(w.get('.lists .rows').element).toBe(scrolled)
      expect(scrolled.scrollTop).toBe(900)
    },
  )

  it.each(['favourites', 'buffer'] as const)(
    'keep their place and the other rows when one is removed: %s',
    async (part) => {
      const left = LONG.filter((id) => id !== 'i30')
      const inList = vi.spyOn(api, 'removeFavourite').mockResolvedValue(favouriteView(left))
      const inBuffer = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferOf(left))
      const w = await open(part)
      await goDown()
      const scrolled = w.get('.lists .rows').element
      scrolled.scrollTop = 900
      const next = rows(w)[31].element
      await rows(w)[30].get('.remove').trigger('click')
      await flushPromises()
      expect(part === 'buffer' ? inBuffer.mock.calls : inList.mock.calls).toEqual([
        part === 'buffer' ? ['i30'] : ['Build', 'i30'],
      ])
      expect(rows(w)).toHaveLength(40)
      expect(rows(w)[30].element).toBe(next)
      expect(w.get('.lists .rows').element).toBe(scrolled)
      expect(scrolled.scrollTop).toBe(900)
      expect(document.activeElement).toBe(w.get('input').element)
    },
  )

  it.each(['favourites', 'buffer'] as const)('start again from their first rows for another text: %s', async (part) => {
    vi.spyOn(api, 'itemIds').mockResolvedValue(LONG)
    const w = await open(part)
    await goDown()
    await type(w, 'grip')
    expect(rows(w)).toHaveLength(20)
  })

  // an item beyond the rows drawn is not missing
  it.each(['favourites', 'buffer'] as const)('find an item whose row is not drawn: %s', async (part) => {
    vi.spyOn(api, 'itemIds').mockResolvedValue(['i45'])
    const w = await open(part)
    await type(w, 'grip')
    expect(rows(w)).toHaveLength(1)
    expect(empty(w)).toEqual([])
  })

  it('start each favourite list from its first rows', async () => {
    const [long] = favouriteView(LONG).lists
    vi.mocked(api.favourites).mockResolvedValue({ lists: [long, { ...long, name: 'Runes' }] })
    const w = await open('favourites')
    await goDown()
    await click(w, '.list-names button:last-child')
    expect(rows(w)).toHaveLength(20)
  })

  it('count a favourite with several copies as one row', async () => {
    const copies = SHAKO.copies
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', LONG.map((id) => entry({ id, copies })))] })
    const w = await open('favourites')
    expect([rows(w).length, w.findAll('.copy').length]).toEqual([20, 40])
  })
})

describe('card of an item of the lists', () => {
  const SHAKO_CARDS = SHAKO.copies.map(({ id }) => ({ type: 'openCard', itemId: 'unique:254', copy: id }))
  const marked = (w: VueWrapper) => w.findAll('.copy').map((c) => c.attributes('aria-current') === 'true')

  it('is the one of the copy clicked, by the key of its row in the search', async () => {
    const w = await open('favourites')
    const [first, second] = rows(w)[1].findAll('.copy')
    await first.trigger('click')
    expect(marked(w)).toEqual([false, true, false])
    await second.trigger('click')
    expect(marked(w)).toEqual([false, false, true])
    expect(posted).toEqual(SHAKO_CARDS)
    expect(document.activeElement).toBe(w.get('input').element)
  })

  it('closes at a second click, unless its window has closed it already', async () => {
    const w = await open('favourites')
    const copy = () => rows(w)[1].get('.copy')
    await copy().trigger('click')
    await copy().trigger('click')
    expect(posted).toEqual([SHAKO_CARDS[0], { type: 'closeCards' }])
    expect(marked(w)).toEqual([false, false, false])
    await copy().trigger('click')
    receiveOrder({ type: 'cardClosed', itemId: 'unique:254' })
    await copy().trigger('click')
    expect(posted.slice(2)).toEqual([SHAKO_CARDS[0], SHAKO_CARDS[0]])
  })

  it('opens from the buffer too, without joining the recent searches', async () => {
    const item: ItemRecord['item'] = { ...GRIP.copies[0].item, uniqueId: null, runeword: true, name: 'Spirit', category: 'shld' }
    vi.mocked(api.buffer).mockResolvedValue(buffer([buffered({ item })]))
    const w = await open('buffer')
    await click(w, '.copy')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'runeword:spirit:shld', copy: '1a2b3c4d' }])
    expect(localStorage.getItem('d2r.overlay.recentSearches')).toBeNull()
  })
})

describe('lists that follow what changes elsewhere', () => {
  // the card is in another window, a page of its own: the revision of the saves says nothing of it
  it.each([
    ['at each status', answerStatus],
    ['when the window gets the keyboard', () => void window.dispatchEvent(new Event('focus'))],
    ['when the saves change', () => void store.revision++],
  ])('are read again %s', async (_, happen) => {
    const w = await open('favourites')
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [SHAKO])] })
    await happen()
    await flushPromises()
    expect(names(w)).toEqual(['Harlequin Crest'])
    await click(w, '.parts button:last-child')
    vi.mocked(api.buffer).mockResolvedValue(buffer([]))
    await happen()
    await flushPromises()
    expect(names(w)).toEqual([])
  })

  it('are read only while their part shows', async () => {
    const w = await open('favourites')
    expect(api.buffer).not.toHaveBeenCalled()
    await click(w, '.parts button:last-child')
    vi.mocked(api.favourites).mockClear()
    await answerStatus()
    window.dispatchEvent(new Event('focus'))
    expect(api.favourites).not.toHaveBeenCalled()
    await click(w, '[role="tab"]')
    vi.mocked(api.buffer).mockClear()
    await answerStatus()
    window.dispatchEvent(new Event('focus'))
    expect(api.buffer).not.toHaveBeenCalled()
  })

  it('stay under the reason of a failed reading, in red', async () => {
    const w = await open('favourites')
    vi.mocked(api.favourites).mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    await answerStatus()
    expect(errors(w)).toEqual(['Unreadable'])
    expect(names(w)).toHaveLength(3)
    await answerStatus()
    expect(errors(w)).toEqual([])
  })

  it('do not say that they are empty when they cannot be read', async () => {
    vi.mocked(api.favourites).mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    vi.mocked(api.buffer).mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    const w = await open('favourites')
    expect(empty(w)).toEqual([])
    await click(w, '.parts button:last-child')
    expect(errors(w)).toEqual(['Unreadable'])
    expect(empty(w)).toEqual([])
  })

  it('say that the backend does not answer', async () => {
    const w = await open('favourites')
    store.offline = true
    await flushPromises()
    expect(errors(w)).toEqual(['Backend unreachable: is it running?'])
  })

  it('are read again after a refusal, whose reason stays until the next action or change of the saves', async () => {
    const refusal = new ApiError(404, 'NOT_FOUND', 'Unknown list')
    vi.spyOn(api, 'removeFavourite').mockRejectedValue(refusal)
    const w = await open('favourites')
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Trade', [GRIP])] })
    await click(w, 'button.remove')
    expect(errors(w)).toEqual(['Unknown list'])
    expect(pressed(w)).toEqual(['Favourites', 'Trade'])
    await answerStatus()
    expect(errors(w)).toEqual(['Unknown list'])
    store.revision++
    await flushPromises()
    expect(errors(w)).toEqual([])
    await click(w, 'button.remove')
    vi.mocked(api.removeFavourite).mockResolvedValue({ lists: [] })
    await click(w, 'button.remove')
    expect(errors(w)).toEqual([])
  })
})

describe('answers of the lists that cross', () => {
  /** an answer of the API that comes when it is told to */
  function late<T>() {
    let answer = (_: T) => {}
    let fail = (_: Error) => {}
    const promise = new Promise<T>((resolve, reject) => ([answer, fail] = [resolve, reject]))
    return { promise, answer: (value: T) => answer(value), fail: (e: Error) => fail(e) }
  }

  it('do not show again an item removed during a reading of the favourites', async () => {
    const reading = late<FavouritesView>()
    vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [list('Build', [SHAKO])] })
    const w = await open('favourites')
    vi.mocked(api.favourites).mockReturnValueOnce(reading.promise)
    await answerStatus()
    await click(w, 'button.remove')
    reading.answer({ lists: [list('Build', [GRIP, SHAKO])] })
    await flushPromises()
    expect(names(w)).toEqual(['Harlequin Crest'])
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [RING])] })
    await answerStatus()
    expect(names(w)).toEqual(['Bul-Kathos Wedding Band'])
  })

  it('do not show again an item taken out during a reading of the buffer, and still tell what has left it', async () => {
    const reading = late<BufferView>()
    const unverified = [{ reference: 'r9', name: 'Ring', file: 'Eikar.d2s' }]
    const removed = [{ name: 'Shako', reason: 'missing' as const, message: 'Not in the saves any more.' }]
    vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(buffer([]))
    const w = await open('buffer')
    vi.mocked(api.buffer).mockReturnValueOnce(reading.promise)
    await answerStatus()
    await click(w, 'button.remove')
    reading.answer(buffer([buffered({})], { removed, unverified }))
    await flushPromises()
    expect(names(w)).toEqual([])
    expect(w.findAll('.notice span').map((n) => n.text())).toEqual([
      'Removed from the buffer: Shako. Not in the saves any more.',
    ])
  })

  it.each(['favourites', 'buffer'] as const)('keep the newest reading: %s', async (part) => {
    const [first, second] = [late<never>(), late<never>()]
    const w = await open(part)
    vi.mocked(api[part]).mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise)
    await answerStatus()
    await answerStatus()
    second.answer((part === 'buffer' ? buffer([]) : { lists: [] }) as never)
    await flushPromises()
    first.fail(new Error('late'))
    await flushPromises()
    expect(names(w)).toEqual([])
    expect(errors(w)).toEqual([])
  })
})

describe('view Lists in French', () => {
  it('has its texts', async () => {
    store.status = { ...store.status!, language: 'fr' }
    vi.mocked(api.buffer).mockResolvedValue(buffer([]))
    const w = await open('buffer')
    expect(w.findAll('.parts button').map((b) => b.text())).toEqual(['Favoris', 'Tampon de déplacement'])
    expect(w.get('.lists .note').text()).toBe(
      "Rien ne bouge pendant que le jeu tourne. Quittez le jeu, puis déposez ces objets depuis l'onglet Transfert de l'application.",
    )
    expect(empty(w)).toEqual(["Le tampon est vide. Ouvrez la carte d'un objet pour l'y mettre."])
  })
})
