/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type Mock, vi } from 'vitest'
import { h, KeepAlive, ref } from 'vue'
import {
  api,
  type BufferedItem,
  type BufferView,
  type DescribedItem,
  type FavouriteItem,
  type GameMode,
  type ItemPage,
  type ItemRecord,
  type Status,
} from '../../api'
import { confirmDialog, dialog } from '../../dialogs'
import { favourites } from '../../favourites'
import { LANGUAGES } from '../../i18n'
import { stubIntersectionObserver } from '../../intersectionObserver.fixture'
import { moveBuffer } from '../../moveBuffer'
import { store } from '../../store'
import DialogHost from '../common/DialogHost.vue'
import FolderBadge from '../common/owner/FolderBadge.vue'
import ItemsView from './ItemsView.vue'

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

const EMPTY: ItemPage = {
  total: 0,
  entryTotal: 0,
  page: 0,
  size: 150,
  entries: [],
  categories: [],
  qualities: [],
  owners: [],
}

/** view of the buffer answered by the API */
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })
/** item of the buffer that has this id */
const buffered = (itemId: string) => ({ reference: `ref|${itemId}`, name: itemId, itemId }) as BufferedItem

beforeEach(() => {
  // game mode shown that has saves (the case of an empty mode is tested apart)
  store.status = { language: 'en', itemLanguage: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  moveBuffer.entries = []
  vi.spyOn(api, 'items').mockResolvedValue(EMPTY)
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})

describe('text buttons of the filters', () => {
  it('the search examples are framed (not “ghost”)', async () => {
    const w = mount(ItemsView)
    await flushPromises()
    const examples = w.findAll('.examples button')
    expect(examples.map((b) => b.text())).toEqual(LANGUAGES.en.searchExamples)
    for (const b of examples) expect(b.classes()).toEqual(['small'])
  })
})

describe('export of the inventory', () => {
  it('puts the “Full export” button in the search window only, active even when the search finds nothing', async () => {
    const w = mount(ItemsView)
    await flushPromises()
    expect(w.get('.empty').text()).toBe('No item matches the search.')
    expect(w.findAll('button.export')).toHaveLength(1)
    const button = w.get('.filters-window button.export')
    expect(button.text()).toBe('Full export')
    expect(button.attributes('disabled')).toBeUndefined()
    await button.trigger('click')
    expect(w.findAll('.filters-window a[download]').map((a) => a.attributes('href'))).toEqual([
      '/api/items/export?format=csv',
      '/api/items/export?format=json',
      '/api/items/export?format=xlsx',
    ])
  })
})

function record(id: string): ItemRecord {
  const item = {
    name: `Objet ${id}`,
    baseName: `Objet ${id}`,
    code: 'hax',
    category: 'weap',
    quality: 'magic',
    properties: [],
    setBonuses: [],
    socketed: [],
  } as unknown as DescribedItem
  return { id, item, ownerType: 'character', ownerId: 'c', ownerName: 'Perso' } as ItemRecord
}

describe('keyboard navigation', () => {
  const PAGE: ItemPage = {
    ...EMPTY,
    total: 2,
    entryTotal: 2,
    entries: [
      { key: 'item:a', items: [record('a')] },
      { key: 'item:b', items: [record('b')] },
    ],
  }

  it('scrolls the list to the row selected by the arrows, not on a click', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(PAGE)
    if (!Element.prototype.scrollIntoView) Element.prototype.scrollIntoView = () => {}
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const w = mount(ItemsView)
    await flushPromises()

    await w.findAll('.list .row')[1].trigger('click')
    await flushPromises()
    expect(scroll).not.toHaveBeenCalled()

    await w.find('.layout').trigger('keydown', { key: 'ArrowUp' })
    await flushPromises()
    expect(scroll).toHaveBeenCalledTimes(1)
    expect(scroll).toHaveBeenCalledWith({ block: 'nearest' })
    const row = scroll.mock.contexts[0] as Element
    expect(row.classList.contains('sel')).toBe(true)
    expect(row.textContent).toContain('Objet a')

    await w.find('.layout').trigger('keydown', { key: 'ArrowDown' })
    await flushPromises()
    expect(scroll).toHaveBeenCalledTimes(2)
    expect((scroll.mock.contexts[1] as Element).textContent).toContain('Objet b')
  })
})

const STUBS = ['ItemTooltip', 'SetPanel', 'UniquePanel', 'RunewordPanel', 'ItemBadges', 'ItemTypeIcon']

/** parameters of the default search, first page */
const DEFAULTS = {
  q: '',
  category: '',
  code: '',
  quality: '',
  scope: 'all',
  owner: '',
  ethereal: false,
  buffered: false,
  minSockets: '',
  sort: 'name',
  page: 0,
  size: 150,
}

/** an item found, with its owner and its location */
function rec(id: string, item: Partial<DescribedItem> = {}, other: Partial<ItemRecord> = {}): ItemRecord {
  return {
    id,
    item: {
      name: id,
      baseName: id,
      code: 'xxx',
      category: 'misc',
      quality: 'normal',
      qualityLabel: 'Normal',
      runeword: false,
      quantity: null,
      defense: null,
      properties: [],
      invWidth: null,
      invHeight: null,
      ...item,
    } as DescribedItem,
    ownerType: 'character',
    ownerId: 'c1',
    ownerName: 'Lydia',
    ownerClass: null,
    folder: '',
    archived: false,
    location: 'inventory',
    locationLabel: 'Inventory',
    x: 0,
    y: 0,
    contentHash: `content of ${id}`,
    compact: false,
    duplicateId: false,
    ...other,
  }
}

/** page of results: each group is a list of items (a single item: a plain row) */
function page(groups: ItemRecord[][], extra: Partial<ItemPage> = {}): ItemPage {
  return {
    ...EMPTY,
    total: groups.flat().length,
    entryTotal: groups.length,
    entries: groups.map((items) => ({ key: 'g:' + items[0].id, items })),
    ...extra,
  }
}

/** promise resolved or rejected by hand, for the answers that cross */
function deferred<T>() {
  let resolve!: (v: T) => void
  let reject!: (e: unknown) => void
  const promise = new Promise<T>((res, rej) => {
    resolve = res
    reject = rej
  })
  return { promise, resolve, reject }
}

describe('search', () => {
  // a view left mounted would search again at each new scan of the next tests
  enableAutoUnmount(afterEach)

  /** the searches of the tab, without those that read every value of the filters (one item per page) */
  let items: Mock<typeof api.items>

  beforeEach(() => {
    store.toasts.splice(0)
    store.revision = 0
    items = vi.fn<typeof api.items>(async () => ({ ...EMPTY, entries: [] }))
    vi.spyOn(api, 'items').mockImplementation(async (p) => (p.size === 1 ? EMPTY : items(p)))
  })

  async function view(attachTo?: HTMLElement) {
    const w = mount(ItemsView, { global: { stubs: STUBS }, attachTo })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof view>>
  /** a search asked by the user, by another sort; a new scan reads the same search again */
  async function newSearch(w: W, sort = 'owner') {
    await w.get('.toolbar select').setValue(sort)
    await flushPromises()
  }
  const text = (s: string) => s.replace(/\s+/g, ' ').trim()
  const lastQuery = () => items.mock.calls.at(-1)![0]
  const chip = (w: W, label: string) => w.findAll('.chip').find((c) => text(c.text()).startsWith(label + ' '))!
  /** name and lower line of each row of the list, separated by “|” */
  const names = (row: ReturnType<W['get']>) => row.findAll('.col-name > div').map((d) => text(d.text())).join(' | ')
  const rows = (w: W) => w.findAll('.list .row').map(names)
  /** owner and location (or number of copies and owners), separated by “|” */
  const owner = (row: ReturnType<W['get']>) => row.findAll('.col-owner > div').map((d) => text(d.text())).join(' | ')
  const preview = (w: W) => w.findAll('.results .card-column .where > div').map((d) => text(d.text()))

  describe('when it opens', () => {
    it('runs the default search and puts the cursor in the search field', async () => {
      const w = await view(document.body)
      expect(items).toHaveBeenCalledTimes(1)
      expect(lastQuery()).toEqual(DEFAULTS)
      expect(document.activeElement).toBe(w.get('input[type=search]').element)
    })

    it('shows “…” and “searching…” until the answer arrives', async () => {
      items.mockReturnValue(new Promise(() => {}))
      const w = await view()
      expect(text(w.get('.toolbar > div').text())).toBe('… items · searching…')
      expect(w.find('.list .empty').exists()).toBe(false)
      expect(w.findAll('.block-title').map((b) => b.text())).toEqual(['Saves', 'Options'])
      expect(w.findAll('select.owner option').map((o) => o.text())).toEqual(['All'])
    })

    it('shows the number of items and of rows, or “No item matches the search.” without a result', async () => {
      const w = await view()
      expect(text(w.get('.toolbar > div').text())).toBe('0 items · 0 rows')
      expect(w.get('.list .empty').text()).toBe('No item matches the search.')
      expect(w.find('.results-foot button').exists()).toBe(false)
    })
    it.each([
      ['en', ['0 items · 0 rows', '1 item · 1 row', '3 items · 1 row', '12 items · 7 rows']],
      ['fr', ['0 objet · 0 ligne', '1 objet · 1 ligne', '3 objets · 1 ligne', '12 objets · 7 lignes']],
    ] as const)('agrees the numbers of items and of rows found in %s', async (language, texts) => {
      store.status = { ...store.status!, language }
      const shown = []
      for (const [total, entryTotal] of [[0, 0], [1, 1], [3, 1], [12, 7]]) {
        items.mockResolvedValue({ ...EMPTY, total, entryTotal })
        shown.push(text((await view()).get('.toolbar > div').text()))
      }
      expect(shown).toEqual(texts)
    })

    it('in French, “… objets” until the answer arrives', async () => {
      store.status = { ...store.status!, language: 'fr' }
      items.mockReturnValue(new Promise(() => {}))
      expect(text((await view()).get('.toolbar > div').text())).toBe('… objets · recherche…')
    })

    it('says that the game mode shown has no save, instead of “No item matches the search.”', async () => {
      store.status = { ...store.status!, gameMode: { gameKind: 'expansion', hardcore: false }, gameModes: [ROTW] }
      const w = await view()
      expect(w.get('.list .empty').text()).toBe('No save in Expansion, Softcore.')
    })
  })

  describe('searched text', () => {
    beforeEach(() => vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] }))
    afterEach(() => vi.useRealTimers())

    it('waits 220 ms after the last keystroke before searching', async () => {
      const w = await view()
      await w.get('input[type=search]').setValue('sha')
      await vi.advanceTimersByTimeAsync(200)
      await w.get('input[type=search]').setValue('shako')
      await vi.advanceTimersByTimeAsync(219)
      expect(items).toHaveBeenCalledTimes(1)
      await vi.advanceTimersByTimeAsync(1)
      expect(items).toHaveBeenCalledTimes(2)
      expect(lastQuery()).toEqual({ ...DEFAULTS, q: 'shako' })
    })

    it('“Show more” clicked during the wait searches the new text at once, in place of the rows', async () => {
      items.mockImplementation(async (p) => page([[rec(`${p.q}${p.page}`)]], { total: 3, entryTotal: 3 }))
      const w = await view()
      await w.get('input[type=search]').setValue('sha')
      await w.get('.results-foot button').trigger('click')
      await flushPromises()
      expect(rows(w)).toEqual(['sha0 | Normal'])
      await vi.advanceTimersByTimeAsync(220)
      expect(items).toHaveBeenCalledTimes(2)
      await w.get('.results-foot button').trigger('click')
      await flushPromises()
      expect(rows(w)).toEqual(['sha0 | Normal', 'sha1 | Normal'])
    })

    it('an example fills the search field', async () => {
      const w = await view()
      await w.findAll('.examples button')[1].trigger('click')
      expect((w.get('input[type=search]').element as HTMLInputElement).value).toBe('ber|jah')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toEqual({ ...DEFAULTS, q: 'ber|jah' })
    })
  })

  describe('filters', () => {
    const FACETS = page([], {
      qualities: [
        { key: 'unique', label: 'Unique', count: 3 },
        { key: 'runeword', label: 'Runeword', count: 2 },
      ],
      categories: [
        { key: 'char', label: 'Charms', count: 5 },
        { key: 'weap', label: 'Weapons', count: 4 },
      ],
      owners: [{ key: 'c1', label: 'Lydia', count: 7 }],
      codes: [
        { key: 'cm1', label: 'Small Charm', count: 2 },
        { key: 'cm3,cm4', label: 'Grand Charm', count: 3 },
      ],
    })

    beforeEach(() => {
      items.mockImplementation(async () => ({ ...FACETS, entries: [] }))
    })

    it('chooses the saves searched', async () => {
      const w = await view()
      expect(w.get('.filters [role="group"]').attributes('aria-label')).toBe('Saves')
      const seg = w.findAll('.filters [role="group"] button')
      expect(seg.map((b) => b.text())).toEqual(['All', 'Active', 'Archived'])
      expect(seg.map((b) => b.classes('on'))).toEqual([true, false, false])
      await seg[1].trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, scope: 'active' })
      expect(seg.map((b) => b.classes('on'))).toEqual([false, true, false])
      await seg[2].trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, scope: 'archived' })
      await seg[0].trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual(DEFAULTS)
    })

    it('the quality chips have the colour of their quality and filter, a second click removes them', async () => {
      const w = await view()
      const unique = chip(w, 'Unique')
      expect(text(unique.text())).toBe('Unique 3')
      expect(unique.classes()).toEqual(['chip', 'q-unique'])
      expect(chip(w, 'Runeword').classes()).toEqual(['chip', 'q-runeword'])
      await unique.trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, quality: 'unique' })
      expect(chip(w, 'Unique').classes('on')).toBe(true)
      await chip(w, 'Unique').trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual(DEFAULTS)
      expect(items).toHaveBeenCalledTimes(3)
    })

    it('a type chip filters by category; the charms offer their sizes', async () => {
      const w = await view()
      expect(w.find('.sub-types').exists()).toBe(false)
      await chip(w, 'Weapons').trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, category: 'weap' })
      expect(w.find('.sub-types').exists()).toBe(false)

      await chip(w, 'Charms').trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, category: 'char' })
      const sub = w.findAll('.sub-types .chip')
      expect(sub.map((c) => text(c.text()))).toEqual(['Small Charm 2', 'Grand Charm 3'])
      expect(sub.map((c) => c.find('item-type-icon-stub').attributes('code'))).toEqual(['cm1', 'cm3'])
      expect(sub.map((c) => c.find('item-type-icon-stub').attributes('category'))).toEqual(['char', 'char'])

      await sub[1].trigger('click')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, category: 'char', code: 'cm3,cm4' })
      expect(w.findAll('.sub-types .chip').map((c) => c.classes('on'))).toEqual([false, true])
    })

    it('changing the category clears the charm size, in a single search', async () => {
      const w = await view()
      await chip(w, 'Charms').trigger('click')
      await flushPromises()
      await w.findAll('.sub-types .chip')[0].trigger('click')
      await flushPromises()
      const before = items.mock.calls.length
      await chip(w, 'Weapons').trigger('click')
      await flushPromises()
      expect(items.mock.calls.length).toBe(before + 1)
      expect(lastQuery()).toEqual({ ...DEFAULTS, category: 'weap' })
    })

    it('hides the charm sizes when the category has none', async () => {
      items.mockImplementation(async () => ({ ...FACETS, entries: [], codes: [] }))
      const w = await view()
      await chip(w, 'Charms').trigger('click')
      await flushPromises()
      expect(w.find('.sub-types').exists()).toBe(false)
    })

    it('filters the ethereal items, the number of sockets, the owner, and sorts', async () => {
      const w = await view()
      await w.get('input[type=checkbox]').setValue(true)
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, ethereal: true })

      const [sockets, owner] = w.findAll('.opt select')
      expect(sockets.findAll('option').map((o) => o.text())).toEqual(['—', '1', '2', '3', '4', '5', '6'])
      const socketsSelect = sockets.element as HTMLSelectElement
      socketsSelect.selectedIndex = 4
      await sockets.trigger('change')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, ethereal: true, minSockets: 4 })

      expect(owner.findAll('option').map((o) => o.text())).toEqual(['All', 'Lydia (7)'])
      await owner.setValue('c1')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, ethereal: true, minSockets: 4, owner: 'c1' })

      await w.get('.toolbar select').setValue('level')
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, ethereal: true, minSockets: 4, owner: 'c1', sort: 'level' })
    })

    it('“In the buffer only” keeps the items of the buffer, with the text and the other filters', async () => {
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
      const w = await view()
      const option = w.findAll('label.opt').find((l) => text(l.text()) === 'In the buffer only')!
      const options = w.findAll('label.opt').map((l) => text(l.text()))
      expect(options.slice(0, 2)).toEqual(['Ethereal only', 'In the buffer only'])
      await option.get('input[type=checkbox]').setValue(true)
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, buffered: true })

      await w.get('input[type=search]').setValue('shako')
      await chip(w, 'Unique').trigger('click')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toEqual({ ...DEFAULTS, buffered: true, q: 'shako', quality: 'unique' })
      vi.useRealTimers()
    })

    it('“Reset filters” clears every filter, except the sort', async () => {
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
      const w = await view()
      await w.get('input[type=search]').setValue('rune')
      await w.findAll('.filters [role="group"] button')[2].trigger('click')
      await chip(w, 'Unique').trigger('click')
      await w.get('input[type=checkbox]').setValue(true)
      await w.findAll('input[type=checkbox]')[1].setValue(true)
      await w.get('.toolbar select').setValue('owner')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toMatchObject({ q: 'rune', scope: 'archived', quality: 'unique', ethereal: true })
      expect(lastQuery()).toMatchObject({ buffered: true })

      await w.get('.filter-strip .active > button').trigger('click')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toEqual({ ...DEFAULTS, sort: 'owner' })
      vi.useRealTimers()
    })
  })

  describe('active filters, above the results', () => {
    const FACETS = page([], {
      qualities: [{ key: 'unique', label: 'Unique', count: 3 }],
      categories: [{ key: 'char', label: 'Charms', count: 5 }],
      codes: [{ key: 'cm1', label: 'Small Charm', count: 2 }],
      owners: [{ key: 'c1', label: 'Lydia', count: 7 }],
    })
    const strip = (w: W) => text(w.get('.filter-strip .active').text())
    const chips = (w: W) => w.findAll('.filter-strip li')
    const chipTexts = (w: W) => chips(w).map((c) => text(c.text()))
    const cross = (w: W, label: string) => chips(w).find((c) => text(c.text()).startsWith(label))!.get('button')

    beforeEach(() => {
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
      items.mockImplementation(async () => ({ ...FACETS, entries: [] }))
    })
    afterEach(() => vi.useRealTimers())

    /** sets every filter of the search window */
    async function setAll(w: W) {
      await w.get('input[type=search]').setValue(' shako ')
      await w.findAll('.filters [role="group"] button')[1].trigger('click')
      await chip(w, 'Unique').trigger('click')
      await chip(w, 'Charms').trigger('click')
      await flushPromises()
      await chip(w, 'Small Charm').trigger('click')
      const [ethereal, buffered] = w.findAll('.filters input[type=checkbox]')
      await ethereal.setValue(true)
      await buffered.setValue(true)
      const [sockets, owner] = w.findAll('.opt select')
      ;(sockets.element as HTMLSelectElement).selectedIndex = 3
      await sockets.trigger('change')
      await owner.setValue('c1')
      await vi.advanceTimersByTimeAsync(220)
    }

    it.each([
      ['en', 'No filter.'],
      ['fr', 'Aucun filtre.'],
    ] as const)('says in %s that there is none; the sort and blank text are not filters', async (language, said) => {
      store.status = { ...store.status!, language }
      const w = await view()
      await w.get('.toolbar select').setValue('owner')
      await w.get('input[type=search]').setValue('  ')
      expect(strip(w)).toBe(said)
      expect(chips(w)).toEqual([])
      expect(w.find('.filter-strip button').exists()).toBe(false)
    })

    it('shows one chip per filter, its name and its value, in the order of the search window', async () => {
      const w = await view()
      await setAll(w)
      expect(strip(w)).toMatch(/^Filters: /)
      expect(chipTexts(w)).toEqual([
        'Search shako ✕',
        'Saves Active ✕',
        'Quality Unique ✕',
        'Type Charms ✕',
        'Type Small Charm ✕',
        'Ethereal only ✕',
        'In the buffer only ✕',
        'Min. sockets 3 ✕',
        'Owner Lydia ✕',
      ])
    })

    it('says “Filtres :” in French', async () => {
      store.status = { ...store.status!, language: 'fr' }
      const w = await view()
      await w.get('.filters input[type=checkbox]').setValue(true)
      expect(strip(w)).toBe('Filtres : Éthérés uniquement ✕ Réinitialiser les filtres')
      expect(cross(w, 'Éthérés').attributes('title')).toBe('Retirer ce filtre')
    })

    it('the cross of a chip removes its filter alone', async () => {
      const w = await view()
      await setAll(w)
      const all = {
        ...DEFAULTS,
        q: ' shako ',
        scope: 'active',
        quality: 'unique',
        category: 'char',
        code: 'cm1',
        ethereal: true,
        buffered: true,
        minSockets: 3,
        owner: 'c1',
      }
      expect(lastQuery()).toEqual(all)
      const left: Record<string, unknown> = { ...all }
      for (const [label, name] of [
        ['Search', 'q'],
        ['Saves', 'scope'],
        ['Quality', 'quality'],
        ['Type Small', 'code'],
        ['Ethereal', 'ethereal'],
        ['In the buffer', 'buffered'],
        ['Min. sockets', 'minSockets'],
        ['Owner', 'owner'],
        ['Type Charms', 'category'],
      ] as const) {
        expect(cross(w, label).attributes('title')).toBe('Remove this filter')
        await cross(w, label).trigger('click')
        await vi.advanceTimersByTimeAsync(220)
        left[name] = DEFAULTS[name]
        expect(lastQuery()).toEqual(left)
      }
      expect(strip(w)).toBe('No filter.')
    })

    it('the cross of the type also removes the size of the charms, in a single search', async () => {
      const w = await view()
      await setAll(w)
      const before = items.mock.calls.length
      await cross(w, 'Type Charms').trigger('click')
      await flushPromises()
      expect(items.mock.calls.length).toBe(before + 1)
      expect(lastQuery()).toMatchObject({ category: '', code: '', quality: 'unique' })
    })

    it('“Reset filters” removes them all and keeps the sort', async () => {
      const w = await view()
      await w.get('.toolbar select').setValue('owner')
      await setAll(w)
      const reset = w.get('.filter-strip .active > button')
      expect(reset.text()).toBe('Reset filters')
      await reset.trigger('click')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toEqual({ ...DEFAULTS, sort: 'owner' })
      expect(strip(w)).toBe('No filter.')
    })

    it('keeps the name of a value that the last results no longer offer', async () => {
      const w = await view()
      await setAll(w)
      items.mockResolvedValue(EMPTY)
      store.revision++
      await flushPromises()
      expect(chipTexts(w)).toEqual(
        expect.arrayContaining(['Quality Unique ✕', 'Type Charms ✕', 'Type Small Charm ✕', 'Owner Lydia ✕']),
      )
    })

    it('gives the focus to the list once a chip or the reset is gone, so that the arrows still work', async () => {
      const w = await view(document.body)
      const list = w.get('.list').element
      await setAll(w)
      await cross(w, 'Quality').trigger('click')
      expect(document.activeElement).toBe(list)
      w.get<HTMLInputElement>('input[type=search]').element.focus()
      await w.get('.filter-strip .active > button').trigger('click')
      expect(document.activeElement).toBe(list)
    })

    it.each([
      ['en', 'Click a row to see the item. ↑ ↓ to navigate.'],
      ['fr', "Cliquez sur une ligne pour voir l'objet. ↑ ↓ pour naviguer."],
    ] as const)('gives the help of the list in %s, with or without a filter', async (language, help) => {
      store.status = { ...store.status!, language }
      const w = await view()
      expect(w.get('.filter-strip .help').text()).toBe(help)
      await w.get('.filters input[type=checkbox]').setValue(true)
      expect(w.get('.filter-strip .help').text()).toBe(help)
    })
  })

  it('searches again after a new scan', async () => {
    await view()
    store.revision++
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(2)
    expect(lastQuery()).toEqual(DEFAULTS)
  })

  describe('rows', () => {
    it('shows the name, the quantity of a stack, the base, the quality, the owner and the location', async () => {
      items.mockResolvedValue(
        page([
          [rec('Cap')],
          [rec('Harlequin Crest', { baseName: 'Shako', quality: 'unique', qualityLabel: 'Unique' })],
          [rec('Key', { quantity: 3 }, { ownerType: 'stash', ownerName: 'Shared', locationLabel: 'Tab 1' })],
          [rec('Ber Rune', { quantity: 1 }, { archived: true, folder: 'old' })],
          [rec('Spirit', { baseName: 'Monarch', quality: 'normal', qualityLabel: 'Runeword', runeword: true })],
        ]),
      )
      const w = await view()
      expect(rows(w)).toEqual([
        'Cap | Normal',
        'Harlequin Crest | Shako · Unique',
        'Key ×3 | Normal',
        'Ber Rune | Normal',
        'Spirit | Monarch · Runeword',
      ])
      const r = w.findAll('.list .row')
      expect(r.map((x) => x.get('.item-name').classes())).toEqual([
        ['q-normal', 'item-name'],
        ['q-unique', 'item-name'],
        ['q-normal', 'item-name'],
        ['q-normal', 'item-name'],
        ['q-runeword', 'item-name'],
      ])
      expect(owner(r[2])).toBe('Shared | Tab 1')
      expect(owner(r[3])).toBe('Lydia old | Inventory')
      expect(r[3].getComponent(FolderBadge).text()).toBe('old')
      expect(r[0].find('.badge.archived').exists()).toBe(false)
      expect(w.find('.list .empty').exists()).toBe(false)
      expect(text(w.get('.toolbar > div').text())).toBe('5 items · 5 rows')
    })

    it('the name of the owner opens its sheet, on the item', async () => {
      items.mockResolvedValue(page([[rec('Key', {}, { ownerType: 'stash', ownerId: 's1', ownerName: 'Shared' })]]))
      const w = await view()
      await w.get('.list .row .owner-link').trigger('click')
      expect(store.navigate).toEqual({ kind: 'stash', id: 's1', itemId: 'Key' })
      expect(w.find('.list .row.sel').exists()).toBe(false)
    })
  })

  describe('card of the item', () => {
    it('a click selects the item and shows its card, its owner and its location', async () => {
      vi.mocked(api.favourites).mockResolvedValue({
        lists: [{ name: 'Build', entries: [{ id: 'g', copies: [{ id: 'Shako' }] }] }],
      } as never)
      items.mockResolvedValue(
        page([
          [rec('Shako', {}, { ownerClass: 'Sorceress' })],
          [rec('Jewel', { invWidth: 1, invHeight: 1 }, { archived: true, folder: 'old', locationLabel: 'Cube' })],
        ]),
      )
      const w = await view()
      const r = w.findAll('.list .row')
      await r[0].trigger('click')
      expect(r.map((x) => x.classes('sel'))).toEqual([true, false])
      expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Shako' })
      expect(w.findComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe('Shako')
      // the block of the favourite lists comes after the lines of the owner, of the location and of the size
      const lists = w.get('.item-favourite-lists').element
      expect(w.get('.where').element.compareDocumentPosition(lists) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
      expect(w.findComponent({ name: 'SetPanel' }).props()).toMatchObject({ itemId: 'Shako' })
      expect(w.findComponent({ name: 'UniquePanel' }).props()).toMatchObject({ itemId: 'Shako' })
      expect(w.findComponent({ name: 'RunewordPanel' }).props()).toMatchObject({
        item: expect.objectContaining({ name: 'Shako' }),
        itemId: 'Shako',
      })
      expect(preview(w)).toEqual(['Owner: Lydia (Sorceress)', 'Location: Inventory'])

      await r[1].trigger('click')
      expect(preview(w)).toEqual(['Owner: Lydia', 'Location: Cube', 'Inventory size: 1 × 1 cells', 'Archived in “old”'])
      expect(w.get('.where').getComponent(FolderBadge).text()).toBe('Archived in “old”')
    })

    it('keeps the selected item after a new search if it is still found, otherwise clears it', async () => {
      items.mockImplementation(async () => page([[rec('a')], [rec('b')]]))
      const w = await view()
      await w.findAll('.list .row')[1].trigger('click')
      store.revision++
      await flushPromises()
      expect(preview(w)).toEqual(['Owner: Lydia', 'Location: Inventory'])
      expect(w.findAll('.list .row')[1].classes('sel')).toBe(true)

      items.mockImplementation(async () => page([[rec('a')]]))
      store.revision++
      await flushPromises()
      expect(w.find('item-tooltip-stub').exists()).toBe(false)
      expect(w.find('.card-column').exists()).toBe(false)
    })

    it('has no column until an item is chosen, then docks the card at the right of the rows', async () => {
      items.mockResolvedValue(page([[rec('a')]]))
      const w = await view()
      const beside = () => [...w.get('.results > .card-beside').element.children].map((e) => e.classList[0])
      expect(beside()).toEqual(['list'])
      await w.get('.list .row').trigger('click')
      expect(beside()).toEqual(['list', 'card-column'])
      expect(w.get('.card-column').classes()).toEqual(['card-column'])
    })

    it('✕ closes the card and clears the selection', async () => {
      items.mockResolvedValue(page([[rec('a')]]))
      const w = await view()
      await w.get('.list .row').trigger('click')
      await w.get('.card-column button.close').trigger('click')
      expect(w.find('.card-column').exists()).toBe(false)
      expect(w.get('.list .row').classes('sel')).toBe(false)
    })

    describe('Escape', () => {
      const press = async (target: Element, key = 'Escape') => {
        target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
        await flushPromises()
      }
      /** the tab with the card of its only item */
      async function chosen() {
        items.mockResolvedValue(page([[rec('a')]]))
        const w = await view(document.body)
        await w.get('.list .row').trigger('click')
        return w
      }
      const state = (w: W) => [w.find('.card-column').exists(), w.find('.row.sel').exists()]

      it('closes the card like its cross, wherever the focus is; another press or key does nothing', async () => {
        const w = await chosen()
        await press(document.body, 'Enter')
        expect(state(w)).toEqual([true, true])
        for (let i = 0; i < 2; i++) {
          await press(document.body)
          expect(state(w)).toEqual([false, false])
          expect(document.activeElement).toBe(w.get('.list .row').element)
        }
      })

      it('closes the menu of the export first', async () => {
        const w = await chosen()
        await w.get('button.export').trigger('click')
        const menu = () => w.find('.export-menu [role="menu"]').exists()
        for (const from of ['.export-menu [role="menuitem"]', 'button.export']) {
          if (!menu()) await w.get('button.export').trigger('click')
          await press(w.get(from).element)
          expect([from, menu(), ...state(w)]).toEqual([from, false, true, true])
        }
        await press(document.body)
        expect(state(w)).toEqual([false, false])
      })

      it('closes the menu of a star first, even when the menu has lost the focus', async () => {
        const w = await chosen()
        await w.get('.favourite-buttons .star').trigger('click')
        await press(document.body)
        expect([w.find('.favourite-buttons [role="menu"]').exists(), ...state(w)]).toEqual([false, true, true])
        await press(document.body)
        expect(state(w)).toEqual([false, false])
      })

      it('leaves the card open while a window is open; a search field that holds a text is emptied first', async () => {
        const w = await chosen()
        void confirmDialog('Sure?', '')
        const dialogs = mount(DialogHost, { attachTo: document.body })
        await flushPromises()
        await press(document.body)
        expect(state(w)).toEqual([true, true])
        await press(dialogs.get('.dialog').element)
        expect([dialog.current, ...state(w)]).toEqual([null, true, true])

        const field = w.get<HTMLInputElement>('input[type="search"]')
        await field.setValue('ring')
        expect(w.get('.filter-strip').text()).toContain('ring')
        await press(field.element)
        expect([field.element.value, ...state(w)]).toEqual(['', true, true])
        expect(w.get('.filter-strip').text()).not.toContain('ring')
        await press(field.element)
        expect(state(w)).toEqual([false, false])
      })

      it('leaves the card open while another tab is shown', async () => {
        items.mockResolvedValue(page([[rec('a')]]))
        const shown = ref(true)
        const w = mount(() => h(KeepAlive, null, [shown.value ? h(ItemsView) : h('p')]), {
          global: { stubs: STUBS },
          attachTo: document.body,
        })
        await flushPromises()
        await w.get('.list .row').trigger('click')
        shown.value = false
        await flushPromises()
        await press(document.body)
        shown.value = true
        await flushPromises()
        expect(w.find('.card-column').exists()).toBe(true)
        await press(document.body)
        expect(w.find('.card-column').exists()).toBe(false)
      })
    })
  })

  describe('grouped copies', () => {
    const lydia = { ownerId: 'c1', ownerName: 'Lydia' }
    // runeword unknown to the game data: the backend names it like its base
    const unknownRuneword = { name: 'Monarch', baseName: 'Monarch', runeword: true, qualityLabel: 'Runeword' }
    const GROUP = [rec('s1', unknownRuneword, lydia), rec('s2', unknownRuneword, lydia)]

    it('a banner sums up the group: name, common base type, quality, count and owners', async () => {
      const owners = ['A', 'B', 'C', 'D', 'E']
      const harle = (i: number) =>
        rec('h' + i, { name: 'Harlequin Crest', baseName: 'Shako', quality: 'unique', qualityLabel: 'Unique' }, {
          ownerId: owners[i],
          ownerName: owners[i],
        })
      const spirit = (id: string, base: string) =>
        rec(id, { name: 'Spirit', baseName: base, qualityLabel: 'Runeword', runeword: true }, lydia)
      items.mockResolvedValue(
        page([
          [harle(0), harle(1), harle(0), harle(2), harle(3), harle(4)],
          [spirit('sp1', 'Monarch'), spirit('sp2', 'Crystal Sword')],
          GROUP,
        ]),
      )
      const w = await view()
      const banners = w.findAll('.group-row')
      expect(banners.map(names)).toEqual([
        'Harlequin Crest | Shako · Unique',
        'Spirit | Runeword',
        'Monarch | Runeword',
      ])
      // the chevron is drawn (not a “▾” character, which the font of the names reduced to a comma)
      const chevrons = banners.map((b) => b.get('.item-name .chevron').element.tagName.toLowerCase())
      expect(chevrons).toEqual(['svg', 'svg', 'svg'])
      expect(banners[0].get('.chevron').attributes('aria-hidden')).toBe('true')
      expect(banners.map(owner)).toEqual(['×6 copies | A, B, C +2', '×2 copies | Lydia', '×2 copies | Lydia'])
      expect(banners[1].get('.item-name').classes()).toContain('q-runeword')
      expect(banners.map((b) => b.attributes('aria-expanded'))).toEqual(['false', 'false', 'false'])
      expect(w.findAll('.row.child')).toHaveLength(0)
    })

    it('the banner has the same column of buttons as a result, empty', async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      const results = w.findAll('.list > .result')
      expect(results.map((r) => [...r.element.children].map((c) => c.classList[0]))).toEqual([
        ['row', 'row-buttons'],
        ['row', 'row-buttons'],
      ])
      expect(results[0].get('.row').classes()).toContain('group-row')
      expect(results[0].get('.row-buttons').element.children).toHaveLength(0)
    })

    it('a click opens the group without selecting a copy; a second click closes it', async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      const banner = w.get('.group-row')
      await banner.trigger('click')
      expect(banner.attributes('aria-expanded')).toBe('true')
      expect(banner.classes('open')).toBe(true)
      expect(w.findAll('.row.child')).toHaveLength(2)
      expect(w.find('.row.sel').exists()).toBe(false)
      expect(w.find('.card-column').exists()).toBe(false)

      await banner.trigger('click')
      expect(banner.attributes('aria-expanded')).toBe('false')
      expect(banner.classes('open')).toBe(false)
      expect(w.findAll('.row.child')).toHaveLength(0)
    })

    it('a click beside the banner, in its empty column of buttons, also opens and closes the group', async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      const [banner, plain] = w.findAll('.list > .result')
      for (const beside of [banner.get('.row-buttons'), banner]) {
        await beside.trigger('click')
        expect(w.get('.group-row').attributes('aria-expanded')).toBe('true')
        await beside.trigger('click')
        expect(w.get('.group-row').attributes('aria-expanded')).toBe('false')
      }
      // beside a plain row, it selects nothing
      await plain.get('.row-buttons').trigger('click')
      expect(w.find('.row.sel').exists()).toBe(false)
    })

    it('each copy of an open group shows the lines that differ, not a result alone', async () => {
      const shako = (id: string, defense: number) =>
        rec(id, { name: 'Harlequin Crest', defense, properties: ['+2 to All Skills'] })
      items.mockResolvedValue(
        page([[shako('h1', 141), shako('h2', 98)], [rec('x', { defense: 12, properties: ['+1 to Light Radius'] })]]),
      )
      const w = await view()
      expect(w.find('.differences').exists()).toBe(false)
      await w.get('.group-row').trigger('click')
      expect(w.findAll('.row.child .differences').map((d) => d.text())).toEqual(['Defense: 141', 'Defense: 98'])
      expect(w.findAll('.differences')).toHaveLength(2)
    })

    it('opening a group keeps the item shown', async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      await w.findAll('.list .row')[1].trigger('click')
      await w.get('.group-row').trigger('click')
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('x')
    })

    it.each([0, 1])('closing a group removes the selection of its copy %i and closes the card', async (copy) => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      await w.get('.group-row').trigger('click')
      await w.findAll('.row.child')[copy].trigger('click')
      expect(w.findAll('.row.child').map((c) => c.classes('sel'))).toEqual([copy === 0, copy === 1])
      expect(w.find('.card-column').exists()).toBe(true)

      await w.get('.group-row').trigger('click')
      expect(w.find('.row.sel').exists()).toBe(false)
      expect(w.find('.card-column').exists()).toBe(false)
    })

    it('closing a group keeps a selection made outside the group', async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      await w.get('.group-row').trigger('click')
      await w.findAll('.list .row').at(-1)!.trigger('click')
      await w.get('.group-row').trigger('click')
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('x')
      expect(w.get('.group-row').classes('sel')).toBe(false)
    })

    it('a new search closes the groups', async () => {
      items.mockImplementation(async () => page([GROUP.map((r) => ({ ...r }))]))
      const w = await view()
      await w.get('.group-row').trigger('click')
      expect(w.findAll('.row.child')).toHaveLength(2)
      await w.findAll('.row.child')[1].trigger('click')
      await newSearch(w)
      expect(w.findAll('.row.child')).toHaveLength(0)
      // the copy shown is still found: the closed banner carries the selection
      expect(w.get('.group-row').classes('sel')).toBe(true)
    })
  })

  describe('keyboard', () => {
    beforeEach(() => {
      Element.prototype.scrollIntoView = () => {}
    })
    const key = async (w: W, k: string) => {
      await w.get('.layout').trigger('keydown', { key: k })
      await flushPromises()
    }
    const selected = (w: W) => w.findComponent({ name: 'SetPanel' }).props('itemId')

    it('without a result, the arrows do nothing', async () => {
      const w = await view()
      await key(w, 'ArrowDown')
      expect(w.find('item-tooltip-stub').exists()).toBe(false)
    })

    it('the down arrow starts at the first item and stops at the last one; the other keys are ignored', async () => {
      items.mockResolvedValue(page([[rec('a')], [rec('b')]]))
      const w = await view()
      await key(w, 'Enter')
      expect(w.find('item-tooltip-stub').exists()).toBe(false)
      for (const [k, id] of [['ArrowDown', 'a'], ['ArrowDown', 'b'], ['ArrowDown', 'b'], ['ArrowUp', 'a']]) {
        await key(w, k)
        expect(selected(w)).toBe(id)
      }
    })

    describe('on a group of copies', () => {
      const opened = (w: W) => w.findAll('.group-row').map((b) => b.attributes('aria-expanded') === 'true')
      /** a row, a group of three copies, a row; `chosen` is the row clicked first */
      const around = async (chosen: 'a' | 'b') => {
        items.mockResolvedValue(page([[rec('a')], [rec('s1'), rec('s2'), rec('s3')], [rec('b')]]))
        const w = await view(document.body)
        await w.findAll('.list .row').at(chosen === 'a' ? 0 : -1)!.trigger('click')
        return w
      }

      it.each([
        { from: 'a', arrow: 'ArrowDown', copies: ['s1', 's2', 's3'] },
        { from: 'b', arrow: 'ArrowUp', copies: ['s3', 's2', 's1'] },
      ] as const)('from $from, $arrow opens the group and walks through $copies', async ({ from, arrow, copies }) => {
        const w = await around(from)
        for (const id of copies) {
          await key(w, arrow)
          expect(selected(w)).toBe(id)
          expect(opened(w)).toEqual([true])
          expect(w.findAll('.row.sel').map((r) => r.classes('child'))).toEqual([true])
        }
      })

      it('closes the group when an arrow takes the selection out of it, by either end', async () => {
        const w = await around('a')
        for (const k of ['ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowDown']) await key(w, k)
        expect(selected(w)).toBe('b')
        expect(opened(w)).toEqual([false])
        for (const k of ['ArrowUp', 'ArrowUp', 'ArrowUp', 'ArrowUp']) await key(w, k)
        expect(selected(w)).toBe('a')
        expect(opened(w)).toEqual([false])
      })

      it('from a group to the next one, closes the first and opens the second', async () => {
        items.mockResolvedValue(page([[rec('s1'), rec('s2')], [rec('t1'), rec('t2')]]))
        const w = await view()
        for (const id of ['s1', 's2', 't1']) {
          await key(w, 'ArrowDown')
          expect(selected(w)).toBe(id)
        }
        expect(opened(w)).toEqual([false, true])
      })

      it('stays open at the end of the list, where the arrow keeps the last copy', async () => {
        items.mockResolvedValue(page([[rec('s1'), rec('s2')]]))
        const w = await view()
        for (const id of ['s1', 's2', 's2']) {
          await key(w, 'ArrowDown')
          expect(selected(w)).toBe(id)
          expect(opened(w)).toEqual([true])
        }
      })

      it('a group opened by an arrow, closed then opened again by a click, stays open', async () => {
        const w = await around('a')
        await key(w, 'ArrowDown')
        await w.get('.group-row').trigger('click')
        expect(opened(w)).toEqual([false])
        expect(w.find('.card-column').exists()).toBe(false)
        await w.get('.group-row').trigger('click')
        for (const id of ['s1', 's2', 's3', 'b']) {
          await key(w, 'ArrowDown')
          expect(selected(w)).toBe(id)
        }
        expect(opened(w)).toEqual([true])
      })

      it('a group opened by an arrow, closed by new results then opened by a click, stays open', async () => {
        const w = await around('a')
        await key(w, 'ArrowDown')
        await newSearch(w)
        expect(opened(w)).toEqual([false])
        await w.get('.group-row').trigger('click')
        for (let i = 0; i < 3; i++) await key(w, 'ArrowDown')
        expect(selected(w)).toBe('b')
        expect(opened(w)).toEqual([true])
      })

      it('goes on from the copy chosen when new results closed its group, and opens the group again', async () => {
        const w = await around('a')
        await key(w, 'ArrowDown')
        await key(w, 'ArrowDown')
        await newSearch(w)
        expect(selected(w)).toBe('s2')
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('s3')
        expect(opened(w)).toEqual([true])
      })

      it('a click on another row leaves the group open; it closes the next time an arrow leaves it', async () => {
        const w = await around('a')
        await key(w, 'ArrowDown')
        await w.findAll('.list .row').at(-1)!.trigger('click')
        expect(opened(w)).toEqual([true])
        await key(w, 'ArrowUp')
        expect(selected(w)).toBe('s3')
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('b')
        expect(opened(w)).toEqual([false])
      })

      it('scrolls to the chosen row once the group left is closed and the next one open', async () => {
        items.mockResolvedValue(page([[rec('s1'), rec('s2')], [rec('t1'), rec('t2'), rec('t3')]]))
        const w = await view()
        await key(w, 'ArrowDown')
        await key(w, 'ArrowDown')
        const seen: string[] = []
        const scrolled: Element[] = []
        Element.prototype.scrollIntoView = function () {
          seen.push(`${names(w.get('.row.sel'))}, ${w.findAll('.row.child').length} copies`)
          scrolled.push(this)
        }
        await key(w, 'ArrowDown')
        expect(seen).toEqual(['t1 | Normal, 3 copies'])
        expect(scrolled).toEqual([w.get('.row.sel').element])
      })

      it.each([
        ['the row clicked', () => {}],
        ['the row of the card closed by its cross', (w: W) => w.get('.card-column button.close').trigger('click')],
      ])('gives the focus to the list when it closes the group with %s', async (_, act) => {
        const w = await around('a')
        await key(w, 'ArrowDown')
        const copy = w.findAll('.row.child')[2]
        ;(copy.element as HTMLElement).focus()
        await copy.trigger('click')
        await act(w)
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('b')
        expect(opened(w)).toEqual([false])
        expect(document.activeElement).toBe(w.get('.list').element)
      })

      it('leaves the focus in the search field when it closes a group', async () => {
        const w = await around('b')
        const field = w.get<HTMLInputElement>('input[type=search]').element
        field.focus()
        for (let i = 0; i < 4; i++) await key(w, 'ArrowUp')
        expect(opened(w)).toEqual([false])
        expect(document.activeElement).toBe(field)
      })

      it('a group opened by a click stays open when the arrows cross it and leave it', async () => {
        const w = await around('a')
        await w.get('.group-row').trigger('click')
        for (const id of ['s1', 's2', 's3', 'b', 's3']) {
          await key(w, id === 's3' && selected(w) === 'b' ? 'ArrowUp' : 'ArrowDown')
          expect(selected(w)).toBe(id)
          expect(opened(w)).toEqual([true])
        }
      })
    })

    describe('after a click on a banner, with nothing chosen', () => {
      const ROWS = [[rec('z')], [rec('a')], [rec('s1'), rec('s2')], [rec('b')]]
      const opened = (w: W) => w.findAll('.group-row').map((b) => b.attributes('aria-expanded') === 'true')
      /** the tab in the document, for the focus: the last banner clicked `clicks` times */
      const clicked = async (rows: ItemRecord[][], clicks: number) => {
        items.mockResolvedValue(page(rows))
        const w = await view(document.body)
        for (let i = 0; i < clicks; i++) await w.findAll('.group-row').at(-1)!.trigger('click')
        return w
      }
      const searchField = (w: W) => w.get<HTMLInputElement>('input[type=search]').element

      it.each([
        { state: 'opened', clicks: 1, arrow: 'ArrowDown', next: 's1' },
        { state: 'opened', clicks: 1, arrow: 'ArrowUp', next: 'a' },
        { state: 'closed', clicks: 2, arrow: 'ArrowDown', next: 'b' },
        { state: 'closed', clicks: 2, arrow: 'ArrowUp', next: 'a' },
      ])('from the group just $state, $arrow goes to $next', async ({ clicks, arrow, next }) => {
        const w = await clicked(ROWS, clicks)
        await key(w, arrow)
        expect(selected(w)).toBe(next)
        expect(opened(w)).toEqual([clicks === 1])
      })

      it.each([
        { state: 'opened', clicks: 1, arrow: 'ArrowDown', next: 's1' },
        { state: 'opened', clicks: 1, arrow: 'ArrowUp', next: 's1' },
        { state: 'closed', clicks: 2, arrow: 'ArrowDown', next: 's2' },
        { state: 'closed', clicks: 2, arrow: 'ArrowUp', next: 's1' },
      ])('without another row, from the group just $state, $arrow goes to its copy $next', async (c) => {
        const w = await clicked([[rec('s1'), rec('s2')]], c.clicks)
        await key(w, c.arrow)
        expect(selected(w)).toBe(c.next)
        expect(opened(w)).toEqual([true])
      })

      it('leaves open the group before it, which no arrow leaves', async () => {
        const w = await clicked([[rec('r1'), rec('r2')], [rec('s1'), rec('s2')]], 0)
        await key(w, 'ArrowDown')
        await w.get('.card-column button.close').trigger('click')
        await w.findAll('.group-row')[1].trigger('click')
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('s1')
        expect(opened(w)).toEqual([true, true])
      })

      it('goes on from the group wherever the focus is, and after new results that keep it', async () => {
        const w = await clicked(ROWS, 1)
        searchField(w).focus()
        await newSearch(w)
        expect(opened(w)).toEqual([false])
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('b')
      })

      it('starts at the first item when new results no longer hold the group, the focus staying in the search field', async () => {
        const w = await clicked(ROWS, 1)
        searchField(w).focus()
        items.mockResolvedValue(page([[rec('z')], [rec('a')]]))
        store.revision++
        await flushPromises()
        expect(document.activeElement).toBe(searchField(w))
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('z')
      })

      it('forgets the group once the cross has closed the card of another row', async () => {
        const w = await clicked(ROWS, 1)
        await w.findAll('.list .row').at(-1)!.trigger('click')
        await w.get('.card-column button.close').trigger('click')
        searchField(w).focus()
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('z')
      })

      it('forgets the group once new results have removed the row chosen after it', async () => {
        const w = await clicked(ROWS, 1)
        await w.findAll('.list .row').at(-1)!.trigger('click')
        items.mockResolvedValue(page(ROWS.slice(0, 3)))
        store.revision++
        await flushPromises()
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('z')
      })
    })

    it('the up arrow starts at the first item too', async () => {
      items.mockResolvedValue(page([[rec('a')], [rec('b')]]))
      const w = await view()
      await key(w, 'ArrowUp')
      expect(selected(w)).toBe('a')
    })

    describe('once the cross has closed the card', () => {
      /** the tab in the document, for the focus: the row `index` clicked */
      const chosen = async (index: number) => {
        const w = await view(document.body)
        await w.findAll('.list .row')[index].trigger('click')
        return w
      }
      const close = (w: W) => w.get('.card-column button.close').trigger('click')

      it.each([
        ['ArrowDown', 'c'],
        ['ArrowUp', 'a'],
      ])('the row of the item has the focus, without being chosen, and %s goes on from it to %s', async (k, next) => {
        items.mockResolvedValue(page([[rec('a')], [rec('b')], [rec('c')]]))
        const w = await chosen(1)
        await close(w)
        expect(document.activeElement).toBe(w.findAll('.list .row')[1].element)
        expect(w.find('.row.sel').exists()).toBe(false)
        expect(w.find('.card-column').exists()).toBe(false)
        await key(w, k)
        expect(selected(w)).toBe(next)
      })

      it('the arrows start at the first item again when the focus has left this row', async () => {
        items.mockResolvedValue(page([[rec('a')], [rec('b')], [rec('c')]]))
        const w = await chosen(1)
        await close(w)
        w.get<HTMLInputElement>('input[type=search]').element.focus()
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('a')
      })

      it('the banner has the focus when new results closed the group on its first copy; the arrows go on', async () => {
        items.mockResolvedValue(page([[rec('a')], [rec('s1'), rec('s2')], [rec('b')]]))
        const w = await chosen(0)
        await key(w, 'ArrowDown')
        await newSearch(w)
        await close(w)
        expect(document.activeElement).toBe(w.get('.group-row').element)
        await key(w, 'ArrowDown')
        expect(selected(w)).toBe('s2')
        expect(w.get('.group-row').attributes('aria-expanded')).toBe('true')
      })

      it('the list has the focus when the copy shown has no row, its group being closed', async () => {
        items.mockResolvedValue(page([[rec('a')], [rec('s1'), rec('s2')]]))
        const w = await view(document.body)
        await w.get('.group-row').trigger('click')
        await w.findAll('.row.child')[1].trigger('click')
        await newSearch(w)
        expect(w.find('.row.child').exists()).toBe(false)
        await close(w)
        expect(document.activeElement).toBe(w.get('.list').element)
      })

      it('the focus stays on the row while the results keep it, then goes to the list', async () => {
        items.mockResolvedValue(page([[rec('a')], [rec('b')]]))
        const w = await chosen(1)
        await close(w)
        store.revision++
        await flushPromises()
        expect(document.activeElement).toBe(w.findAll('.list .row')[1].element)

        items.mockResolvedValue(page([[rec('a')]]))
        store.revision++
        await flushPromises()
        expect(document.activeElement).toBe(w.get('.list').element)
      })

      it('new results leave the focus where it is when it is not on this row', async () => {
        items.mockResolvedValue(page([[rec('a')], [rec('b')]]))
        const w = await chosen(1)
        await close(w)
        const field = w.get<HTMLInputElement>('input[type=search]').element
        field.focus()
        items.mockResolvedValue(page([[rec('a')]]))
        store.revision++
        await flushPromises()
        expect(document.activeElement).toBe(field)
      })
    })

    it('leaves the arrows to the drop-down lists (sockets, owner, sort)', async () => {
      items.mockResolvedValue(page([[rec('a')], [rec('b')]]))
      const w = await view()
      const selects = w.findAll('select')
      expect(selects).toHaveLength(3)
      for (const s of selects) {
        for (const k of ['ArrowDown', 'ArrowUp']) {
          const ev = new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true })
          s.element.dispatchEvent(ev)
          await flushPromises()
          expect(ev.defaultPrevented).toBe(false)
          expect(w.find('item-tooltip-stub').exists()).toBe(false)
        }
      }
      // from the search field, the arrows always go through the results
      const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
      w.get('input[type="search"]').element.dispatchEvent(ev)
      await flushPromises()
      expect(ev.defaultPrevented).toBe(true)
      expect(selected(w)).toBe('a')
    })
  })

  describe('next pages', () => {
    const foot = (w: W) => text(w.get('.results > .results-foot').text())

    it.each([
      ['en', ['0 of 0 rows shown', '1 of 1 row shown', '7 of 7 rows shown']],
      ['fr', ['0 ligne affichée sur 0', '1 ligne affichée sur 1', '7 lignes affichées sur 7']],
    ] as const)('the foot of the window says in %s that every row is shown', async (language, texts) => {
      store.status = { ...store.status!, language }
      const shown = []
      for (const n of [0, 1, 7]) {
        items.mockResolvedValue(page(Array.from({ length: n }, (_, i) => [rec(`i${i}`)])))
        shown.push(foot(await view()))
      }
      expect(shown).toEqual(texts)
    })

    it('the foot counts the rows shown, not the copies of an open group', async () => {
      items.mockResolvedValue(page([[rec('a'), rec('b')], [rec('c')]], { total: 9, entryTotal: 5 }))
      const w = await view()
      expect(foot(w)).toBe('2 of 5 rows shown Show more (3 remaining)')
      await w.get('.group-row').trigger('click')
      expect(foot(w)).toBe('2 of 5 rows shown Show more (3 remaining)')
      expect(w.find('.list .results-foot').exists()).toBe(false)
    })

    it('the foot is empty until the first answer', async () => {
      items.mockReturnValue(new Promise(() => {}))
      expect(foot(await view())).toBe('')
    })

    it.each([
      [1, 'Afficher plus (1 restant)'],
      [2, 'Afficher plus (2 restants)'],
    ])('agrees in French the number of results left: %i', async (left, said) => {
      store.status = { ...store.status!, language: 'fr' }
      items.mockResolvedValueOnce(page([[rec('a')]], { total: 1 + left, entryTotal: 1 + left }))
      expect((await view()).get('.results-foot button').text()).toBe(said)
    })

    it('“Show more” loads the next page and adds it to the list', async () => {
      items.mockResolvedValueOnce(page([[rec('a')], [rec('b')]], { total: 3, entryTotal: 3 }))
      const w = await view()
      expect(rows(w)).toEqual(['a | Normal', 'b | Normal'])
      const more = w.get('.results-foot button')
      expect(more.text()).toBe('Show more (1 remaining)')

      const next = deferred<ItemPage>()
      items.mockReturnValueOnce(next.promise)
      await more.trigger('click')
      expect(lastQuery()).toEqual({ ...DEFAULTS, page: 1 })
      expect(more.attributes('disabled')).toBeDefined()
      next.resolve(page([[rec('c')]], { total: 3, entryTotal: 3 }))
      await flushPromises()
      expect(rows(w)).toEqual(['a | Normal', 'b | Normal', 'c | Normal'])
      expect(w.find('.results-foot button').exists()).toBe(false)
    })

    it('a new search starts again from the first page', async () => {
      items.mockResolvedValueOnce(page([[rec('a')]], { total: 2, entryTotal: 2 }))
      const w = await view()
      items.mockResolvedValueOnce(page([[rec('b')]], { total: 2, entryTotal: 2 }))
      await w.get('.results-foot button').trigger('click')
      await flushPromises()
      items.mockResolvedValueOnce(page([[rec('z')]], { total: 2, entryTotal: 2 }))
      await newSearch(w)
      expect(lastQuery()).toEqual({ ...DEFAULTS, sort: 'owner' })
      expect(rows(w)).toEqual(['z | Normal'])
    })
  })

  describe('next pages loaded by themselves', () => {
    /** rows that the list reaches, its scroll position and its margin included: the end is near when it has no more */
    let reach: number
    let height: number
    let margin: string | undefined
    let browser: ReturnType<typeof stubIntersectionObserver>

    beforeEach(() => {
      reach = 0
      height = 600
      vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockImplementation(() => height)
      browser = stubIntersectionObserver((end, { root, rootMargin }) => {
        margin = rootMargin
        const list = root as Element
        return list.isConnected && list.contains(end) && list.querySelectorAll('.result').length <= reach
      })
      results(6)
    })
    afterEach(() => void vi.unstubAllGlobals())

    /** the searches find `total` rows, two per page: i0, i1… */
    function results(total: number, prefix = 'i') {
      items.mockImplementation(async ({ page: n }) => {
        const first = Number(n) * 2
        const found = Array.from({ length: total }, (_, i) => [rec(`${prefix}${i}`)]).slice(first, first + 2)
        return page(found, { total, entryTotal: total })
      })
    }
    /** scrolls the list, or gives it another height */
    async function reaches(rows: number) {
      reach = rows
      browser.nextFrame()
      await flushPromises()
    }
    const pages = () => items.mock.calls.map(([q]) => q.page)
    const count = (w: W) => w.findAll('.list .result').length
    const foot = (w: W) => text(w.get('.results-foot').text())
    const more = (w: W) => w.get('.results-foot button')

    it('loads the next page a list height before the end, until every row is shown; the foot follows', async () => {
      const w = await view(document.body)
      expect(foot(w)).toBe('2 of 6 rows shown Show more (4 remaining)')
      await reaches(2)
      expect(margin).toBe('0px 0px 100% 0px')
      expect(foot(w)).toBe('4 of 6 rows shown Show more (2 remaining)')
      await reaches(4)
      expect(foot(w)).toBe('6 of 6 rows shown')
      await reaches(6)
      expect(pages()).toEqual([0, 1, 2])
    })

    it('loads several pages, one at a time, while the rows do not fill the list', async () => {
      const answers = [deferred<ItemPage>(), deferred<ItemPage>()]
      reach = 5
      items.mockResolvedValueOnce(page([[rec('a')]], { total: 3, entryTotal: 3 }))
      answers.forEach(({ promise }) => items.mockReturnValueOnce(promise))
      const w = await view(document.body)
      expect(pages()).toEqual([0, 1])
      await reaches(0)
      await reaches(5)
      expect(pages()).toEqual([0, 1])
      answers[0].resolve(page([[rec('b')]], { total: 3, entryTotal: 3 }))
      await flushPromises()
      expect(pages()).toEqual([0, 1, 2])
      answers[1].resolve(page([[rec('c')]], { total: 3, entryTotal: 3 }))
      await flushPromises()
      expect(rows(w)).toEqual(['a | Normal', 'b | Normal', 'c | Normal'])
      expect(pages()).toEqual([0, 1, 2])
    })

    describe('after a load that failed', () => {
      const offline = () => items.mockRejectedValueOnce(new Error('backend unreachable'))
      const errors = () => store.toasts.map((t) => t.text)
      async function failedLoad() {
        const w = await view(document.body)
        offline()
        await reaches(2)
        await reaches(0)
        await reaches(2)
        expect(errors()).toEqual(['backend unreachable'])
        expect(pages()).toEqual([0, 1])
        items.mockClear()
        return w
      }

      it('stops, and starts again once “Show more” has succeeded', async () => {
        const w = await failedLoad()
        offline()
        await more(w).trigger('click')
        await flushPromises()
        expect(pages()).toEqual([1])
        expect(errors()).toHaveLength(2)
        reach = 4
        await more(w).trigger('click')
        await flushPromises()
        expect(pages()).toEqual([1, 1, 2])
        expect(count(w)).toBe(6)
      })

      it('starts again with a new search', async () => {
        const w = await failedLoad()
        await newSearch(w)
        expect(pages()).toEqual([0, 1])
        expect(count(w)).toBe(4)
      })

      it('starts again once the results have been read again after a scan, not when this read fails', async () => {
        const w = await failedLoad()
        offline()
        store.revision++
        await flushPromises()
        expect(pages()).toEqual([0])
        store.revision++
        await flushPromises()
        expect(pages()).toEqual([0, 0, 1])
        expect(count(w)).toBe(4)
      })
    })

    it('waits for the results that are read again after a scan', async () => {
      const w = await view(document.body)
      const reread = deferred<ItemPage>()
      items.mockReturnValueOnce(reread.promise)
      store.revision++
      await flushPromises()
      await reaches(2)
      expect(pages()).toEqual([0, 0])
      reread.resolve(page([[rec('i0')], [rec('i1')]], { total: 6, entryTotal: 6 }))
      await flushPromises()
      expect(pages()).toEqual([0, 0, 1])
      expect(count(w)).toBe(4)
    })

    it('loads nothing between a keystroke and its search, even when a page asked before arrives', async () => {
      vi.useFakeTimers()
      try {
        const w = await view(document.body)
        const next = deferred<ItemPage>()
        items.mockReturnValueOnce(next.promise)
        await reaches(2)
        await w.get('input[type=search]').setValue('sh')
        next.resolve(page([[rec('i2')], [rec('i3')]], { total: 6, entryTotal: 6 }))
        await flushPromises()
        await reaches(4)
        await w.get('input[type=search]').setValue('sha')
        await reaches(0)
        await reaches(4)
        expect(pages()).toEqual([0, 1])
        reach = 0
        await vi.advanceTimersByTimeAsync(220)
        expect(lastQuery()).toEqual({ ...DEFAULTS, q: 'sha' })
        expect(pages()).toEqual([0, 1, 0])
      } finally {
        vi.useRealTimers()
      }
    })

    it('a new search goes back to the top of the list, with its first page alone', async () => {
      const w = await view(document.body)
      await reaches(2)
      const list = w.get('.list').element
      list.scrollTop = 900
      store.revision++
      await flushPromises()
      expect(list.scrollTop).toBe(900)
      results(6, 'z')
      const answer = deferred<ItemPage>()
      items.mockReturnValueOnce(answer.promise)
      await newSearch(w)
      expect(list.scrollTop).toBe(900)
      reach = 0
      answer.resolve(page([[rec('z0')], [rec('z1')]], { total: 6, entryTotal: 6 }))
      await flushPromises()
      expect(list.scrollTop).toBe(0)
      expect(rows(w)).toEqual(['z0 | Normal', 'z1 | Normal'])
    })

    it('loads nothing while the list has no height', async () => {
      await view(document.body)
      height = 0
      await reaches(2)
      expect(pages()).toEqual([0])
      height = 600
      await reaches(0)
      await reaches(2)
      expect(pages()).toEqual([0, 1])
    })

    it('keeps the rows, the scroll position, the open group and the chosen item', async () => {
      const groups = [[rec('s1'), rec('s2')], [rec('b')]]
      items.mockResolvedValueOnce(page(groups, { total: 9, entryTotal: 4 }))
      const w = await view(document.body)
      await w.get('.group-row').trigger('click')
      await w.findAll('.row.child')[1].trigger('click')
      const list = w.get('.list').element
      list.scrollTop = 900
      const before = w.findAll('.list .row').map((r) => r.element)
      items.mockResolvedValueOnce(page([[rec('c')], [rec('d')]], { total: 9, entryTotal: 4 }))
      await reaches(4)
      expect(rows(w)).toEqual(['s1 | Normal', 's1 | Normal', 's2 | Normal', 'b | Normal', 'c | Normal', 'd | Normal'])
      expect(before.every((el, i) => el === w.findAll('.list .row')[i].element)).toBe(true)
      expect(list.scrollTop).toBe(900)
      expect(w.get('.row.sel').element).toBe(before[2])
      expect(w.find('.card-column').exists()).toBe(true)
    })

    it('closing a group brings the end of the list near, and loads the next page', async () => {
      items.mockResolvedValueOnce(page([[rec('s1'), rec('s2')], [rec('b')]], { total: 9, entryTotal: 4 }))
      const w = await view(document.body)
      await w.get('.group-row').trigger('click')
      await reaches(3)
      expect(pages()).toEqual([0])
      await w.get('.group-row').trigger('click')
      browser.nextFrame()
      expect(pages()).toEqual([0, 1])
    })

    it('↓ goes on with the rows loaded while the arrows come near the end', async () => {
      vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {
        reach = 2
        browser.nextFrame()
      })
      const w = await view(document.body)
      const down = async () => {
        await w.get('.layout').trigger('keydown', { key: 'ArrowDown' })
        await flushPromises()
      }
      for (let i = 0; i < 3; i++) await down()
      expect(pages()).toEqual([0, 1])
      expect(names(w.get('.row.sel'))).toBe('i2 | Normal')
    })

    it('loads nothing behind another tab, and starts again on the way back', async () => {
      const shown = ref(true)
      const w = mount(() => h(KeepAlive, null, [shown.value ? h(ItemsView) : h('p')]), {
        global: { stubs: STUBS },
        attachTo: document.body,
      })
      await flushPromises()
      shown.value = false
      await flushPromises()
      await reaches(2)
      store.revision++
      await flushPromises()
      expect(pages()).toEqual([0, 0])
      shown.value = true
      await flushPromises()
      await reaches(2)
      expect(pages()).toEqual([0, 0, 1])
      w.unmount()
      expect(browser.observers()).toBe(0)
    })

    it('stops when a page brings no row, although the server counts more rows', async () => {
      await view(document.body)
      items.mockResolvedValueOnce(page([], { total: 6, entryTotal: 6 })).mockReturnValue(new Promise(() => {}))
      await reaches(2)
      expect(pages()).toEqual([0, 1])
    })
  })

  describe('scroll position, back from another tab', () => {
    /** the page of the tab, with 100 rows in the list, and `leave` and `comeBack` that do what the browser does */
    async function tabs() {
      const found = (prefix: string) => page(Array.from({ length: 100 }, (_, i) => [rec(`${prefix}${i}`)]))
      items.mockImplementation(async () => found('i'))
      let height = 600
      vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockImplementation(() => height)
      const shown = ref(true)
      const w = mount(() => h(KeepAlive, null, [shown.value ? h(ItemsView) : h('p')]), {
        global: { stubs: STUBS },
        attachTo: document.body,
      })
      await flushPromises()
      const list = w.get('.list').element
      const scrollTo = (top: number) => {
        list.scrollTop = top
        list.dispatchEvent(new Event('scroll'))
      }
      const leave = async () => {
        shown.value = false
        await flushPromises()
        // an element out of the page has no size nor position; the event of a last scroll can still come
        height = 0
        scrollTo(0)
      }
      const comeBack = async () => {
        height = 600
        shown.value = true
        await flushPromises()
      }
      return { w, list, scrollTo, leave, comeBack, found }
    }

    it('is the one the user left, even when the results were read again meanwhile', async () => {
      const { list, scrollTo, leave, comeBack } = await tabs()
      scrollTo(900)
      await leave()
      await comeBack()
      expect(list.scrollTop).toBe(900)
      await leave()
      store.revision++
      await flushPromises()
      await comeBack()
      expect(list.scrollTop).toBe(900)
      expect(items).toHaveBeenCalledTimes(2)
    })

    it('is the top when a new search has answered meanwhile', async () => {
      const { w, list, scrollTo, leave, comeBack, found } = await tabs()
      scrollTo(900)
      const answer = deferred<ItemPage>()
      items.mockReturnValueOnce(answer.promise)
      await w.get('.toolbar select').setValue('owner')
      await leave()
      answer.resolve(found('z'))
      await flushPromises()
      await comeBack()
      expect(list.scrollTop).toBe(0)
      expect(w.get('.list .row').text()).toContain('z0')
    })
  })

  describe('a new search that fails', () => {
    const error = (w: W) => w.find('.list .error-text')
    const retry = (w: W) => w.get('.list .empty button')
    /** a page of two copies and of an item, the last one chosen, then the sort changes and the search fails */
    async function failedSearch() {
      items.mockResolvedValue(page([[rec('s1'), rec('s2')], [rec('b')]], { total: 9, entryTotal: 9 }))
      const w = await view(document.body)
      const row = w.findAll<HTMLElement>('.list .row').at(-1)!
      row.element.focus()
      await row.trigger('click')
      items.mockRejectedValueOnce(new Error('backend unreachable'))
      await newSearch(w)
      items.mockClear()
      return w
    }

    it('empties the results and says why, without the counts, the card nor the chips of the former one', async () => {
      const w = await failedSearch()
      expect(error(w).text()).toBe('backend unreachable')
      expect(rows(w)).toEqual([])
      expect(w.get('.list').text()).not.toContain('No item matches the search.')
      expect(text(w.get('.toolbar').text())).toMatch(/^… items/)
      expect(w.get('.results-foot').text()).toBe('')
      expect(w.find('.card-column').exists()).toBe(false)
      expect(w.find('.filters-window .chip').exists()).toBe(false)
      expect(store.toasts).toEqual([])
    })

    it('gives the focus of the row that is gone to the list, not the one of another element', async () => {
      const w = await failedSearch()
      expect(document.activeElement).toBe(w.get('.list').element)
      w.get<HTMLElement>('input[type=search]').element.focus()
      items.mockRejectedValueOnce(new Error('backend unreachable'))
      await newSearch(w, 'level')
      expect(document.activeElement).toBe(w.get('input[type=search]').element)
    })

    it.each([
      ['en', 'Retry'],
      ['fr', 'Réessayer'],
    ] as const)('“Retry” searches again, and gives the focus to the list (%s)', async (language, label) => {
      const w = await failedSearch()
      store.status = { ...store.status!, language }
      await flushPromises()
      expect(retry(w).text()).toBe(label)
      expect(retry(w).classes()).toEqual(['small'])
      const answer = deferred<ItemPage>()
      items.mockReturnValueOnce(answer.promise)
      await retry(w).trigger('click')
      expect(lastQuery()).toEqual({ ...DEFAULTS, sort: 'owner' })
      expect(w.find('.list .empty').exists()).toBe(false)
      expect(document.activeElement).toBe(w.get('.list').element)
      answer.resolve(page([[rec('z')]]))
      await flushPromises()
      expect(rows(w)).toEqual(['z | Normal'])
      expect(error(w).exists()).toBe(false)
    })

    it.each([
      ['fails', async () => Promise.reject(new Error('backend unreachable'))],
      ['no longer offers it', async () => page([])],
    ])('keeps the chosen owner in its list when the next search %s', async (_, next) => {
      const owners = [{ key: 'c1', label: 'Lydia', count: 2 }]
      items.mockResolvedValue({ ...page([[rec('a')]]), owners })
      const w = await view()
      const list = w.get<HTMLSelectElement>('select.owner')
      const options = () => list.findAll('option').map((o) => o.text())
      await list.setValue('c1')
      await flushPromises()
      expect(options()).toEqual(['All', 'Lydia (2)'])
      items.mockImplementationOnce(next)
      await newSearch(w)
      expect(options()).toEqual(['All', 'Lydia'])
      expect(list.element.selectedOptions[0]?.text.trim()).toBe('Lydia')
      store.revision++
      await flushPromises()
      expect(lastQuery()).toEqual({ ...DEFAULTS, owner: 'c1', sort: 'owner' })
      expect(options()).toEqual(['All', 'Lydia (2)'])
    })

    it('offers to try again when the first search of the tab fails', async () => {
      items.mockRejectedValueOnce(new Error('backend unreachable'))
      const w = await view()
      expect(error(w).text()).toBe('backend unreachable')
      items.mockResolvedValueOnce(page([[rec('z')]]))
      await retry(w).trigger('click')
      await flushPromises()
      expect(rows(w)).toEqual(['z | Normal'])
    })

    it('says the same when a new scan has crossed the search', async () => {
      items.mockResolvedValue(page([[rec('a')]]))
      const w = await view()
      items.mockReturnValueOnce(new Promise(() => {})).mockRejectedValueOnce(new Error('backend unreachable'))
      await newSearch(w)
      store.revision++
      await flushPromises()
      expect(rows(w)).toEqual([])
      expect(error(w).text()).toBe('backend unreachable')
    })

    it('leaves the message until the answer of the read that follows a scan', async () => {
      const w = await failedSearch()
      const answer = deferred<ItemPage>()
      items.mockReturnValueOnce(answer.promise)
      store.revision++
      await flushPromises()
      expect(error(w).exists()).toBe(true)
      answer.resolve(page([[rec('z')]]))
      await flushPromises()
      expect(error(w).exists()).toBe(false)
      expect(rows(w)).toEqual(['z | Normal'])
    })

    it('keeps the rows and shows a toast when the same search can no longer be read', async () => {
      items.mockResolvedValue(page([[rec('a')]]))
      const w = await view()
      items.mockRejectedValueOnce(new Error('backend unreachable'))
      store.revision++
      await flushPromises()
      expect(rows(w)).toEqual(['a | Normal'])
      expect(error(w).exists()).toBe(false)
      expect(store.toasts.map((t) => t.text)).toEqual(['backend unreachable'])
    })
  })

  describe('results read again after a new scan', () => {
    const more = (w: W) => w.get('.results-foot button')
    const opened = (w: W) => w.findAll('.group-row').map((b) => b.attributes('aria-expanded') === 'true')
    const chosen = (w: W) => w.findAll('.row.sel').map(names)
    const elements = (w: W) => w.findAll('.list, .list .row').map((r) => r.element)
    async function newScan() {
      store.revision++
      await flushPromises()
    }

    it('leaves the page as it is until the answer: rows, open group, card, no “searching…”', async () => {
      const results = () => page([[rec('a')], [rec('s1'), rec('s2')]], { entryTotal: 5 })
      items.mockImplementation(async () => results())
      const w = await view()
      await w.get('.group-row').trigger('click')
      await w.findAll('.row.child')[1].trigger('click')
      const before = w.get('.results').html()
      const shown = elements(w)
      const reread = deferred<ItemPage>()
      items.mockReturnValueOnce(reread.promise)
      await newScan()
      expect(w.get('.results').html()).toBe(before)
      reread.resolve(results())
      await flushPromises()
      expect(w.get('.results').html()).toBe(before)
      expect(elements(w).every((el, i) => el === shown[i])).toBe(true)
    })

    it('keeps the text of a search that finds nothing', async () => {
      const w = await view()
      items.mockReturnValueOnce(new Promise(() => {}))
      await newScan()
      expect(w.get('.list .empty').text()).toBe('No item matches the search.')
    })

    it('a group opened by an arrow still closes when an arrow leaves it', async () => {
      Element.prototype.scrollIntoView = () => {}
      items.mockImplementation(async () => page([[rec('s1'), rec('s2')], [rec('b')]]))
      const w = await view()
      const down = () => w.get('.layout').trigger('keydown', { key: 'ArrowDown' })
      await down()
      await newScan()
      expect(opened(w)).toEqual([true])
      await down()
      await down()
      expect(chosen(w)).toEqual(['b | Normal'])
      expect(opened(w)).toEqual([false])
    })

    it('reads again every page shown, and keeps the item chosen on the last one', async () => {
      const pages = [[[rec('a')], [rec('b')]], [[rec('c')]]]
      items.mockImplementation(async (p) => page(pages[p.page as number], { total: 9, entryTotal: 9 }))
      const w = await view()
      await more(w).trigger('click')
      await flushPromises()
      await w.findAll('.list .row')[2].trigger('click')
      items.mockClear()
      pages[0][0] = [rec('z')]
      await newScan()
      expect(items.mock.calls.map(([p]) => p)).toEqual([DEFAULTS, { ...DEFAULTS, page: 1 }])
      expect(rows(w)).toEqual(['z | Normal', 'b | Normal', 'c | Normal'])
      expect(chosen(w)).toEqual(['c | Normal'])
      pages.push([[rec('d')]])
      await more(w).trigger('click')
      await flushPromises()
      expect(rows(w)).toEqual(['z | Normal', 'b | Normal', 'c | Normal', 'd | Normal'])
    })

    it('brings the rows asked by “Show more” when the scan comes before their answer', async () => {
      items.mockImplementation(async (p) => page([[rec(`p${p.page}`)]], { total: 2, entryTotal: 2 }))
      const w = await view()
      items.mockReturnValueOnce(new Promise(() => {}))
      await more(w).trigger('click')
      await newScan()
      expect(rows(w)).toEqual(['p0 | Normal', 'p1 | Normal'])
      expect(w.find('.toolbar .faint').exists()).toBe(false)
    })

    it('reads only the pages shown after a “Show more” that failed, then the page after them on a new click', async () => {
      items.mockImplementation(async (p) => page([[rec(`p${p.page}`)]], { total: 3, entryTotal: 3 }))
      const w = await view()
      items.mockRejectedValueOnce(new Error('backend unreachable'))
      await more(w).trigger('click')
      await flushPromises()
      items.mockClear()
      await newScan()
      expect(items.mock.calls.map(([p]) => p.page)).toEqual([0])
      expect(rows(w)).toEqual(['p0 | Normal'])
      await more(w).trigger('click')
      await flushPromises()
      expect(rows(w)).toEqual(['p0 | Normal', 'p1 | Normal'])
    })

    it('reads the first page alone after a new search that failed, whatever the pages shown', async () => {
      items.mockImplementation(async (p) => page([[rec(`p${p.page}`)]], { total: 3, entryTotal: 3 }))
      const w = await view()
      await more(w).trigger('click')
      await flushPromises()
      items.mockRejectedValueOnce(new Error('backend unreachable'))
      await newSearch(w)
      items.mockClear()
      await newScan()
      expect(items.mock.calls.map(([p]) => p.page)).toEqual([0])
      expect(rows(w)).toEqual(['p0 | Normal'])
    })

    it('reads the first pages again too when “Show more” comes before the answer of the new read', async () => {
      let scan = 1
      const answer = async (n: number) => page([[rec(`p${n}`, { baseName: `scan ${scan}` })]], { total: 2, entryTotal: 2 })
      items.mockImplementation((p) => answer(p.page as number))
      const w = await view()
      items.mockReturnValueOnce(new Promise(() => {}))
      await newScan()
      scan = 2
      await more(w).trigger('click')
      await flushPromises()
      expect(rows(w)).toEqual(['p0 | scan 2 · Normal', 'p1 | scan 2 · Normal'])
    })

    it('closes the groups when the scan comes before the answer of a new search', async () => {
      items.mockImplementation(async () => page([[rec('s1'), rec('s2')]]))
      const w = await view()
      await w.get('.group-row').trigger('click')
      items.mockReturnValueOnce(new Promise(() => {}))
      await newSearch(w)
      expect(opened(w)).toEqual([true])
      await newScan()
      expect(opened(w)).toEqual([false])
    })

    it('shows the chosen item as it is now on its card, even in the hands of another owner', async () => {
      items.mockResolvedValue(page([[rec('a')]]))
      const w = await view()
      await w.get('.list .row').trigger('click')
      expect(preview(w)[0]).toBe('Owner: Lydia')
      items.mockResolvedValue(page([[rec('a', {}, { ownerId: 'c2', ownerName: 'Azula' })]]))
      await newScan()
      expect(preview(w)[0]).toBe('Owner: Azula')
    })

    it('finds a chosen item without identifier by its place and its content, its number having changed', async () => {
      const compact = (id: string, x: number) =>
        rec(id, {}, { location: 'stash', x, y: 0, contentHash: `hash ${x}` })
      items.mockResolvedValue(page([[compact('c1#4', 1)], [compact('c1#5', 2)]]))
      const w = await view()
      await w.findAll('.list .row')[0].trigger('click')
      items.mockResolvedValue(page([[compact('c1#4', 2)], [compact('c1#6', 1)]]))
      await newScan()
      expect(chosen(w)).toEqual(['c1#6 | Normal'])
      items.mockResolvedValue(page([[compact('c1#6', 2)]]))
      await newScan()
      expect(chosen(w)).toEqual([])
      expect(w.find('.card-column').exists()).toBe(false)
    })
  })

  describe('crossed answers and errors', () => {
    it('ignores the answer of an outdated search', async () => {
      const first = deferred<ItemPage>()
      const second = deferred<ItemPage>()
      items.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise)
      const w = await view()
      store.revision++
      await flushPromises()
      second.resolve(page([[rec('neuf')]]))
      await flushPromises()
      first.resolve(page([[rec('ancien')]]))
      await flushPromises()
      expect(rows(w)).toEqual(['neuf | Normal'])
      expect(w.find('.toolbar .faint').exists()).toBe(false)
    })

    it('keeps “searching…” until the last search has answered', async () => {
      const first = deferred<ItemPage>()
      const second = deferred<ItemPage>()
      items.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise)
      const w = await view()
      store.revision++
      await flushPromises()
      first.resolve(page([[rec('ancien')]]))
      await flushPromises()
      expect(w.get('.toolbar .faint').text()).toBe('· searching…')
      expect(rows(w)).toEqual([])
    })

    it('shows the error of the last search, not the one of an outdated search', async () => {
      const first = deferred<ItemPage>()
      const second = deferred<ItemPage>()
      items.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise)
      const w = await view()
      store.revision++
      await flushPromises()
      first.reject(new Error('ancienne'))
      await flushPromises()
      expect(store.toasts).toEqual([])
      second.reject(new Error('backend injoignable'))
      await flushPromises()
      expect(w.get('.list .error-text').text()).toBe('backend injoignable')
      expect(w.find('.toolbar .faint').exists()).toBe(false)
    })
  })

  describe('buffer, from each result', () => {
    /** result (row and buffer button) of the item of this name */
    const result = (w: W, name: string) =>
      w.findAll('.list .result').find((r) => text(r.get('.item-name').text()).startsWith(name))
    const toggle = (w: W, name: string) => result(w, name)?.find('button.buffer-toggle')
    const mark = (w: W, name: string) => result(w, name)?.find('.item-name .buffer-mark')

    it('offers a button on each result whose item can leave, not for the belt nor the stacks of runes', async () => {
      items.mockResolvedValue(
        page([
          [rec('Cap')],
          [rec('Shako', {}, { location: 'equipped' })],
          [rec('Potion', {}, { location: 'belt' })],
          [rec('Ber Rune', {}, { ownerType: 'stash', location: 'stash-runes' })],
          [rec('Key', {}, { ownerType: 'stash', location: 'stash-tab-2' })],
        ]),
      )
      const w = await view()
      for (const name of ['Cap', 'Shako', 'Key']) {
        expect(toggle(w, name)?.exists(), name).toBe(true)
        expect(toggle(w, name)!.attributes('title'), name).toBe('Put in the buffer')
      }
      for (const name of ['Potion', 'Ber Rune']) {
        expect(result(w, name)?.exists(), name).toBe(true)
        expect(toggle(w, name)!.exists(), name).toBe(false)
      }
    })

    it('puts none on a compact item (rune, gem…), which does not leave its file', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Ist Rune', {}, { compact: true })]]))
      const w = await view()
      expect(toggle(w, 'Cap')?.exists()).toBe(true)
      expect(result(w, 'Ist Rune')?.exists()).toBe(true)
      expect(toggle(w, 'Ist Rune')!.exists()).toBe(false)
    })

    it('marks with an orange “⧉”, after its name, only the item whose game identifier is duplicated', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako', {}, { duplicateId: true })]]))
      const w = await view()
      expect(result(w, 'Shako')!.find('.item-name .duplicate-mark').exists()).toBe(true)
      expect(result(w, 'Cap')!.find('.duplicate-mark').exists()).toBe(false)
    })

    it('also marks with a “⧉” the banner of grouped copies when at least one has a duplicated identifier', async () => {
      const spirit = (id: string, duplicateId = false) => rec(id, { name: 'Spirit' }, { duplicateId })
      const shako = (id: string) => rec(id, { name: 'Shako' })
      items.mockResolvedValue(page([[spirit('s1'), spirit('s2', true)], [shako('h1'), shako('h2')]]))
      const w = await view()
      const banners = w.findAll('.group-row')
      const mark = banners[0].get('.item-name .duplicate-mark')
      expect(mark.attributes('title')).toBe(
        'Duplicated identifier: another item has the same game identifier (duplicated item).',
      )
      expect(banners[1].find('.duplicate-mark').exists()).toBe(false)
    })

    it('puts none on the banner of grouped copies, but one on each copy of the open group', async () => {
      items.mockResolvedValue(page([[rec('s1', { name: 'Spirit' }), rec('s2', { name: 'Spirit' })]]))
      const w = await view()
      expect(w.findAll('.list button.buffer-toggle')).toHaveLength(0)
      await w.get('.group-row').trigger('click')
      expect(w.findAll('.list button.buffer-toggle')).toHaveLength(2)
    })

    it('marks the banner of the grouped copies with the number of those in the buffer', async () => {
      const spirit = (id: string) => rec(id, { name: 'Spirit' })
      items.mockResolvedValue(page([[spirit('s1'), spirit('s2'), spirit('s3')], [spirit('t1'), spirit('t2')]]))
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('s1'), buffered('s3')] }))
      const w = await view()
      const banners = w.findAll('.group-row')
      const mark = banners[0].get('.item-name .buffer-mark')
      expect(text(mark.text())).toBe('×2')
      expect(mark.attributes('title')).toBe('In the buffer')
      expect(banners[1].find('.buffer-mark').exists()).toBe(false)
      expect(banners[0].find('button.buffer-toggle').exists()).toBe(false)

      // each copy of the open group keeps its own mark, without a number, and its button
      await banners[0].trigger('click')
      const children = w.findAll('.result').filter((r) => r.find('.row.child').exists())
      expect(children.map((c) => c.find('.item-name .buffer-mark').exists())).toEqual([true, false, true])
      expect(children.map((c) => c.find('.buffer-mark').exists() && c.get('.buffer-mark').text())).toEqual([
        '',
        false,
        '',
      ])
      expect(children.map((c) => c.find('button.buffer-toggle').attributes('title'))).toEqual([
        'Remove from the buffer',
        'Put in the buffer',
        'Remove from the buffer',
      ])
    })

    it('puts the item in the buffer, confirms it and marks it beside its name, without selecting it', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
      const w = await view()
      expect(mark(w, 'Shako')!.exists()).toBe(false)

      await toggle(w, 'Shako')!.trigger('click')
      await flushPromises()

      expect(add).toHaveBeenCalledWith('Shako')
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Shako put in the buffer']])
      expect(mark(w, 'Shako')!.attributes('title')).toBe('In the buffer')
      expect(mark(w, 'Cap')!.exists()).toBe(false)
      expect(toggle(w, 'Shako')!.attributes('title')).toBe('Remove from the buffer')
      expect(w.find('.list .row.sel').exists()).toBe(false)
    })

    it('removes from the buffer, by its reference, the item that is in it', async () => {
      items.mockResolvedValue(page([[rec('Shako')]]))
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
      const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
      const w = await view()
      await toggle(w, 'Shako')!.trigger('click')
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('ref|Shako')
      expect(mark(w, 'Shako')!.exists()).toBe(false)
    })

    describe('“In the buffer only”', () => {
      /** checks or unchecks the option; returns the number of searches made so far */
      async function onlyBuffer(w: W, on: boolean) {
        await w.findAll('input[type=checkbox]')[1].setValue(on)
        await flushPromises()
        return items.mock.calls.length
      }

      it('checked, reads the results again when an item enters or leaves the buffer', async () => {
        items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
        vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
        vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
        const w = await view()
        const before = await onlyBuffer(w, true)

        await toggle(w, 'Shako')!.trigger('click')
        await flushPromises()
        expect(items).toHaveBeenCalledTimes(before + 1)
        expect(lastQuery()).toEqual({ ...DEFAULTS, buffered: true })

        await toggle(w, 'Shako')!.trigger('click')
        await flushPromises()
        expect(items).toHaveBeenCalledTimes(before + 2)
        expect(lastQuery()).toEqual({ ...DEFAULTS, buffered: true })
      })

      it('unchecked, a change of the buffer does not read the results again', async () => {
        items.mockResolvedValue(page([[rec('Shako')]]))
        vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
        const w = await view()
        await onlyBuffer(w, true)
        const before = await onlyBuffer(w, false)

        await toggle(w, 'Shako')!.trigger('click')
        await flushPromises()
        expect(items).toHaveBeenCalledTimes(before)
      })
    })

    it('reads the buffer when the tab opens, and again when the saves change', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
      const w = await view()
      expect(api.buffer).toHaveBeenCalledOnce()
      expect(mark(w, 'Shako')!.exists()).toBe(true)

      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('Cap')] }))
      store.revision++
      await flushPromises()
      expect(mark(w, 'Shako')!.exists()).toBe(false)
      expect(mark(w, 'Cap')!.exists()).toBe(true)
    })
  })

  describe('favourites, from each result', () => {
    const result = (w: W, name: string) =>
      w.findAll('.list .result').find((r) => text(r.get('.item-name').text()).startsWith(name))
    const buttons = (w: W, name: string) => result(w, name)!.find('.favourite-buttons')
    /** item of a list, held by these results */
    const entry = (id: string, ...copies: string[]) =>
      ({ id, copies: copies.map((c) => ({ id: c })) }) as unknown as FavouriteItem
    const LISTS = {
      lists: [
        { name: 'Build', entries: [entry('0000aaaa', 'Shako')] },
        { name: 'Runes', entries: [] },
      ],
    }

    beforeEach(() => {
      vi.mocked(api.favourites).mockResolvedValue(LISTS)
      Element.prototype.scrollIntoView = () => {}
    })

    it('shows a star at the end of each result, after the buffer, not on the banner of the copies', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')], [rec('s1', { name: 'Spirit' }), rec('s2')]]))
      const w = await view()
      expect(api.favourites).toHaveBeenCalledOnce()
      const last = result(w, 'Shako')!.get('.row-buttons').element.lastElementChild!
      expect(last.classList.contains('favourite-buttons')).toBe(true)
      expect(last.previousElementSibling!.classList.contains('buffer-toggle')).toBe(true)
      expect(buttons(w, 'Shako').find('.star').attributes('title')).toBe('In: Build')
      expect(buttons(w, 'Cap').find('.star').attributes('title')).toBe('Add to a favourite list')
      expect(w.find('.group-row .favourite-buttons').exists()).toBe(false)
    })

    it('marks with a gold ★, after the mark of the buffer, only the name of a result of a list', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
      const w = await view()
      const mark = result(w, 'Shako')!.get('.item-name .favourite-mark')
      expect(mark.attributes('title')).toBe('In: Build')
      expect(mark.element.previousElementSibling!.classList.contains('buffer-mark')).toBe(true)
      expect(result(w, 'Cap')!.find('.favourite-mark').exists()).toBe(false)
    })

    it('marks the banner of the grouped copies with the number of those in a list', async () => {
      const spirit = (id: string) => rec(id, { name: 'Spirit' })
      items.mockResolvedValue(page([[spirit('s1'), spirit('s2')], [spirit('t1'), spirit('t2')]]))
      vi.mocked(api.favourites).mockResolvedValue({
        lists: [
          { name: 'Runes', entries: [entry('0000bbbb', 's2')] },
          { name: 'Runewords', entries: [entry('0000cccc', 's2')] },
        ],
      })
      const w = await view()
      const banners = w.findAll('.group-row')
      const mark = banners[0].get('.item-name .favourite-mark')
      expect(text(mark.text())).toBe('★×1')
      expect(mark.attributes('title')).toBe('In: Runes, Runewords')
      expect(banners[1].find('.favourite-mark').exists()).toBe(false)
    })

    it('disables it on a compact item', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Ist Rune', {}, { compact: true })]]))
      const w = await view()
      expect(buttons(w, 'Ist Rune').find('.star').attributes('disabled')).toBeDefined()
      expect(buttons(w, 'Cap').find('.star').attributes('disabled')).toBeUndefined()
    })

    it('opens the menu of the lists, without selecting the item', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      const w = await view()
      await buttons(w, 'Shako').find('.star').trigger('click')
      expect(buttons(w, 'Shako').find('[role="menu"]').exists()).toBe(true)
      expect(w.find('.row.sel').exists()).toBe(false)
    })

    it('keeps the keys typed in this menu away from the results; Escape closes it alone, back to its star', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      const w = await view(document.body)
      await w.findAll('.list .row')[0].trigger('click')
      const selected = () => text(w.get('.row.sel .item-name').text())
      const star = buttons(w, 'Cap').get<HTMLElement>('.star')
      star.element.focus()
      await star.trigger('click')
      for (const target of ['input[type="checkbox"]', '.create-form input']) {
        for (const key of ['ArrowDown', 'ArrowUp', 'Enter']) {
          await buttons(w, 'Cap').get(`.menu ${target}`).trigger('keydown', { key })
          expect([target, key, selected()]).toEqual([target, key, 'Cap'])
        }
      }
      await buttons(w, 'Cap').get('.create-form input').trigger('keydown', { key: 'Escape' })
      expect(w.find('[role="menu"]').exists()).toBe(false)
      expect(document.activeElement).toBe(star.element)
      expect(selected()).toBe('Cap')
    })

    it('adds the item to the checked list', async () => {
      items.mockResolvedValue(page([[rec('Cap')]]))
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await view()
      await buttons(w, 'Cap').find('.star').trigger('click')
      await buttons(w, 'Cap').findAll('.menu input[type="checkbox"]')[1].setValue(true)
      await flushPromises()
      expect(add).toHaveBeenCalledWith('Runes', 'Cap')
    })

    it('creates a list and adds the item to it', async () => {
      items.mockResolvedValue(page([[rec('Cap')]]))
      const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(LISTS)
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await view()
      await buttons(w, 'Cap').find('.star').trigger('click')
      await buttons(w, 'Cap').find('.create-form input').setValue('Neuve')
      await buttons(w, 'Cap').find('.create-form').trigger('submit')
      await flushPromises()
      expect(create).toHaveBeenCalledWith('Neuve')
      expect(add).toHaveBeenCalledWith('Neuve', 'Cap')
    })
  })
})
