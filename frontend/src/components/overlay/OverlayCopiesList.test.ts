/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, ApiError, type DescribedItem, type ItemPage, type ItemRecord, type Status } from '../../api'
import { type CopyKey, receiveOrder } from '../../overlayOrders'
import { stubResizeObserver } from '../../resizeObserver.fixture'
import { store } from '../../store'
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
let scroll: MockInstance<Element['scrollIntoView']>

/** `posted` then holds what the list sends after its first reading, which opens a card */
async function open(itemId = 'unique:248') {
  const w = mount(OverlayCopiesList, { props: { itemId }, attachTo: document.body })
  await flushPromises()
  posted.splice(0)
  return w
}
const lines = (w: VueWrapper) => w.findAll('li button')
/** owners of the highlighted copies: one at most */
const highlighted = (w: VueWrapper) => w.findAll('[aria-current="true"] .owner').map((o) => o.text())
/** keys typed in the panel, which the window gives to the list */
async function press(...types: CopyKey['type'][]) {
  for (const type of types) receiveOrder({ type })
  await flushPromises()
}
const content = (w: VueWrapper) => w.get('.overlay-content').text()

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en', muleRegex: '^Mule' } as Status
  scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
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

  // the panel may have opened the one of the former text, just after a keystroke
  it('opens the card of its first copy, once for each list', async () => {
    const card = (itemId: string, id: string) => ({ type: 'openCard', itemId, copy: id })
    const w = mount(OverlayCopiesList, { props: { itemId: 'unique:248?q=shako' }, attachTo: document.body })
    expect(posted).toEqual([])
    await flushPromises()
    expect(posted).toEqual([card('unique:248', '1a2b3c4d')])
    items.mockResolvedValue(found(inStash, onMule))
    store.revision++
    await flushPromises()
    expect(posted).toHaveLength(1)
    await w.setProps({ itemId: 'unique:7?q=shako' })
    await flushPromises()
    expect(posted.slice(1)).toEqual([card('unique:7', '2')])
  })

  it('opens the card of the copy clicked, and keeps its lines', async () => {
    const w = await open()
    await lines(w)[2].trigger('click')
    await lines(w)[0].trigger('click')
    expect(posted).toEqual([
      { type: 'openCard', itemId: 'unique:248', copy: '/Old/MuleHelms#12' },
      { type: 'openCard', itemId: 'unique:248', copy: '1a2b3c4d' },
    ])
    expect(lines(w)).toHaveLength(3)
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

  it('highlights its first copy, then moves with the arrows and stops at its ends', async () => {
    const w = await open()
    expect(highlighted(w)).toEqual(['Eikar'])
    await press('previousCopy')
    expect(highlighted(w)).toEqual(['Eikar'])
    await press('nextCopy')
    expect(highlighted(w)).toEqual(['MuleStash'])
    expect(scroll.mock.contexts.at(-1)).toBe(lines(w)[1].element)
    // three keys before the list is drawn again
    await press('nextCopy', 'nextCopy', 'nextCopy')
    expect(highlighted(w)).toEqual(['MuleHelms'])
    await press('previousCopy')
    expect(highlighted(w)).toEqual(['MuleStash'])
    expect(posted).toEqual([])
  })

  it('opens the card of the highlighted copy on Enter, and stays open for another choice', async () => {
    const w = await open('unique:248?q=shako')
    await press('chooseCopy', 'nextCopy', 'chooseCopy')
    expect(posted).toEqual([
      { type: 'openCard', itemId: 'unique:248', copy: '1a2b3c4d' },
      { type: 'openCard', itemId: 'unique:248', copy: '2' },
    ])
    expect(highlighted(w)).toEqual(['MuleStash'])
  })

  it('moves the highlight to the copy clicked, where the arrows go on from', async () => {
    const w = await open()
    await lines(w)[1].trigger('click')
    expect(highlighted(w)).toEqual(['MuleStash'])
    await press('nextCopy')
    expect(highlighted(w)).toEqual(['MuleHelms'])
  })

  it('leaves the keyboard to the panel when a copy is pressed', async () => {
    const down = new MouseEvent('mousedown', { cancelable: true, bubbles: true })
    lines(await open())[0].element.dispatchEvent(down)
    expect(down.defaultPrevented).toBe(true)
  })

  it('keeps its highlighted copy when the saves change, but while this copy is gone', async () => {
    const w = await open()
    await press('nextCopy', 'nextCopy')
    items.mockResolvedValue(found(inStash, onMule))
    store.revision++
    await flushPromises()
    expect(highlighted(w)).toEqual(['MuleHelms'])
    items.mockResolvedValue(found(copy('1a2b3c4d'), inStash))
    store.revision++
    await flushPromises()
    expect(highlighted(w)).toEqual(['Eikar'])
    // it comes back before any arrow or click
    items.mockResolvedValue(found(copy('1a2b3c4d'), inStash, onMule))
    store.revision++
    await flushPromises()
    expect(highlighted(w)).toEqual(['MuleHelms'])
  })

  // the card of this copy opened with the list
  it('keeps its first copy highlighted when the saves put another one before it', async () => {
    const w = await open()
    items.mockResolvedValue(found(inStash, copy('1a2b3c4d')))
    store.revision++
    await flushPromises()
    expect(highlighted(w)).toEqual(['Eikar'])
  })

  it('starts from its first copy again when it takes another list', async () => {
    const w = await open()
    await press('nextCopy')
    await w.setProps({ itemId: 'unique:248?q=shako' })
    await flushPromises()
    expect(highlighted(w)).toEqual(['Eikar'])
  })

  it.each<[string, () => unknown]>([
    ['the copies are awaited', () => items.mockReturnValue(new Promise(() => {}))],
    ['no copy is left', () => items.mockResolvedValue(found())],
  ])('does nothing at a key while %s', async (_, answer) => {
    answer()
    await open()
    await press('nextCopy', 'chooseCopy')
    expect(posted).toEqual([])
    expect(scroll).not.toHaveBeenCalled()
  })

  it('does nothing at a key while the reason of a failure takes the place of its copies', async () => {
    await open()
    items.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    store.revision++
    await flushPromises()
    await press('nextCopy', 'chooseCopy')
    expect(posted).toEqual([])
    expect(scroll).not.toHaveBeenCalled()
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
