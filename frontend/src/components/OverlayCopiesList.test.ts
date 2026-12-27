import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, ApiError, type DescribedItem, type ItemPage, type ItemRecord, type Status } from '../api'
import { stubResizeObserver } from '../resizeObserver.fixture'
import { store } from '../store'
import OverlayCopiesList from './OverlayCopiesList.vue'

enableAutoUnmount(afterEach)

const copy = (id: string, over: Partial<ItemRecord> = {}) =>
  ({
    id,
    item: { name: 'Harlequin Crest', quality: 'unique', category: 'helm', runeword: false } as DescribedItem,
    ownerType: 'character',
    ownerId: '/Eikar',
    ownerName: 'Eikar',
    folder: '',
    archived: false,
    locationLabel: 'Equipped, Head',
    contentHash: 'aa',
    ...over,
  }) as ItemRecord
const inStash = copy('2', { ownerType: 'stash', ownerName: 'MuleStash', locationLabel: 'Tab 2' })
const onMule = copy('/Old/MuleHelms#12', {
  ownerName: 'MuleHelms',
  folder: 'Old',
  archived: true,
  locationLabel: 'Inventory',
})
/** answer of the search for one key: its row, or nothing when no copy is left */
const found = (...items: ItemRecord[]) =>
  ({ entries: items.length ? [{ key: 'k', items }] : [] }) as unknown as ItemPage

let items: MockInstance<typeof api.items>
let posted: unknown[]

async function open(itemId = 'unique:248') {
  const w = mount(OverlayCopiesList, { props: { itemId }, attachTo: document.body })
  await flushPromises()
  return w
}
const lines = (w: VueWrapper) => w.findAll('li button')
const content = (w: VueWrapper) => w.get('.overlay-content').text()

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en', muleRegex: '^Mule' } as Status
  posted = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  items = vi.spyOn(api, 'items').mockResolvedValue(found(copy('1a2b3c4d'), inStash, onMule))
})
afterEach(() => vi.unstubAllGlobals())

describe('list of the copies of an item', () => {
  it('names the item and counts its copies, each one with its owner and its place', async () => {
    const w = await open()
    expect(items.mock.calls).toEqual([[{ key: 'unique:248' }]])
    expect(w.get('.overlay-surface').attributes('aria-label')).toBe('List of the copies')
    expect(w.get('.overlay-head .item-name').text()).toBe('Harlequin Crest')
    expect(w.get('.overlay-head .item-name').classes()).toContain('q-unique')
    expect(w.get('h3').text()).toBe('3 copies')
    expect(lines(w).map((l) => l.findAll('.owner, .badge, .place').map((e) => e.text()))).toEqual([
      ['Eikar', 'Equipped, Head'],
      ['MuleStash', 'Tab 2'],
      ['MuleHelms', 'Mule', 'Old', 'Inventory'],
    ])
  })

  it('opens the card of the copy clicked, and stays as it is', async () => {
    const w = await open()
    const before = w.html()
    await lines(w)[2].trigger('click')
    await lines(w)[0].trigger('click')
    expect(posted).toEqual([
      { type: 'openCard', itemId: 'unique:248', copy: '/Old/MuleHelms#12' },
      { type: 'openCard', itemId: 'unique:248', copy: '1a2b3c4d' },
    ])
    expect(w.html()).toBe(before)
  })

  // the number of the row counts the copies that the search finds: the list holds the same ones
  it('reads the copies that the search of its address finds, and opens their cards by the key of the row', async () => {
    items.mockResolvedValue(found(inStash, onMule))
    const w = await open('unique:248?q="shako" -a|b?q=é')
    expect(items.mock.calls).toEqual([[{ key: 'unique:248', q: '"shako" -a|b?q=é' }]])
    expect(w.get('h3').text()).toBe('2 copies')
    await lines(w)[0].trigger('click')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'unique:248', copy: '2' }])
  })

  it('asks its window to close it by its ✕, alone in the head, and has no grip: it does not move', async () => {
    const w = await open()
    expect(w.findAll('.overlay-head button').map((b) => b.attributes('aria-label'))).toEqual(['Close'])
    expect(w.get('.overlay-head').classes()).not.toContain('grip')
    await w.get('.overlay-head .close').trigger('click')
    expect(posted).toEqual([{ type: 'closeCopies' }])
  })

  it('waits for the answer under its title', async () => {
    items.mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(w.get('h2').text()).toBe('List of the copies')
    expect(content(w)).toBe('Loading…')
  })

  // a copy that the search does not find any more can still be in the saves, under another owner for instance
  it('follows the saves, until its search finds no copy', async () => {
    const w = await open('unique:248?q=shako')
    items.mockResolvedValue(found(inStash))
    store.revision++
    await flushPromises()
    expect(w.get('h3').text()).toBe('1 copy')
    items.mockResolvedValue(found())
    store.revision++
    await flushPromises()
    expect(content(w)).toBe('No item matches the search.')
    expect(w.get('h2').text()).toBe('List of the copies')
    expect(items.mock.calls).toEqual(Array(3).fill([{ key: 'unique:248', q: 'shako' }]))
  })

  it('gives the reason of a failed reading, then the copies at the next status', async () => {
    items.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    expect(w.get('.overlay-content .error-text').text()).toBe('Backend unreachable')
    items.mockResolvedValue(found(inStash))
    store.status = { ...store.status! }
    await flushPromises()
    expect(lines(w)).toHaveLength(1)
  })

  it('leaves the copies of the former item as soon as it takes another one', async () => {
    const w = await open()
    items.mockReturnValue(new Promise(() => {}))
    await w.setProps({ itemId: 'set:10' })
    expect(content(w)).toBe('Loading…')
    expect(items.mock.lastCall).toEqual([{ key: 'set:10' }])
  })

  it('gives its height to its window, again when its copies change', async () => {
    const { resized } = stubResizeObserver()
    const w = await open()
    const surface = w.get('.overlay-surface').element
    const height = vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height: 240 } as DOMRect)
    resized(surface)
    height.mockReturnValue({ height: 700 } as DOMRect)
    resized(w.get('.scroll > ul').element)
    expect(posted).toEqual([
      { type: 'contentHeight', height: 240 },
      { type: 'contentHeight', height: 700 },
    ])
  })
})
