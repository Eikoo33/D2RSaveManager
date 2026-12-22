import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, type MockInstance, vi } from 'vitest'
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
} from '../api'
import { favourites } from '../favourites'
import { LANGUAGES } from '../i18n'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import FolderBadge from './FolderBadge.vue'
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

/** vue du tampon renvoyée par l'API */
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })
/** objet du tampon qui a cet id */
const buffered = (itemId: string) => ({ reference: `ref|${itemId}`, name: itemId, itemId }) as BufferedItem

beforeEach(() => {
  // mode affiché qui a des sauvegardes (le cas d'un mode vide est testé à part)
  store.status = { language: 'en', itemLanguage: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  moveBuffer.entries = []
  vi.spyOn(api, 'items').mockResolvedValue(EMPTY)
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})

describe('boutons à texte des filtres', () => {
  it('les exemples de recherche et « Reset » sont encadrés (pas « ghost »)', async () => {
    const w = mount(ItemsView)
    await flushPromises()
    const examples = w.findAll('.examples button')
    expect(examples.map((b) => b.text())).toEqual(LANGUAGES.en.searchExamples)
    for (const b of examples) expect(b.classes()).toEqual(['small'])
    const reset = w.findAll('.filters > button').at(-1)!
    expect(reset.text()).toBe('Reset filters')
    expect(reset.classes()).not.toContain('ghost')
  })
})

describe("export de l'inventaire", () => {
  it("met le bouton « Full export » dans la barre d'outils, actif même quand la recherche ne trouve rien", async () => {
    const w = mount(ItemsView)
    await flushPromises()
    expect(w.get('.empty').text()).toBe('No item matches the search.')
    const button = w.get('.toolbar button.export')
    expect(button.text()).toBe('Full export')
    expect(button.attributes('disabled')).toBeUndefined()
    await button.trigger('click')
    expect(w.findAll('.toolbar a[download]').map((a) => a.attributes('href'))).toEqual([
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

describe('navigation au clavier', () => {
  const PAGE: ItemPage = {
    ...EMPTY,
    total: 2,
    entryTotal: 2,
    entries: [
      { key: 'item:a', items: [record('a')] },
      { key: 'item:b', items: [record('b')] },
    ],
  }

  it('fait défiler la liste jusqu\'à la ligne sélectionnée par les flèches, pas au clic', async () => {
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

/** paramètres de la recherche par défaut, première page */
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

/** un objet trouvé, propriétaire et emplacement compris */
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
    contentHash: '0000000000000000',
    compact: false,
    duplicateId: false,
    ...other,
  }
}

/** page de résultats : chaque groupe est une liste d'objets (un seul objet : ligne simple) */
function page(groups: ItemRecord[][], extra: Partial<ItemPage> = {}): ItemPage {
  return {
    ...EMPTY,
    total: groups.flat().length,
    entryTotal: groups.length,
    entries: groups.map((items) => ({ key: 'g:' + items[0].id, items })),
    ...extra,
  }
}

/** promesse résolue ou rejetée à la main, pour les réponses qui se croisent */
function deferred<T>() {
  let resolve!: (v: T) => void
  let reject!: (e: unknown) => void
  const promise = new Promise<T>((res, rej) => {
    resolve = res
    reject = rej
  })
  return { promise, resolve, reject }
}

describe('recherche', () => {
  // une vue restée montée relancerait sa recherche à chaque nouveau scan des tests suivants
  enableAutoUnmount(afterEach)

  let items: MockInstance<typeof api.items>

  beforeEach(() => {
    store.toasts.splice(0)
    store.revision = 0
    items = vi.spyOn(api, 'items').mockImplementation(async () => ({ ...EMPTY, entries: [] }))
  })

  async function view(attachTo?: HTMLElement) {
    const w = mount(ItemsView, { global: { stubs: STUBS }, attachTo })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof view>>
  const text = (s: string) => s.replace(/\s+/g, ' ').trim()
  const lastQuery = () => items.mock.calls.at(-1)![0]
  const chip = (w: W, label: string) => w.findAll('.chip').find((c) => text(c.text()).startsWith(label + ' '))!
  /** nom et ligne de dessous de chaque ligne de la liste, séparés par « | » */
  const names = (row: ReturnType<W['get']>) => row.findAll('.col-name > div').map((d) => text(d.text())).join(' | ')
  const rows = (w: W) => w.findAll('.list .row').map(names)
  /** propriétaire et emplacement (ou nombre d'exemplaires et propriétaires), séparés par « | » */
  const owner = (row: ReturnType<W['get']>) => row.findAll('.col-owner > div').map((d) => text(d.text())).join(' | ')
  const preview = (w: W) => w.findAll('.preview .where > div').map((d) => text(d.text()))

  describe('au montage', () => {
    it('lance la recherche par défaut et place le curseur dans le champ de recherche', async () => {
      const w = await view(document.body)
      expect(items).toHaveBeenCalledTimes(1)
      expect(lastQuery()).toEqual(DEFAULTS)
      expect(document.activeElement).toBe(w.get('input[type=search]').element)
    })

    it("affiche « … » et « searching… » tant que la réponse n'est pas arrivée", async () => {
      items.mockReturnValue(new Promise(() => {}))
      const w = await view()
      expect(text(w.get('.toolbar > div').text())).toBe('… items · searching…')
      expect(w.find('.list .empty').exists()).toBe(false)
      expect(w.findAll('.block-title').map((b) => b.text())).toEqual(['Location', 'Options'])
      expect(w.findAll('select.owner option').map((o) => o.text())).toEqual(['All'])
    })

    it('affiche le nombre d\'objets, ou « No item matches the search. » sans résultat', async () => {
      const w = await view()
      expect(text(w.get('.toolbar > div').text())).toBe('0 items')
      expect(w.get('.list .empty').text()).toBe('No item matches the search.')
      expect(w.find('.more').exists()).toBe(false)
      expect(w.get('.preview .empty').text()).toBe(
        'Select an item to see its full description.Arrow keys ↑ ↓ to navigate.',
      )
    })
    it.each([
      ['en', ['0 items', '1 item', '2 items']],
      ['fr', ['0 objet', '1 objet', '2 objets']],
    ] as const)('accorde le nombre d’objets trouvés en %s', async (language, texts) => {
      store.status = { ...store.status!, language }
      const shown = []
      for (const total of [0, 1, 2]) {
        items.mockResolvedValue({ ...EMPTY, total })
        shown.push(text((await view()).get('.toolbar > div').text()))
      }
      expect(shown).toEqual(texts)
    })

    it('en français, « … objets » tant que la réponse n’est pas arrivée', async () => {
      store.status = { ...store.status!, language: 'fr' }
      items.mockReturnValue(new Promise(() => {}))
      expect(text((await view()).get('.toolbar > div').text())).toBe('… objets · recherche…')
    })

    it('mode affiché sans aucune sauvegarde : le dit au lieu de « No item matches the search. »', async () => {
      store.status = { ...store.status!, gameMode: { gameKind: 'expansion', hardcore: false }, gameModes: [ROTW] }
      const w = await view()
      expect(w.get('.list .empty').text()).toBe('No save in Expansion, Softcore.')
    })
  })

  describe('texte cherché', () => {
    beforeEach(() => vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] }))
    afterEach(() => vi.useRealTimers())

    it('attend 220 ms après la dernière frappe avant de chercher', async () => {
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

    it('un exemple remplit le champ de recherche', async () => {
      const w = await view()
      await w.findAll('.examples button')[1].trigger('click')
      expect((w.get('input[type=search]').element as HTMLInputElement).value).toBe('ber|jah')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toEqual({ ...DEFAULTS, q: 'ber|jah' })
    })
  })

  describe('filtres', () => {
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

    it('chooses the location of the items', async () => {
      const w = await view()
      expect(w.get('.filters [role="group"]').attributes('aria-label')).toBe('Location')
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

    it('les pastilles de qualité ont la couleur de leur qualité et filtrent, un second clic les retire', async () => {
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

    it('une pastille de type filtre par catégorie ; les charmes proposent leurs tailles', async () => {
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

    it('changer de catégorie efface la taille de charme, en une seule recherche', async () => {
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

    it('masque les tailles de charme quand la catégorie n\'en a pas', async () => {
      items.mockImplementation(async () => ({ ...FACETS, entries: [], codes: [] }))
      const w = await view()
      await chip(w, 'Charms').trigger('click')
      await flushPromises()
      expect(w.find('.sub-types').exists()).toBe(false)
    })

    it('filtre les éthérés, le nombre de châsses, le propriétaire, et trie', async () => {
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

    it('« In the buffer only » ne garde que les objets du tampon, combiné au texte et aux autres filtres', async () => {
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

      await w.findAll('.filters > button').at(-1)!.trigger('click')
      await vi.advanceTimersByTimeAsync(220)
      expect(lastQuery()).toEqual({ ...DEFAULTS, sort: 'owner' })
      vi.useRealTimers()
    })
  })

  it('relance la recherche après un nouveau scan', async () => {
    await view()
    store.revision++
    await flushPromises()
    expect(items).toHaveBeenCalledTimes(2)
    expect(lastQuery()).toEqual(DEFAULTS)
  })

  describe('lignes', () => {
    it("affiche le nom, la quantité d'une pile, la base, la qualité, le propriétaire et l'emplacement", async () => {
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
      expect(text(w.get('.toolbar > div').text())).toBe('5 items')
    })

    it('le nom du propriétaire ouvre sa fiche, sur l\'objet', async () => {
      items.mockResolvedValue(page([[rec('Key', {}, { ownerType: 'stash', ownerId: 's1', ownerName: 'Shared' })]]))
      const w = await view()
      await w.get('.list .row .owner-link').trigger('click')
      expect(store.navigate).toEqual({ kind: 'stash', id: 's1', itemId: 'Key' })
      expect(w.find('.list .row.sel').exists()).toBe(false)
    })
  })

  describe('aperçu', () => {
    it("un clic sélectionne l'objet et affiche sa fiche, son propriétaire et son emplacement", async () => {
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
      // l'encadré des listes de favoris vient après les lignes du propriétaire, de l'emplacement et de la taille
      const lists = w.getComponent({ name: 'ItemFavouriteLists' }).element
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
      expect(w.get('.preview .where').getComponent(FolderBadge).text()).toBe('Archived in “old”')
    })

    it("garde l'objet sélectionné après une nouvelle recherche s'il est toujours trouvé, sinon le retire", async () => {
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
      expect(w.find('.preview .empty').exists()).toBe(true)
    })
  })

  describe('exemplaires regroupés', () => {
    const lydia = { ownerId: 'c1', ownerName: 'Lydia' }
    // mot runique inconnu des données du jeu : le backend le nomme comme sa base
    const unknownRuneword = { name: 'Monarch', baseName: 'Monarch', runeword: true, qualityLabel: 'Runeword' }
    const GROUP = [rec('s1', unknownRuneword, lydia), rec('s2', unknownRuneword, lydia)]

    it('un bandeau résume le groupe : nom, type de base commun, qualité, nombre et propriétaires', async () => {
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
      // le chevron est dessiné (pas un caractère « ▾ », que la police des noms réduisait à une virgule)
      const chevrons = banners.map((b) => b.get('.item-name .chevron').element.tagName.toLowerCase())
      expect(chevrons).toEqual(['svg', 'svg', 'svg'])
      expect(banners[0].get('.chevron').attributes('aria-hidden')).toBe('true')
      expect(banners.map(owner)).toEqual(['×6 copies | A, B, C +2', '×2 copies | Lydia', '×2 copies | Lydia'])
      expect(banners[1].get('.item-name').classes()).toContain('q-runeword')
      expect(banners.map((b) => b.attributes('aria-expanded'))).toEqual(['false', 'false', 'false'])
      expect(w.findAll('.row.child')).toHaveLength(0)
    })

    it('un clic déplie le groupe et sélectionne le premier exemplaire ; un second clic le replie', async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      const banner = w.get('.group-row')
      await banner.trigger('click')
      expect(banner.attributes('aria-expanded')).toBe('true')
      expect(banner.classes()).toEqual(expect.arrayContaining(['open']))
      expect(banner.classes('sel')).toBe(false)
      const children = w.findAll('.row.child')
      expect(children).toHaveLength(2)
      expect(children.map((c) => c.classes('sel'))).toEqual([true, false])
      expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)

      await children[1].trigger('click')
      expect(w.findAll('.row.child').map((c) => c.classes('sel'))).toEqual([false, true])

      // replié, le bandeau porte la sélection, ramenée au premier exemplaire
      await banner.trigger('click')
      expect(banner.attributes('aria-expanded')).toBe('false')
      expect(banner.classes('open')).toBe(false)
      expect(banner.classes('sel')).toBe(true)
      expect(w.findAll('.row.child')).toHaveLength(0)
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('s1')
    })

    it("replier un groupe garde la sélection prise hors du groupe", async () => {
      items.mockResolvedValue(page([GROUP, [rec('x')]]))
      const w = await view()
      await w.get('.group-row').trigger('click')
      await w.findAll('.list .row').at(-1)!.trigger('click')
      await w.get('.group-row').trigger('click')
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('x')
      expect(w.get('.group-row').classes('sel')).toBe(false)
    })

    it('une nouvelle recherche replie les groupes', async () => {
      items.mockImplementation(async () => page([GROUP.map((r) => ({ ...r }))]))
      const w = await view()
      await w.get('.group-row').trigger('click')
      expect(w.findAll('.row.child')).toHaveLength(2)
      store.revision++
      await flushPromises()
      expect(w.findAll('.row.child')).toHaveLength(0)
      expect(w.get('.group-row').classes('sel')).toBe(true)
    })
  })

  describe('clavier', () => {
    beforeEach(() => {
      Element.prototype.scrollIntoView = () => {}
    })
    const key = async (w: W, k: string) => {
      await w.get('.layout').trigger('keydown', { key: k })
      await flushPromises()
    }
    const selected = (w: W) => w.findComponent({ name: 'SetPanel' }).props('itemId')

    it('sans résultat, les flèches ne font rien', async () => {
      const w = await view()
      await key(w, 'ArrowDown')
      expect(w.find('item-tooltip-stub').exists()).toBe(false)
    })

    it('la flèche bas part du premier objet et s\'arrête au dernier ; les autres touches sont ignorées', async () => {
      const GROUP = [rec('s1', { name: 'Shako' }), rec('s2', { name: 'Shako' })]
      items.mockResolvedValue(page([[rec('a')], GROUP, [rec('b')]]))
      const w = await view()
      await key(w, 'Enter')
      expect(w.find('item-tooltip-stub').exists()).toBe(false)
      await key(w, 'ArrowDown')
      expect(selected(w)).toBe('a')
      // groupe replié : une seule étape, sur le premier exemplaire
      await key(w, 'ArrowDown')
      expect(selected(w)).toBe('s1')
      await key(w, 'ArrowDown')
      expect(selected(w)).toBe('b')
      await key(w, 'ArrowDown')
      expect(selected(w)).toBe('b')
      await key(w, 'ArrowUp')
      expect(selected(w)).toBe('s1')

      // groupe déplié : chaque exemplaire est une étape
      await w.get('.group-row').trigger('click')
      await key(w, 'ArrowDown')
      expect(selected(w)).toBe('s2')
      await key(w, 'ArrowDown')
      expect(selected(w)).toBe('b')
    })

    it('la flèche haut part aussi du premier objet', async () => {
      items.mockResolvedValue(page([[rec('a')], [rec('b')]]))
      const w = await view()
      await key(w, 'ArrowUp')
      expect(selected(w)).toBe('a')
    })

    it('laisse les flèches aux listes déroulantes (châsses, propriétaire, tri)', async () => {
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
      // depuis le champ de recherche, les flèches parcourent toujours les résultats
      const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
      w.get('input[type="search"]').element.dispatchEvent(ev)
      await flushPromises()
      expect(ev.defaultPrevented).toBe(true)
      expect(selected(w)).toBe('a')
    })
  })

  describe('pages suivantes', () => {
    it.each([
      [1, 'Afficher plus (1 restant)'],
      [2, 'Afficher plus (2 restants)'],
    ])('accorde en français le nombre de résultats restants : %i', async (left, said) => {
      store.status = { ...store.status!, language: 'fr' }
      items.mockResolvedValueOnce(page([[rec('a')]], { total: 1 + left, entryTotal: 1 + left }))
      expect((await view()).get('.more button').text()).toBe(said)
    })

    it('« Show more » charge la page suivante et l\'ajoute à la liste', async () => {
      items.mockResolvedValueOnce(page([[rec('a')], [rec('b')]], { total: 3, entryTotal: 3 }))
      const w = await view()
      expect(rows(w)).toEqual(['a | Normal', 'b | Normal'])
      const more = w.get('.more button')
      expect(more.text()).toBe('Show more (1 remaining)')

      const next = deferred<ItemPage>()
      items.mockReturnValueOnce(next.promise)
      await more.trigger('click')
      expect(lastQuery()).toEqual({ ...DEFAULTS, page: 1 })
      expect(more.attributes('disabled')).toBeDefined()
      next.resolve(page([[rec('c')]], { total: 3, entryTotal: 3 }))
      await flushPromises()
      expect(rows(w)).toEqual(['a | Normal', 'b | Normal', 'c | Normal'])
      expect(w.find('.more').exists()).toBe(false)
    })

    it('une nouvelle recherche repart de la première page', async () => {
      items.mockResolvedValueOnce(page([[rec('a')]], { total: 2, entryTotal: 2 }))
      const w = await view()
      items.mockResolvedValueOnce(page([[rec('b')]], { total: 2, entryTotal: 2 }))
      await w.get('.more button').trigger('click')
      await flushPromises()
      items.mockResolvedValueOnce(page([[rec('z')]], { total: 2, entryTotal: 2 }))
      store.revision++
      await flushPromises()
      expect(lastQuery()).toEqual(DEFAULTS)
      expect(rows(w)).toEqual(['z | Normal'])
    })
  })

  describe('réponses croisées et erreurs', () => {
    it('ignore la réponse d\'une recherche dépassée', async () => {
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

    it('garde « searching… » tant que la dernière recherche n\'a pas répondu', async () => {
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

    it("affiche l'erreur de la dernière recherche, pas celle d'une recherche dépassée", async () => {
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
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'backend injoignable']])
      expect(w.find('.toolbar .faint').exists()).toBe(false)
    })
  })

  describe('tampon, depuis chaque résultat', () => {
    /** résultat (ligne et bouton du tampon) de l'objet de ce nom */
    const result = (w: W, name: string) =>
      w.findAll('.list .result').find((r) => text(r.get('.item-name').text()).startsWith(name))
    const toggle = (w: W, name: string) => result(w, name)?.find('button.buffer-toggle')
    const mark = (w: W, name: string) => result(w, name)?.find('.item-name .buffer-mark')

    it("offre un bouton par résultat dont l'objet peut partir, pas pour la ceinture ni les piles de runes", async () => {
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

    it("n'en met pas sur un objet compact (rune, gemme…), qui ne quitte pas son fichier", async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Ist Rune', {}, { compact: true })]]))
      const w = await view()
      expect(toggle(w, 'Cap')?.exists()).toBe(true)
      expect(result(w, 'Ist Rune')?.exists()).toBe(true)
      expect(toggle(w, 'Ist Rune')!.exists()).toBe(false)
    })

    it("marque d'un « ⧉ » orange, après son nom, l'objet à l'identifiant du jeu en double, et lui seul", async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako', {}, { duplicateId: true })]]))
      const w = await view()
      expect(result(w, 'Shako')!.find('.item-name .duplicate-mark').exists()).toBe(true)
      expect(result(w, 'Cap')!.find('.duplicate-mark').exists()).toBe(false)
    })

    it("marque aussi d'un « ⧉ » le bandeau d'exemplaires regroupés dont au moins un a l'identifiant en double", async () => {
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

    it("n'en met pas sur le bandeau d'exemplaires regroupés, mais sur chaque exemplaire déplié", async () => {
      items.mockResolvedValue(page([[rec('s1', { name: 'Spirit' }), rec('s2', { name: 'Spirit' })]]))
      const w = await view()
      expect(w.findAll('.list button.buffer-toggle')).toHaveLength(0)
      await w.get('.group-row').trigger('click')
      expect(w.findAll('.list button.buffer-toggle')).toHaveLength(2)
    })

    it('marque le bandeau des exemplaires regroupés du nombre de ceux qui sont dans le tampon', async () => {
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

      // chaque exemplaire déplié garde sa propre marque, sans nombre, et son bouton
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

    it("met l'objet dans le tampon, le confirme et le marque à côté de son nom, sans le sélectionner", async () => {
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

    it("retire du tampon, par sa référence, l'objet qui y est", async () => {
      items.mockResolvedValue(page([[rec('Shako')]]))
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
      const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
      const w = await view()
      await toggle(w, 'Shako')!.trigger('click')
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('ref|Shako')
      expect(mark(w, 'Shako')!.exists()).toBe(false)
    })

    describe('« In the buffer only »', () => {
      /** coche ou décoche l'option ; renvoie le nombre de recherches faites jusque-là */
      async function onlyBuffer(w: W, on: boolean) {
        await w.findAll('input[type=checkbox]')[1].setValue(on)
        await flushPromises()
        return items.mock.calls.length
      }

      it('cochée, relit les résultats quand un objet entre dans le tampon ou en sort', async () => {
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

      it('décochée, un changement du tampon ne relit pas les résultats', async () => {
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

    it("lit le tampon à l'ouverture de l'onglet, et le relit quand les sauvegardes changent", async () => {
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

  describe('favoris, depuis chaque résultat', () => {
    const result = (w: W, name: string) =>
      w.findAll('.list .result').find((r) => text(r.get('.item-name').text()).startsWith(name))
    const buttons = (w: W, name: string) => result(w, name)!.find('.favourite-buttons')
    /** objet d'une liste, porté par ces résultats */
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
      store.openFavourites = null
    })

    it("montre ★ et + au bout de chaque résultat, après le tampon, pas sur le bandeau d'exemplaires", async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')], [rec('s1', { name: 'Spirit' }), rec('s2')]]))
      const w = await view()
      expect(api.favourites).toHaveBeenCalledOnce()
      const last = result(w, 'Shako')!.element.lastElementChild!
      expect(last.classList.contains('favourite-buttons')).toBe(true)
      expect(last.previousElementSibling!.classList.contains('buffer-toggle')).toBe(true)
      expect(buttons(w, 'Shako').find('.star').attributes('title')).toBe('In: Build')
      expect(buttons(w, 'Cap').find('.star').attributes('title')).toBe('In no favourite list')
      expect(w.find('.group-row .favourite-buttons').exists()).toBe(false)
    })

    it("marque d'une ★ dorée, après la marque du tampon, le nom d'un résultat d'une liste, et lui seul", async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('Shako')] }))
      const w = await view()
      const mark = result(w, 'Shako')!.get('.item-name .favourite-mark')
      expect(mark.attributes('title')).toBe('In: Build')
      expect(mark.element.previousElementSibling!.classList.contains('buffer-mark')).toBe(true)
      expect(result(w, 'Cap')!.find('.favourite-mark').exists()).toBe(false)
    })

    it('marque le bandeau des exemplaires regroupés du nombre de ceux qui sont dans une liste', async () => {
      const spirit = (id: string) => rec(id, { name: 'Spirit' })
      items.mockResolvedValue(page([[spirit('s1'), spirit('s2')], [spirit('t1'), spirit('t2')]]))
      vi.mocked(api.favourites).mockResolvedValue({
        lists: [
          { name: 'Runes', entries: [entry('0000bbbb', 's2')] },
          { name: 'Trade', entries: [entry('0000cccc', 's2')] },
        ],
      })
      const w = await view()
      const banners = w.findAll('.group-row')
      const mark = banners[0].get('.item-name .favourite-mark')
      expect(text(mark.text())).toBe('★×1')
      expect(mark.attributes('title')).toBe('In: Runes, Trade')
      expect(banners[1].find('.favourite-mark').exists()).toBe(false)
    })

    it('les désactive sur un objet compact', async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Ist Rune', {}, { compact: true })]]))
      const w = await view()
      expect(buttons(w, 'Ist Rune').find('.star').attributes('disabled')).toBeDefined()
      expect(buttons(w, 'Cap').find('.star').attributes('disabled')).toBeUndefined()
    })

    it("★ ouvre Transfert › Favoris sur les listes de l'objet, sans le sélectionner", async () => {
      items.mockResolvedValue(page([[rec('Cap')], [rec('Shako')]]))
      const w = await view()
      await buttons(w, 'Shako').find('.star').trigger('click')
      expect(store.openFavourites).toEqual({ itemId: 'Shako' })
      expect(w.find('.row.sel').exists()).toBe(false)
    })

    it("+ ajoute l'objet à la liste cochée", async () => {
      items.mockResolvedValue(page([[rec('Cap')]]))
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await view()
      await buttons(w, 'Cap').find('.add').trigger('click')
      await buttons(w, 'Cap').findAll('.menu input[type="checkbox"]')[1].setValue(true)
      await flushPromises()
      expect(add).toHaveBeenCalledWith('Runes', 'Cap')
    })

    it("+ crée une liste et y ajoute l'objet", async () => {
      items.mockResolvedValue(page([[rec('Cap')]]))
      const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(LISTS)
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await view()
      await buttons(w, 'Cap').find('.add').trigger('click')
      await buttons(w, 'Cap').find('.menu .new').trigger('click')
      await buttons(w, 'Cap').find('.create-form input').setValue('Neuve')
      await buttons(w, 'Cap').find('.create-form').trigger('submit')
      await flushPromises()
      expect(create).toHaveBeenCalledWith('Neuve')
      expect(add).toHaveBeenCalledWith('Neuve', 'Cap')
    })
  })
})
