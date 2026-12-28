/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  type BufferedItem,
  type DescribedItem,
  type FavouriteItem,
  type FavouriteLastSeen,
  type FavouriteList,
  type FavouritesView,
  type ItemRecord,
  type Status,
} from '../../../api'
import { favourites } from '../../../favourites'
import { stubIntersectionObserver } from '../../../intersectionObserver.fixture'
import { moveBuffer } from '../../../moveBuffer'
import { store } from '../../../store'
import FavouritesPanel from './FavouritesPanel.vue'

enableAutoUnmount(afterEach)

/** copy of a favourite, with the described item of its card and its place */
const copy = (id: string, name: string, over: Partial<ItemRecord> = {}) =>
  ({
    id,
    item: { name, quality: 'unique', properties: [] } as unknown as DescribedItem,
    ownerName: 'Eikar',
    folder: '',
    archived: false,
    location: 'inventory',
    x: 0,
    ...over,
  }) as ItemRecord

/** favourite: the snapshot of the item and its copies */
const entry = (id: string, name: string, quality: string, ...copies: ItemRecord[]): FavouriteItem => ({
  id,
  name,
  baseName: '',
  quality,
  code: 'xlg',
  category: 'glov',
  graphic: null,
  uniqueId: null,
  setItemId: null,
  invWidth: 2,
  invHeight: 2,
  copies,
  lastSeen: null,
})

const GRIP = entry('1a2b3c4d', 'Venom Grip', 'unique', copy('/Eikar#1a2b3c4d', 'Venom Grip'))
const SHAKO = entry(
  '0badc0de',
  'Harlequin Crest',
  'unique',
  copy('/Eikar#0badc0de', 'Harlequin Crest'),
  copy('/Lydia#0badc0de', 'Harlequin Crest', { ownerName: 'Lydia', folder: 'Archive', archived: true }),
)
const RING = entry('deadbeef', 'Bul-Kathos Wedding Band', 'set')
/** last place where a scan saw a favourite */
const SEEN: FavouriteLastSeen = {
  ownerType: 'character',
  ownerId: 'Season 1/Lydia',
  ownerName: 'Lydia',
  folder: 'Season 1',
  archived: true,
  location: 'equipped',
  x: 6,
  y: 0,
}
const list = (name: string, ...entries: FavouriteItem[]): FavouriteList => ({ name, entries })
const VIEW: FavouritesView = { lists: [list('Build', GRIP, SHAKO, RING), list('Lost', RING), list('runes')] }

let read: ReturnType<typeof vi.spyOn>

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.toasts.splice(0)
  favourites.lists = []
  moveBuffer.entries = []
  moveBuffer.notices = []
  read = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
})

const panel = async () => {
  const w = mount(FavouritesPanel)
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof panel>>
const opened = async () => {
  localStorage.setItem('favouritesPanel', 'open')
  return panel()
}
const entries = (w: Wrapper) => w.findAll('.entries li')
const choose = async (w: Wrapper, name: string) => {
  await w.get('select.list-select').setValue(name)
  await flushPromises()
}

describe('favourites panel: fold', () => {
  it('is folded by default: its title and ▸, without the lists', async () => {
    const w = await panel()
    expect(read).toHaveBeenCalledOnce()
    expect(w.get('.panel-title').text()).toBe('Favourites')
    const fold = w.get('button.fold')
    expect(fold.text()).toBe('▸')
    expect(fold.classes()).toContain('ghost')
    expect(fold.classes()).not.toContain('small')
    expect(fold.attributes('title')).toBe('Show the favourite lists')
    expect(fold.attributes('aria-expanded')).toBe('false')
    expect(w.find('.body').exists()).toBe(false)
  })

  it('opens and folds with ▸ / ▾, and remembers it', async () => {
    const w = await panel()
    await w.get('button.fold').trigger('click')
    expect(w.get('button.fold').text()).toBe('▾')
    expect(w.get('button.fold').attributes('title')).toBe('Hide the favourite lists')
    expect(w.get('button.fold').attributes('aria-expanded')).toBe('true')
    expect(w.find('.body').exists()).toBe(true)
    expect(localStorage.getItem('favouritesPanel')).toBe('open')
    w.unmount()
    const again = await panel()
    expect(again.find('.body').exists()).toBe(true)
    await again.get('button.fold').trigger('click')
    expect(again.find('.body').exists()).toBe(false)
    expect(localStorage.getItem('favouritesPanel')).toBe('closed')
  })
})

describe('favourites panel: chosen list', () => {
  it('holds the choice of the list and its button in the title strip, only when it is open', async () => {
    const w = await opened()
    const strip = w.get('.title-strip')
    expect([...strip.element.children].map((e) => e.classList[0])).toEqual([
      'ghost',
      'panel-title',
      'list-select',
      'small',
    ])
    await w.get('button.fold').trigger('click')
    expect(w.find('select.list-select').exists()).toBe(false)
    expect(w.find('button.to-buffer').exists()).toBe(false)
  })

  it('offers the lists, the first one chosen, and shows its items as tiles', async () => {
    const w = await opened()
    const select = w.get('select.list-select')
    expect(select.attributes('title')).toBe('Favourite list')
    expect(select.findAll('option').map((o) => o.text())).toEqual(['Build', 'Lost', 'runes'])
    expect((select.element as HTMLSelectElement).value).toBe('Build')
    const [grip, shako, ring] = entries(w)
    expect(grip.get('.type-icon').classes()).toContain('q-unique')
    expect(grip.get('.name').text()).toBe('Venom Grip')
    expect(grip.get('.name').classes()).toContain('q-unique')
    expect(grip.find('.times').exists()).toBe(false)
    expect(grip.classes()).not.toContain('missing')
    expect(shako.get('.times').text()).toBe('×2')
    expect(ring.classes()).toContain('missing')
    expect(ring.get('.name').classes()).toContain('q-set')
  })

  it('lays out its tiles like those of the buffer: name, owner, then place, each on its line', async () => {
    const w = await opened()
    expect(w.get('ul.entries').classes()).toContain('tile-grid')
    const [grip, shako, ring] = entries(w)
    expect(entries(w).map((e) => e.find('.item-tile').exists())).toEqual([true, true, true])
    expect(grip.get('.type-icon').classes()).not.toContain('small')
    expect(grip.get('.name').text()).toBe('Venom Grip')
    expect(grip.get('.owner').text()).toBe('Eikar')
    expect(grip.get('.place').text()).toBe('Inventory')
    expect(shako.get('.owner').text()).toBe('Eikar')
    expect(ring.get('.owner').text()).toBe('Not found')
    expect(ring.get('.place').text()).toBe('')
  })

  it('gives on two lines the last place where a missing item was seen: owner, then place', async () => {
    read.mockResolvedValue({ lists: [list('Build', { ...RING, lastSeen: SEEN })] })
    const w = await opened()
    const [ring] = entries(w)
    expect(ring.get('.owner').text()).toBe('Not found — last seen: Lydia (Season 1)')
    expect(ring.get('.place').text()).toBe('Equipment — Right ring')
  })

  it('gives the image of a tall item the height of its size, like the buffer', async () => {
    read.mockResolvedValue({ lists: [list('Build', { ...GRIP, invHeight: 3 })] })
    const w = await opened()
    expect(entries(w)[0].get('.type-icon').attributes('style')).toContain('height: 48px')
  })

  it('writes the name in the font of the interface, like the buffer, not in the one of the item names', async () => {
    const w = await opened()
    expect(entries(w).map((e) => e.get('.name').classes())).toEqual([
      expect.not.arrayContaining(['item-name']),
      expect.not.arrayContaining(['item-name']),
      expect.not.arrayContaining(['item-name']),
    ])
  })

  it('chooses another list, and remembers it; a list that is gone gives way to the first one', async () => {
    const w = await opened()
    await choose(w, 'runes')
    expect(localStorage.getItem('favouritesPanelList')).toBe('runes')
    expect(entries(w)).toHaveLength(0)
    expect(w.get('.list-empty').text()).toBe('This list is empty.')
    w.unmount()
    const again = await opened()
    expect((again.get('select.list-select').element as HTMLSelectElement).value).toBe('runes')
    localStorage.setItem('favouritesPanelList', 'Gone')
    const gone = await opened()
    expect((gone.get('select.list-select').element as HTMLSelectElement).value).toBe('Build')
  })

  it('says that there is no list yet', async () => {
    read.mockResolvedValue({ lists: [] })
    const w = await opened()
    expect(w.get('.empty').text()).toBe('No favourite list yet.')
    expect(w.find('select').exists()).toBe(false)
    expect(w.find('button.to-buffer').exists()).toBe(false)
  })

  it('signals the hovering of an item found, not the one of a missing item', async () => {
    const w = await opened()
    await entries(w)[1].trigger('mouseenter')
    await entries(w)[2].trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[SHAKO]])
  })
})

describe('favourites panel: long list', () => {
  const long = (name: string) =>
    list(name, ...Array.from({ length: 50 }, (_, n) => entry(`${name}${n}`, name, 'unique', copy(`${name}${n}`, name))))
  let end: ReturnType<typeof stubIntersectionObserver>
  beforeEach(() => {
    end = stubIntersectionObserver()
    read.mockResolvedValue({ lists: [long('Build'), long('Trade')] })
  })
  afterEach(() => vi.unstubAllGlobals())
  const tiles = (w: Wrapper) => w.findAll('.entry').length

  it('draws its first tiles, then more on the way to its end', async () => {
    const w = await opened()
    expect(tiles(w)).toBe(20)
    end.seen()
    await flushPromises()
    expect(tiles(w)).toBe(40)
  })

  it('starts another list from its beginning', async () => {
    const w = await opened()
    end.seen()
    await flushPromises()
    w.get('.entries').element.scrollLeft = 900
    await choose(w, 'Trade')
    expect(w.get('.entries').element.scrollLeft).toBe(0)
    expect(tiles(w)).toBe(20)
  })
})

describe('favourites panel: put in the buffer', () => {
  it('puts the chosen list in the buffer, by a framed button', async () => {
    const buffered = { reference: 'ref|grip', name: 'Venom Grip', itemId: '/Eikar#1a2b3c4d' } as BufferedItem
    const put = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue({
      favourites: VIEW,
      buffer: { entries: [buffered], removed: [], unverified: [] },
      added: ['Venom Grip'],
      alreadyInBuffer: [],
      notFound: [],
      firstCopyOnly: [],
    })
    const w = await opened()
    const button = w.get('button.to-buffer')
    expect(button.text()).toBe('Put in the buffer')
    expect(button.classes()).toEqual(expect.arrayContaining(['small']))
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('title')).toBe(
      'Add the items of this list found in the saves to the buffer; the list is unchanged',
    )
    await button.trigger('click')
    await flushPromises()
    expect(put).toHaveBeenCalledWith('Build')
    expect(moveBuffer.entries).toEqual([buffered])
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Put in the buffer: Venom Grip.']])
  })

  it.each([
    [
      'en',
      'Put in the buffer: Venom Grip, Shako. Already in the buffer: Mesh. Not found: Band. ' +
        'First copy only (duplicated identifier): Shako.',
      'Not found: Band.',
    ],
    [
      'fr',
      'Mis dans le tampon : Venom Grip, Shako. Déjà dans le tampon : Mesh. Introuvables : Band. ' +
        'Premier exemplaire seulement (identifiant en double) : Shako.',
      'Introuvables : Band.',
    ],
  ])('sums up what became of the items in a brief toast, a success only when one entered (%s)', async (...texts) => {
    const [language, some, none] = texts
    store.status = { language } as Status
    const answer = {
      favourites: VIEW,
      buffer: { entries: [], removed: [], unverified: [] },
      added: ['Venom Grip', 'Shako'],
      alreadyInBuffer: ['Mesh'],
      notFound: ['Band'],
      firstCopyOnly: ['Shako'],
    }
    vi.spyOn(api, 'favouritesToBuffer')
      .mockResolvedValueOnce(answer)
      .mockResolvedValueOnce({ ...answer, added: [], alreadyInBuffer: [], firstCopyOnly: [] })
    const w = await opened()
    for (let i = 0; i < 2; i++) {
      await w.get('button.to-buffer').trigger('click')
      await flushPromises()
    }
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['ok', some],
      ['info', none],
    ])
  })

  it('does not offer it for a list without an item found', async () => {
    const w = await opened()
    expect(w.get('button.to-buffer').attributes('disabled')).toBeUndefined()
    for (const name of ['Lost', 'runes']) {
      await choose(w, name)
      expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
    }
  })

  it('shows its refusal, cleared by the choice of another list', async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = await opened()
    await w.get('button.to-buffer').trigger('click')
    await flushPromises()
    expect(w.get('.refused.error-text').text()).toBe('No favourite list is named Build.')
    await choose(w, 'runes')
    expect(w.find('.refused').exists()).toBe(false)
  })
})
