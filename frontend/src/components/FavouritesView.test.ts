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

/** objet décrit, comme `ItemRecord.item` */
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

/** objet lu : un exemplaire d'un favori */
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
    x: 0,
    y: 4,
    contentHash: '84aa7b8472e06373',
    compact: false,
    duplicateId: false,
    ...over,
  }) as ItemRecord

/** favori : l'instantané de l'objet et ses exemplaires */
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

describe('FavouritesView, listes et objets', () => {
  it('montre les listes dans leur ordre, avec leur nombre d’objets, la première choisie', async () => {
    const w = await view()
    expect(favourites).toHaveBeenCalledTimes(1)
    expect(w.get('h2').text()).toBe('Favourite lists')
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
    expect(chosen(w)).toEqual(['Build'])
    expect(w.get('.entries-head h3').text()).toBe('Build')
    expect(w.find('.empty').exists()).toBe(false)
  })

  it('dit ne pas encore avoir de liste', async () => {
    favourites.mockResolvedValue({ lists: [] })
    const w = await view()
    expect(w.get('.empty').text()).toBe('No favourite list yet.')
    expect(w.find('.entries-head').exists()).toBe(false)
  })

  it('montre chaque objet : image, nom dans la couleur de sa qualité, exemplaires, introuvable grisé', async () => {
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

  it('donne le dernier endroit où un introuvable a été vu', async () => {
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

  it('écrit les noms dans la police des noms d’objets de l’onglet Objets', async () => {
    const w = await view()
    expect(entries(w).every((e) => e.get('.name').classes().includes('item-name'))).toBe(true)
  })

  it("montre l'image propre d'un introuvable d'après son instantané", async () => {
    favourites.mockResolvedValue({ lists: [list('Build', [entry({ code: 'hax', category: 'weap', uniqueId: 0 })])] })
    const w = await view()
    expect(entries(w)[0].get('img').attributes('src')).toMatch(/\/uniques\/thegnasher\.png$/)
  })

  it('choisit une autre liste, vide, et la garde', async () => {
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

  it('revient à la première liste quand la liste choisie a disparu', async () => {
    const w = await view()
    await w.findAll('.lists li')[1].trigger('click')
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP])] })
    store.revision++
    await flushPromises()
    expect(chosen(w)).toEqual(['Build'])
  })

  it('montre la fiche du premier exemplaire de l’objet survolé, rien pour un introuvable', async () => {
    const w = await view()
    expect(w.get('.hover-hint').text()).toBe('Hover an item to see its card')
    await entries(w)[1].trigger('mouseenter')
    expect(w.get('.item-card .name').text()).toBe('Harlequin Crest')
    const lists = w.get('.item-card .item-favourite-lists')
    expect(lists.findAll('li').map((li) => li.text())).toEqual(['Build'])
    expect(w.get('.item-card .tooltip').element.nextElementSibling).toBe(lists.element)
    await entries(w)[2].trigger('mouseenter')
    expect(w.get('.item-card .name').text()).toBe('Harlequin Crest')
    favourites.mockResolvedValue({ lists: [list('Build', [GRIP, entry({ ...SHAKO, copies: [] })])] })
    store.revision++
    await flushPromises()
    expect(w.find('.hover-hint').exists()).toBe(true)
  })

  it("n'affiche pas l'échec de la lecture dans sa colonne : le toast du module suffit", async () => {
    favourites.mockRejectedValueOnce(new Error('backend offline'))
    const w = await view()
    expect(w.find('.lists-column').text()).not.toContain('backend offline')
    expect(w.find('.load-error').exists()).toBe(false)
    store.revision++
    await flushPromises()
    expect(lists(w)).toEqual(['Build 3', 'runes 0'])
  })
})

/** vue du tampon renvoyée par l'API */
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })

describe('FavouritesView, gestion des listes', () => {
  beforeEach(() => {
    dialog.current = null
    moveBuffer.entries = []
    moveBuffer.notices = []
  })

  it('crée une liste au nom saisi (sans les espaces autour), puis la choisit', async () => {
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

  it('ne crée rien pour un nom vide', async () => {
    const create = vi.spyOn(api, 'createFavouriteList')
    const w = await view()
    await w.get('.new-list input').setValue('   ')
    await w.get('.new-list').trigger('submit')
    expect(create).not.toHaveBeenCalled()
  })

  it("affiche le refus de l'API sous les listes, effacé par l'action suivante", async () => {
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

  it('renomme une liste sur place : Entrée valide, la liste choisie suit son nouveau nom', async () => {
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

  it("garde la liste choisie quand une autre est renommée", async () => {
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

  it('abandonne le renommage avec Échap, ou sans changement de nom, ou avec un nom vide', async () => {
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

  it('affiche le refus du renommage et garde le champ ouvert', async () => {
    vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(new Error('A favourite list is already named runes.'))
    const w = await view()
    await w.findAll('.lists li')[0].get('button.rename').trigger('click')
    await w.get('input.rename-input').setValue('Runes')
    await w.get('input.rename-input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(w.get('.refused.error-text').text()).toBe('A favourite list is already named runes.')
    expect(w.find('input.rename-input').exists()).toBe(true)
  })

  it('supprime une liste après confirmation ; la première liste est alors choisie', async () => {
    const remove = vi.spyOn(api, 'deleteFavouriteList').mockResolvedValue({ lists: [list('runes')] })
    const w = await view()
    const bin = w.findAll('.lists li')[0].get('button.delete')
    // une corbeille dessinée dans la couleur du bouton (l'émoji 🗑 n'était qu'un pavé sombre)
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

  it('ne supprime rien sans confirmation, et affiche un refus', async () => {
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

describe('FavouritesView, objets de la liste', () => {
  beforeEach(() => {
    moveBuffer.entries = []
    moveBuffer.notices = []
    store.toasts = []
  })

  it('retire un objet de la liste avec ✕', async () => {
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

  it('affiche le refus du retrait au-dessus des objets', async () => {
    vi.spyOn(api, 'removeFavourite').mockRejectedValue(new Error('Not in the list.'))
    const w = await view()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(w.get('.entries-column .refused.error-text').text()).toBe('Not in the list.')
  })

  it('met la liste choisie dans le tampon par le module (sort des objets : favourites.test.ts)', async () => {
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

  it('affiche le refus de la mise dans le tampon, et ne la propose pas pour une liste vide', async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(new Error('No favourite list is named Build.'))
    const w = await view()
    await w.get('button.to-buffer').trigger('click')
    await flushPromises()
    expect(w.get('.entries-column .refused.error-text').text()).toBe('No favourite list is named Build.')
    await w.findAll('.lists li')[1].trigger('click')
    expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
    expect(w.find('.entries-column .refused').exists()).toBe(false)
  })

  it("ne propose pas la mise dans le tampon d'une liste dont aucun objet n'est trouvé", async () => {
    favourites.mockResolvedValue({ lists: [list('Lost', [RING])] })
    const w = await view()
    expect(w.get('button.to-buffer').attributes('disabled')).toBeDefined()
  })
})

describe("FavouritesView, listes d'un objet (openFavourites)", () => {
  const VIEW3: View = {
    lists: [list('Build', [GRIP, SHAKO]), list('Gear', [RING, entry({ ...SHAKO })]), list('runes')],
  }
  beforeEach(() => favourites.mockResolvedValue(VIEW3))

  it("ne montre que les listes qui contiennent l'objet demandé, et le met en évidence", async () => {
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

  it('garde la liste choisie si elle contient l’objet, sinon prend la première qui le contient', async () => {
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

  it("dit qu'un objet n'est dans aucune liste, puis montre toutes les listes avec ✕", async () => {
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

  it("montre toutes les listes pour une demande sans objet", async () => {
    openFavourites('1a2b3c4d')
    const w = await view()
    openFavourites()
    await flushPromises()
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(lists(w)).toEqual(['Build 2', 'Gear 2', 'runes 0'])
  })
})

describe('FavouritesView, ajout par la recherche', () => {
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
  /** l'objet déjà dans la liste Build, par l'un de ses exemplaires */
  const HELD = SHAKO.copies[1]

  /** tape `q` dans la recherche de la liste choisie et laisse passer la temporisation et la réponse */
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

  it('propose la recherche sous les objets de la liste choisie, seulement quand une liste est choisie', async () => {
    const w = await view()
    const column = w.get('.entries-column')
    expect(column.get('.add-items h4').text()).toBe('Add items')
    expect(column.element.lastElementChild).toBe(w.get('.add-items').element)
    // les listes sont partagées : la vue sans liste est ouverte seule, pour qu'elle les relise
    w.unmount()
    favourites.mockResolvedValue({ lists: [] })
    const empty = await view()
    expect(empty.find('.add-items').exists()).toBe(false)
  })

  it('ne refuse qu’un objet compact, en disant pourquoi ; un objet déjà dans une liste reste proposé', async () => {
    const w = await view()
    await searched(w, 'x')
    expect(results(w).map((r) => [r.get('.item-name').text(), r.get('button.pick').attributes('title')])).toEqual([
      ['Arachnid Mesh', 'Add to a favourite list'],
      ['Ber Rune', 'Cannot be a favourite'],
      ['Harlequin Crest', 'Add to a favourite list'],
    ])
    const disabled = results(w).map((r) => r.get('button.pick').attributes('disabled') !== undefined)
    expect(disabled).toEqual([false, true, false])
  })

  it('un clic sur un résultat ouvre sous lui le menu des listes, cochées quand l’objet y est', async () => {
    const w = await view()
    await searched(w, 'x')
    await results(w)[2].get('button.pick').trigger('click')
    const rows = results(w)[2].findAll('[role="menu"] label')
    expect(rows.map((r) => r.text())).toEqual(['Build', 'runes'])
    expect(rows.map((r) => (r.get('input').element as HTMLInputElement).checked)).toEqual([true, false])
    expect(results(w)[2].get('[role="menu"] button.new').text()).toBe('New list…')
  })

  it('cocher une liste y ajoute l’objet, décocher l’en retire, et le menu se ferme', async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue(VIEW)
    const w = await view()
    await searched(w, 'x')
    await results(w)[2].get('button.pick').trigger('click')
    await results(w)[2].findAll('[role="menu"] input')[1].setValue(true)
    await flushPromises()
    expect(add).toHaveBeenCalledWith('runes', HELD.id)
    expect(w.find('[role="menu"]').exists()).toBe(false)
    await results(w)[2].get('button.pick').trigger('click')
    await results(w)[2].findAll('[role="menu"] input')[0].setValue(false)
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('Build', SHAKO.id)
    expect(w.find('[role="menu"]').exists()).toBe(false)
  })

  it('« New list… » crée la liste avec l’objet, et le menu se ferme', async () => {
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(VIEW)
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    const w = await view()
    await searched(w, 'mesh')
    await results(w)[0].get('button.pick').trigger('click')
    await results(w)[0].get('[role="menu"] button.new').trigger('click')
    await results(w)[0].get('[role="menu"] input[type="text"]').setValue(' Trade ')
    await results(w)[0].get('[role="menu"] form').trigger('submit')
    await flushPromises()
    expect(create).toHaveBeenCalledWith('Trade')
    expect(add).toHaveBeenCalledWith('Trade', OTHER.id)
    expect(w.find('[role="menu"]').exists()).toBe(false)
  })

  it("montre le refus de l'ajout dans un toast d'erreur, comme le + des lignes", async () => {
    store.toasts.splice(0)
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new Error('Unknown item.'))
    const w = await view()
    await searched(w, 'mesh')
    await results(w)[0].get('button.pick').trigger('click')
    await results(w)[0].findAll('[role="menu"] input')[0].setValue(true)
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Unknown item.']])
    expect(w.find('.entries-column .refused').exists()).toBe(false)
  })

  it('montre la fiche du résultat survolé ou pris par le clavier, puis revient à la précédente', async () => {
    const w = await view()
    await searched(w, 'x')
    await results(w)[0].trigger('mouseenter')
    expect(w.get('.item-card .name').text()).toBe('Arachnid Mesh')
    await results(w)[0].trigger('mouseleave')
    expect(w.find('.item-card .name').exists()).toBe(false)
    expect(w.find('.hover-hint').exists()).toBe(true)
    await entries(w)[0].trigger('mouseenter')
    await results(w)[2].trigger('focusin')
    expect(w.get('.item-card .name').text()).toBe('Harlequin Crest')
    expect(w.findAll('.item-card .item-favourite-lists li').map((li) => li.text())).toEqual(['Build'])
    await results(w)[2].trigger('focusout')
    expect(w.get('.item-card .name').text()).toBe('Venom Grip')
  })
})
