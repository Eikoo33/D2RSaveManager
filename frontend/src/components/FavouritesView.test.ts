import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  type BufferedItem,
  type BufferView,
  type DescribedItem,
  type FavouriteItem,
  type FavouriteLastSeen,
  type FavouriteList,
  type FavouritesView as View,
  type ItemPage,
  type ItemRecord,
  type Status,
} from '../api'
import { dialog } from '../dialogs'
import { moveBuffer } from '../moveBuffer'
import { openFavourites, store } from '../store'
import FavouritesView from './FavouritesView.vue'

enableAutoUnmount(afterEach)

/** described item, like `ItemRecord.item` */
const described = (over: Partial<DescribedItem>): DescribedItem =>
  ({
    name: '',
    baseName: '',
    code: '',
    category: 'misc',
    categoryLabel: '',
    quality: 'normal',
    qualityLabel: 'Normal',
    runeword: false,
    properties: [],
    setBonuses: [],
    socketed: [],
    invWidth: 1,
    invHeight: 1,
    graphic: null,
    uniqueId: null,
    setItemId: null,
    ...over,
  }) as DescribedItem

/** item read: a copy of a favourite */
const record = (over: Partial<ItemRecord>): ItemRecord =>
  ({
    id: '1a2b3c4d',
    item: described({ name: 'Venom Grip', code: 'xlg', category: 'glov', quality: 'unique', uniqueId: 291 }),
    ownerType: 'character',
    ownerId: '/Eikar',
    ownerName: 'Eikar',
    ownerClass: 'Sorceress',
    folder: '',
    archived: false,
    location: 'stash',
    locationLabel: 'Personal stash',
    x: 0,
    y: 4,
    contentHash: '84aa7b8472e06373',
    compact: false,
    duplicateId: false,
    ...over,
  }) as ItemRecord

/** favourite: the snapshot of the item and its copies */
const entry = (over: Partial<FavouriteItem>): FavouriteItem => ({
  id: '1a2b3c4d',
  name: 'Venom Grip',
  baseName: 'Demonhide Gloves',
  quality: 'unique',
  code: 'xlg',
  category: 'glov',
  graphic: null,
  uniqueId: 291,
  setItemId: null,
  invWidth: 2,
  invHeight: 2,
  copies: [],
  lastSeen: null,
  ...over,
})

const CREST = described({ name: 'Harlequin Crest', code: 'uap', category: 'helm', quality: 'unique', uniqueId: 254 })
const GRIP = entry({ copies: [record({})] })
const SHAKO = entry({
  id: '0badc0de',
  name: 'Harlequin Crest',
  baseName: 'Shako',
  code: 'uap',
  category: 'helm',
  uniqueId: 254,
  copies: [
    record({ id: '/Eikar#0badc0de', item: CREST, ownerName: 'Eikar', location: 'inventory', duplicateId: true }),
    record({
      id: 'Archive/Lydia#0badc0de',
      item: CREST,
      ownerId: 'Archive/Lydia',
      ownerName: 'Lydia',
      folder: 'Archive',
      archived: true,
      location: 'equipped',
      x: 1,
      duplicateId: true,
    }),
  ],
})
const RING = entry({ id: 'deadbeef', name: 'Bul-Kathos Wedding Band', quality: 'unique', code: 'rin', category: 'ring' })

const list = (name: string, entries: FavouriteItem[] = []): FavouriteList => ({ name, entries })
const VIEW: View = { lists: [list('Build', [GRIP, SHAKO, RING]), list('runes')] }

let favourites: ReturnType<typeof vi.spyOn>

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.openFavourites = null
  favourites = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
})

const view = async () => {
  const w = mount(FavouritesView)
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof view>>

const lists = (w: Wrapper) => w.findAll('.lists li').map((li) => li.get('.list-name').text() + ' ' + li.get('.count').text())
const chosen = (w: Wrapper) => w.findAll('.lists li.on').map((li) => li.get('.list-name').text())
const entries = (w: Wrapper) => w.findAll('.entries li')

describe('FavouritesView, lists and items', () => {
  it('shows the lists in their order, with their number of items, the first one chosen', async () => {
    const w = await view()
    expect(favourites).toHaveBeenCalledTimes(1)
    expect(w.get('h2').text()).toBe('Favourite lists')
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
    expect(chosen(w)).toEqual(['Build'])
    expect(w.get('.entries-head h3').text()).toBe('Build')
    expect(w.find('.empty').exists()).toBe(false)
  })

  it('says that there is no list yet', async () => {
    favourites.mockResolvedValue({ lists: [] })
    const w = await view()
    expect(w.get('.empty').text()).toBe('No favourite list yet.')
    expect(w.find('.entries-head').exists()).toBe(false)
  })

  it('shows each item: image, name in the colour of its quality, copies, greyed when not found', async () => {
    const w = await view()
    const [grip, shako, ring] = entries(w)
    expect(grip.get('.type-icon').classes()).toContain('q-unique')
    expect(grip.get('.type-icon img').attributes('src')).toMatch(/\.png$/)
    expect(grip.get('.name').classes()).toContain('q-unique')
    expect(grip.get('.name').text()).toBe('Venom Grip')
    expect(grip.findAll('.copy').map((c) => c.text())).toEqual(['Eikar · Personal stash'])
    expect(grip.find('.times').exists()).toBe(false)
    expect(grip.find('.duplicate-mark').exists()).toBe(false)
    expect(grip.classes()).not.toContain('missing')

    expect(shako.get('.times').text()).toBe('×2')
    expect(shako.find('.duplicate-mark').exists()).toBe(true)
    expect(shako.findAll('.copy').map((c) => c.text())).toEqual([
      'Eikar · Inventory',
      'Lydia (Archive) · Equipment — Head',
    ])

    expect(ring.classes()).toContain('missing')
    expect(ring.get('.not-found').text()).toBe('Not found')
    expect(ring.findAll('.copy')).toHaveLength(0)
  })

  it('gives the last place where an item not found was seen', async () => {
    const lastSeen: FavouriteLastSeen = {
      ownerType: 'character',
      ownerId: 'Season 1/Lydia',
      ownerName: 'Lydia',
      folder: 'Season 1',
      archived: true,
      location: 'equipped',
      x: 6,
      y: 0,
    }
    favourites.mockResolvedValue({ lists: [list('Build', [{ ...RING, lastSeen }])] })
    const w = await view()
    expect(entries(w)[0].get('.not-found').text()).toBe(
      'Not found — last seen: Lydia (Season 1) · Equipment — Right ring',
    )
  })

  it('writes the names in the font of the item names of the Items tab', async () => {
    const w = await view()
    expect(entries(w).every((e) => e.get('.name').classes().includes('item-name'))).toBe(true)
  })

  it('shows the own image of an item not found from its snapshot', async () => {
    favourites.mockResolvedValue({ lists: [list('Build', [entry({ code: 'hax', category: 'weap', uniqueId: 0 })])] })
    const w = await view()
    expect(entries(w)[0].get('img').attributes('src')).toMatch(/\/uniques\/thegnasher\.png$/)
  })

  it('chooses another list, empty, and keeps it', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    expect(chosen(w)).toEqual(['runes'])
    expect(w.get('.entries-head h3').text()).toBe('runes')
    expect(entries(w)).toHaveLength(0)
    expect(w.get('.list-empty').text()).toBe('This list is empty.')
    store.revision++
    await flushPromises()
    expect(favourites).toHaveBeenCalledTimes(2)
    expect(chosen(w)).toEqual(['runes'])
  })

  it('goes back to the first list when the chosen one is gone', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP])] })
    store.revision++
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
  })

  it('shows the card of the first copy of the hovered item, nothing for an item not found', async () => {
    const w = await view()
    expect(w.get('.hover-hint').text()).toBe('Hover an item to see its card')
    await entries(w)[1].trigger('mouseenter')
    expect(w.get('.item-card .tooltip .name').text()).toBe('Harlequin Crest')
    const lists = w.get('.item-card .item-favourite-lists')
    expect(lists.findAll('li').map((li) => li.text())).toEqual(['Build'])
    expect(w.get('.item-card .description').element.nextElementSibling).toBe(lists.element)
    await entries(w)[2].trigger('mouseenter')
    expect(w.get('.item-card .tooltip .name').text()).toBe('Harlequin Crest')
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP, entry({ ...SHAKO, copies: [] })])] })
    store.revision++
    await flushPromises()
    expect(w.find('.hover-hint').exists()).toBe(true)
  })

  it('names the owner and the place of the hovered item in the band that moves its card', async () => {
    const w = await view()
    await entries(w)[0].trigger('mouseenter')
    const band = w.get('.item-card .where.grip')
    expect(band.findAll(':scope > div').map((d) => d.text())).toEqual([
      'Owner: Eikar (Sorceress)',
      'Location: Personal stash',
      'Inventory size: 1 × 1 cells',
    ])
    await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await band.trigger('pointermove', { clientX: 30, clientY: 25 })
    expect(w.get<HTMLElement>('.item-card .card-column').element.style.transform).toBe('translate(20px, 15px)')
  })

  it('does not show the failure of the reading in its column: the toast of the module is enough', async () => {
    favourites.mockRejectedValueOnce(new Error('backend offline'))
    const w = await view()
    expect(w.find('.lists-column').text()).not.toContain('backend offline')
    expect(w.find('.load-error').exists()).toBe(false)
    store.revision++
    await flushPromises()
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
  })
})

/** view of the buffer returned by the API */
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })

describe('FavouritesView, management of the lists', () => {
  beforeEach(() => {
    dialog.current = null
    moveBuffer.entries = []
    moveBuffer.notices = []
  })

  it('creates a list with the name typed (without the spaces around it), then chooses it', async () => {
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [...VIEW.lists, list('Sets')] })
    const w = await view()
    const button = w.get('.new-list button')
    expect(button.text()).toBe('New list')
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('disabled')).toBeDefined()
    expect(w.get('.new-list input').attributes('placeholder')).toBe('Name of the new list')
    expect(w.get('.new-list input').attributes('type')).toBe('text')
    await w.get('.new-list input').setValue('  Sets ')
    expect(button.attributes('disabled')).toBeUndefined()
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(create).toHaveBeenCalledWith('Sets')
    expect(lists(w)).toEqual(['Build 3', 'runes 0', 'Sets 0'])
    expect(chosen(w)).toEqual(['Sets'])
    expect((w.get('.new-list input').element as HTMLInputElement).value).toBe('')
  })

  it('creates nothing for an empty name', async () => {
    const create = vi.spyOn(api, 'createFavouriteList')
    const w = await view()
    await w.get('.new-list input').setValue('   ')
    await w.get('.new-list').trigger('submit')
    expect(create).not.toHaveBeenCalled()
  })

  it('shows the refusal of the API under the lists, cleared by the next action', async () => {
    const create = vi
      .spyOn(api, 'createFavouriteList')
      .mockRejectedValueOnce(new Error('A favourite list is already named Build.'))
      .mockResolvedValueOnce(VIEW)
    const w = await view()
    await w.get('.new-list input').setValue('build')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(w.get('.lists-column .refused.error-text').text()).toBe('A favourite list is already named Build.')
    expect((w.get('.new-list input').element as HTMLInputElement).value).toBe('build')
    await w.get('.new-list input').setValue('Other')
    await w.get('.new-list').trigger('submit')
    await flushPromises()
    expect(create).toHaveBeenCalledTimes(2)
    expect(w.find('.refused').exists()).toBe(false)
  })

  it('renames a list in place: Enter confirms, the chosen list follows its new name', async () => {
    const rename = vi
      .spyOn(api, 'renameFavouriteList')
      .mockResolvedValue({ lists: [list('Gear', [GRIP, SHAKO, RING]), list('runes')] })
    const w = await view()
    const pen = w.findAll('.lists li')[0].get('button.rename')
    expect(pen.text()).toBe('✎')
    expect(pen.classes()).toContain('ghost')
    expect(pen.attributes('title')).toBe('Rename')
    await pen.trigger('click')
    expect(w.get('input.rename-input').attributes('type')).toBe('text')
    expect(w.findAll('.lists li')[0].classes()).toContain('on')
    const input = w.get('.lists li input.rename-input')
    expect((input.element as HTMLInputElement).value).toBe('Build')
    await input.trigger('click')
    await input.setValue(' Gear ')
    await input.trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(rename).toHaveBeenCalledWith('Build', 'Gear')
    expect(w.find('input.rename-input').exists()).toBe(false)
    expect(lists(w)).toEqual(['Gear 3', 'runes 0'])
    expect(chosen(w)).toEqual(['Gear'])
  })

  it('keeps the chosen list when another one is renamed', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockResolvedValue({ lists: [list('Build', [GRIP]), list('Runes')] })
    const w = await view()
    await w.findAll('.lists li')[1].get('button.rename').trigger('click')
    await w.get('input.rename-input').trigger('click')
    expect(w.findAll('.lists li')[0].classes()).toContain('on')
    await w.get('input.rename-input').setValue('Runes')
    await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
  })

  it('gives up the renaming with Escape, or without a change of name, or with an empty name', async () => {
    const rename = vi.spyOn(api, 'renameFavouriteList')
    const w = await view()
    const pen = () => w.findAll('.lists li')[0].get('button.rename')
    await pen().trigger('click')
    await w.get('input.rename-input').trigger('keydown', { key: 'Escape' })
    expect(w.find('input.rename-input').exists()).toBe(false)
    for (const value of [' Build ', '  ']) {
      await pen().trigger('click')
      await w.get('input.rename-input').setValue(value)
      await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
      expect(w.find('input.rename-input').exists()).toBe(false)
    }
    expect(rename).not.toHaveBeenCalled()
  })

  it('shows the refusal of the renaming and keeps the field open', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(new Error('A favourite list is already named runes.'))
    const w = await view()
    await w.findAll('.lists li')[0].get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Runes')
    await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(w.get('.refused.error-text').text()).toBe('A favourite list is already named runes.')
    expect(w.find('input.rename-input').exists()).toBe(true)
  })

  it('deletes a list after a confirmation; the first list is then chosen', async () => {
    const remove = vi.spyOn(api, 'deleteFavouriteList').mockResolvedValue({ lists: [list('runes')] })
    const w = await view()
    const bin = w.findAll('.lists li')[0].get('button.delete')
    // a bin drawn in the colour of the button (the emoji 🗑 was only a dark block)
    expect(bin.text()).toBe('')
    expect(bin.get('svg.bin').attributes('stroke')).toBe('currentColor')
    expect(bin.classes()).toContain('ghost')
    expect(bin.attributes('title')).toBe('Delete the list')
    await bin.trigger('click')
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Delete the list?',
      message: 'The list Build is deleted; its items stay in their saves.',
      okLabel: 'Delete',
      danger: true,
    })
    expect(chosen(w)).toEqual(['Build'])
    dialog.current!.resolve('')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build')
    expect(lists(w)).toEqual(['runes 0'])
    expect(chosen(w)).toEqual(['runes'])
  })

  it('deletes nothing without a confirmation, and shows a refusal', async () => {
    const remove = vi.spyOn(api, 'deleteFavouriteList').mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = await view()
    await w.findAll('.lists li')[0].get('button.delete').trigger('click')
    dialog.current!.resolve(null)
    await flushPromises()
    expect(remove).not.toHaveBeenCalled()
    await w.findAll('.lists li')[0].get('button.delete').trigger('click')
    dialog.current!.resolve('')
    await flushPromises()
    expect(w.get('.refused.error-text').text()).toBe('No favourite list is named Build.')
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
  })
})

describe('FavouritesView, items of the list', () => {
  beforeEach(() => {
    moveBuffer.entries = []
    moveBuffer.notices = []
    store.toasts = []
  })

  it('removes an item from the list with ✕', async () => {
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [list('Build', [GRIP, RING]), list('runes')] })
    const w = await view()
    const cross = entries(w)[1].get('button.remove')
    expect(cross.text()).toBe('✕')
    expect(cross.classes()).toContain('ghost')
    expect(cross.attributes('title')).toBe('Remove from the list')
    await cross.trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build', '0badc0de')
    expect(entries(w).map((e) => e.get('.name').text())).toEqual(['Venom Grip', 'Bul-Kathos Wedding Band'])
  })

  it('shows the refusal of the removal above the items', async () => {
    vi.spyOn(api, 'removeFavourite').mockRejectedValue(new Error('Not in the list.'))
    const w = await view()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(w.get('.entries-column .refused.error-text').text()).toBe('Not in the list.')
  })

  it('puts the chosen list in the buffer by the module (what happens to the items: favourites.test.ts)', async () => {
    const buffered = { reference: 'ref|grip', name: 'Venom Grip', itemId: '1a2b3c4d' } as BufferedItem
    const toBuffer = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue({
      favourites: { lists: [list('Build', [GRIP])] },
      buffer: bufferView({ entries: [buffered] }),
      added: ['Venom Grip'],
      alreadyInBuffer: [],
      notFound: [],
      firstCopyOnly: [],
    })
    const w = await view()
    const put = w.get('.entries-head button.to-buffer')
    expect(put.text()).toBe('Put in the buffer')
    expect(put.classes()).not.toContain('ghost')
    expect(put.attributes('title')).toBe(
      'Add the items of this list found in the saves to the buffer; the list is unchanged',
    )
    await put.trigger('click')
    await flushPromises()
    expect(toBuffer).toHaveBeenCalledWith('Build')
    expect(moveBuffer.entries).toEqual([buffered])
    expect(entries(w)).toHaveLength(1)
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Put in the buffer: Venom Grip.']])
  })

  it('shows the refusal of the buffer, and does not offer it for an empty list', async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = await view()
    await w.get('button.to-buffer').trigger('click')
    await flushPromises()
    expect(w.get('.entries-column .refused.error-text').text()).toBe('No favourite list is named Build.')
    await w.findAll('.lists li')[1].trigger('click')
    expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
    expect(w.find('.entries-column .refused').exists()).toBe(false)
  })

  it('does not offer the buffer for a list none of whose items is found', async () => {
    favourites.mockResolvedValue({ lists: [list('Lost', [RING])] })
    const w = await view()
    expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
  })
})

describe('FavouritesView, lists of an item (openFavourites)', () => {
  const VIEW3: View = {
    lists: [list('Build', [GRIP, SHAKO]), list('Gear', [RING, entry({ ...SHAKO })]), list('runes')],
  }
  beforeEach(() => favourites.mockResolvedValue(VIEW3))

  it('shows only the lists that hold the asked item, and highlights it', async () => {
    openFavourites('Archive/Lydia#0badc0de')
    const w = await view()
    const chip = w.get('.item-filter')
    expect(chip.text()).toContain('Lists of this item')
    expect(chip.get('button').text()).toBe('✕')
    expect(chip.get('button').attributes('title')).toBe('Show every list')
    expect(lists(w)).toEqual(['Build 2', 'Gear 2'])
    expect(chosen(w)).toEqual(['Build'])
    expect(entries(w).map((e) => e.classes().includes('target'))).toEqual([false, true])
    await w.findAll('.lists li')[1].trigger('click')
    expect(entries(w).map((e) => e.classes().includes('target'))).toEqual([false, true])
  })

  it('keeps the chosen list if it holds the item, otherwise takes the first one that holds it', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    openFavourites('1a2b3c4d')
    await flushPromises()
    expect(lists(w)).toEqual(['Build 2'])
    expect(chosen(w)).toEqual(['Build'])
    openFavourites('/Eikar#0badc0de')
    await flushPromises()
    await w.findAll('.lists li')[1].trigger('click')
    openFavourites('Archive/Lydia#0badc0de')
    await flushPromises()
    expect(chosen(w)).toEqual(['Gear'])
  })

  it('says that an item is in no list, then shows every list with ✕', async () => {
    openFavourites('cafebabe')
    const w = await view()
    expect(w.findAll('.lists li')).toHaveLength(0)
    expect(w.get('.no-list').text()).toBe('This item is in no list.')
    expect(w.find('.empty').exists()).toBe(false)
    expect(w.find('.entries-column').exists()).toBe(false)
    await w.get('.item-filter button').trigger('click')
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(lists(w)).toEqual(['Build 2', 'Gear 2', 'runes 0'])
    expect(entries(w).map((e) => e.classes().includes('target'))).toEqual([false, false])
  })

  it('shows every list for a request without an item', async () => {
    openFavourites('1a2b3c4d')
    const w = await view()
    openFavourites()
    await flushPromises()
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(lists(w)).toEqual(['Build 2', 'Gear 2', 'runes 0'])
  })
})

describe('FavouritesView, adding from the search', () => {
  const page = (items: ItemRecord[]): ItemPage => ({
    total: items.length,
    entryTotal: items.length,
    page: 0,
    size: 20,
    entries: [{ key: 'k', items }],
    categories: [],
    qualities: [],
    owners: [],
  })
  const RUNE = record({ id: '/Eikar#r1', item: described({ name: 'Ber Rune', code: 'r30' }), compact: true })
  const OTHER = record({ id: '/Eikar#cafebabe', item: described({ name: 'Arachnid Mesh' }) })
  /** the item already in the Build list, by one of its copies */
  const HELD = SHAKO.copies[1]

  /** types `q` in the search of the chosen list and lets the delay and the answer go by */
  async function searched(w: Wrapper, q: string) {
    await w.get('.add-items input[type=search]').setValue(q)
    vi.advanceTimersByTime(220)
    await flushPromises()
  }
  const results = (w: Wrapper) => w.findAll('.add-items .result')

  beforeEach(() => {
    vi.useFakeTimers()
    vi.spyOn(api, 'items').mockResolvedValue(page([OTHER, RUNE, HELD]))
  })
  afterEach(() => vi.useRealTimers())

  it('offers the search under the items of the chosen list, only when a list is chosen', async () => {
    const w = await view()
    const column = w.get('.entries-column')
    expect(column.get('.add-items h4').text()).toBe('Add items')
    expect(column.element.lastElementChild).toBe(w.get('.add-items').element)
    // the lists are shared: the view without a list is opened alone, so that it reads them again
    w.unmount()
    favourites.mockResolvedValue({ lists: [] })
    const empty = await view()
    expect(empty.find('.add-items').exists()).toBe(false)
  })

  it('refuses only a compact item; an item already in the list shown is marked ✓, without being greyed', async () => {
    const w = await view()
    await searched(w, 'x')
    expect(results(w).map((r) => [r.get('.item-name').text(), r.get('button.pick').attributes('title')])).toEqual([
      ['Arachnid Mesh', 'Add to a favourite list'],
      ['Ber Rune', 'Cannot be a favourite'],
      ['Harlequin Crest', 'Already in the list'],
    ])
    const disabled = results(w).map((r) => r.get('button.pick').attributes('disabled') !== undefined)
    expect(disabled).toEqual([false, true, false])
    expect(results(w).map((r) => r.find('.mark').exists())).toEqual([false, false, true])
    expect(results(w)[2].get('.mark').text()).toBe('✓ Already in the list')
  })

  it('adds a result to the list shown directly on a click, without a menu', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    const w = await view()
    await searched(w, 'mesh')
    await results(w)[0].get('button.pick').trigger('click')
    await flushPromises()
    expect(add).toHaveBeenCalledWith('Build', OTHER.id)
    expect(w.find('[role="menu"]').exists()).toBe(false)
  })

  it('does not add an item already in the list shown; one of another list is added to it', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    const w = await view()
    await searched(w, 'x')
    await results(w)[2].get('button.pick').trigger('click')
    await flushPromises()
    expect(add).not.toHaveBeenCalled()
    await w.findAll('.lists li')[1].trigger('click')
    expect(results(w)[2].find('.mark').exists()).toBe(false)
    await results(w)[2].get('button.pick').trigger('click')
    await flushPromises()
    expect(add).toHaveBeenCalledWith('runes', HELD.id)
  })

  it('says "Déjà dans la liste" in the mark, in French', async () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const w = await view()
    await searched(w, 'x')
    expect(results(w)[2].get('.mark').text()).toBe('✓ Déjà dans la liste')
  })

  it('shows the refusal of the adding in an error toast, like the + of the rows', async () => {
    store.toasts.splice(0)
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new Error('Unknown item.'))
    const w = await view()
    await searched(w, 'mesh')
    await results(w)[0].get('button.pick').trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Unknown item.']])
    expect(w.find('.entries-column .refused').exists()).toBe(false)
  })

  it('shows the card of the result hovered or taken by the keyboard, then goes back to the previous one', async () => {
    const w = await view()
    await searched(w, 'x')
    await results(w)[0].trigger('mouseenter')
    expect(w.get('.item-card .tooltip .name').text()).toBe('Arachnid Mesh')
    await results(w)[0].trigger('mouseleave')
    expect(w.find('.item-card .tooltip .name').exists()).toBe(false)
    expect(w.find('.hover-hint').exists()).toBe(true)
    await entries(w)[0].trigger('mouseenter')
    await results(w)[2].trigger('focusin')
    expect(w.get('.item-card .tooltip .name').text()).toBe('Harlequin Crest')
    expect(w.findAll('.item-card .item-favourite-lists li').map((li) => li.text())).toEqual(['Build'])
    await results(w)[2].trigger('focusout')
    expect(w.get('.item-card .tooltip .name').text()).toBe('Venom Grip')
  })
})
