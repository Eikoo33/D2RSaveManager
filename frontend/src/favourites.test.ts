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
  listNames,
  listsOf,
  removeFromList,
  renameList,
  toggleFavourite,
} from './favourites'
import { moveBuffer } from './moveBuffer'
import { store } from './store'

const toasts = () => store.toasts.map((t) => [t.kind, t.text])

/** objet d'une liste, avec les objets du dernier scan qui portent son identifiant */
const entry = (id: string, ...copies: string[]): FavouriteItem =>
  ({ id, name: `Objet ${id}`, copies: copies.map((c) => ({ id: c }) as ItemRecord) }) as FavouriteItem
/** l'anneau de Shael, dont l'identifiant est porté par deux objets (copie faite hors de l'application) */
const RING = entry('1a2b3c4d', '/Shael.d2s#1a2b3c4d', '/Mule.d2s#1a2b3c4d')
const VIEW: FavouritesView = {
  lists: [
    { name: 'Build', entries: [entry('0000beef', '0000beef'), RING] },
    { name: 'Runes', entries: [RING] },
    { name: 'Vide', entries: [] },
  ],
}

/** vue qui suit les favoris */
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
  favourites.loadError = null
})

describe('lecture des favoris par les vues qui les montrent', () => {
  it("lit les listes à l'ouverture d'une vue : leurs noms, et les listes de chaque exemplaire d'un objet", async () => {
    const read = vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    const view = mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    expect(listNames()).toEqual(['Build', 'Runes', 'Vide'])
    expect(listsOf('/Mule.d2s#1a2b3c4d')).toEqual(['Build', 'Runes'])
    expect(listsOf('/Shael.d2s#1a2b3c4d')).toEqual(['Build', 'Runes'])
    expect(listsOf('0000beef')).toEqual(['Build'])
    expect(listsOf('00000000')).toEqual([])
    view.unmount()
  })

  it("ne les lit qu'à l'ouverture de la première vue, puis à celle d'une vue après la fermeture de toutes", async () => {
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

  it('les relit une seule fois quand les sauvegardes changent, quel que soit le nombre de vues ouvertes', async () => {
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
  it("montre un échec de la lecture dans un toast d'erreur et garde les listes", async () => {
    favourites.lists = VIEW.lists
    vi.spyOn(api, 'favourites').mockRejectedValue(new ApiError(500, 'IO', 'Dossier illisible'))
    const view = mount(Follower)
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Dossier illisible']])
    expect(favourites.lists).toEqual(VIEW.lists)
    view.unmount()
  })
  it("garde le message de l'échec de la lecture, effacé par la lecture suivante réussie", async () => {
    const read = vi.spyOn(api, 'favourites').mockRejectedValueOnce(new ApiError(500, 'IO', 'Dossier illisible'))
    const view = mount(Follower)
    await flushPromises()
    expect(favourites.loadError).toBe('Dossier illisible')
    read.mockResolvedValue(VIEW)
    store.revision++
    await flushPromises()
    expect(favourites.loadError).toBeNull()
    view.unmount()
  })
})

describe("ajout et retrait d'un objet d'une liste", () => {
  /** un exemplaire de l'anneau, sur la ligne de la mule */
  const record = { id: '/Mule.d2s#1a2b3c4d', item: { name: 'Anneau' } } as ItemRecord

  it("ajoute l'objet par son id et applique les listes reçues", async () => {
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(VIEW)
    await toggleFavourite('Runes', record, true)
    expect(add).toHaveBeenCalledWith('Runes', '/Mule.d2s#1a2b3c4d')
    expect(listsOf('/Mule.d2s#1a2b3c4d')).toEqual(['Build', 'Runes'])
  })
  it("retire l'objet par l'identifiant du jeu de l'objet de la liste qui porte cet exemplaire", async () => {
    favourites.lists = VIEW.lists
    const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue({ lists: [VIEW.lists[0]] })
    await toggleFavourite('Runes', record, false)
    expect(remove).toHaveBeenCalledWith('Runes', '1a2b3c4d')
    expect(listNames()).toEqual(['Build'])
  })
  it("montre le refus du backend dans un toast d'erreur et garde les listes", async () => {
    favourites.lists = VIEW.lists
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(409, 'COMPACT_ITEM_NOT_FAVOURITE', 'Objet compact'))
    await toggleFavourite('Vide', record, true)
    expect(toasts()).toEqual([['error', 'Objet compact']])
    expect(favourites.lists).toEqual(VIEW.lists)
  })
})

describe("création d'une liste", () => {
  const record = { id: '/Mule.d2s#1a2b3c4d', item: { name: 'Anneau' } } as ItemRecord

  it("crée la liste, puis y ajoute l'objet de la ligne", async () => {
    const created = { lists: [...VIEW.lists, { name: 'Neuve', entries: [] }] }
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(created)
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: [{ name: 'Neuve', entries: [RING] }] })
    await createFavouriteList('Neuve', record)
    expect(create).toHaveBeenCalledWith('Neuve')
    expect(add).toHaveBeenCalledWith('Neuve', '/Mule.d2s#1a2b3c4d')
    expect(create.mock.invocationCallOrder[0]).toBeLessThan(add.mock.invocationCallOrder[0])
    expect(listsOf('/Mule.d2s#1a2b3c4d')).toEqual(['Neuve'])
  })
  it("crée une liste vide quand aucun objet n'est donné", async () => {
    vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [{ name: 'Neuve', entries: [] }] })
    const add = vi.spyOn(api, 'addFavourite')
    await createFavouriteList('Neuve')
    expect(add).not.toHaveBeenCalled()
    expect(listNames()).toEqual(['Neuve'])
  })
  it("montre un nom refusé dans un toast d'erreur, sans rien ajouter", async () => {
    const taken = new ApiError(409, 'FAVOURITE_LIST_EXISTS', 'Liste existante')
    vi.spyOn(api, 'createFavouriteList').mockRejectedValue(taken)
    const add = vi.spyOn(api, 'addFavourite')
    await createFavouriteList('runes', record)
    expect(toasts()).toEqual([['error', 'Liste existante']])
    expect(add).not.toHaveBeenCalled()
  })
})

describe('ajout des objets sélectionnés à une liste', () => {
  const record = (id: string, name: string, compact = false) => ({ id, item: { name }, compact }) as ItemRecord
  const SHAKO = record('/Bob.d2s#0000beef', 'Shako')
  const RING_MULE = record('/Mule.d2s#1a2b3c4d', 'Anneau')
  const RING_SHAEL = record('/Shael.d2s#1a2b3c4d', 'Anneau')
  const BER = record('/Bob.d2s#2', 'Rune Ber', true)

  it("ajoute un à un les objets qui n'y sont pas, puis résume : ajoutés, déjà dans la liste, pas favoris", async () => {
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
      ['ok', 'Added to Runes: Anneau, Shako. Already in the list: Anneau. Cannot be a favourite: Rune Ber.'],
    ])
  })
  it("n'ajoute rien quand chaque objet y est déjà ou n'est pas un favori possible : le toast informe", async () => {
    store.status = { language: 'fr' } as Status
    favourites.lists = VIEW.lists
    const add = vi.spyOn(api, 'addFavourite')
    await addToFavouriteList('Runes', [RING_MULE, BER])
    expect(add).not.toHaveBeenCalled()
    expect(toasts()).toEqual([['info', 'Déjà dans la liste : Anneau. Ne peut pas être un favori : Rune Ber.']])
  })
  it("crée d'abord la liste quand on le demande, puis y ajoute les objets", async () => {
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: [{ name: 'Neuve', entries: [] }] })
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: [{ name: 'Neuve', entries: [RING] }] })
    await addToFavouriteList('Neuve', [RING_MULE], true)
    expect(create).toHaveBeenCalledWith('Neuve')
    expect(add).toHaveBeenCalledWith('Neuve', '/Mule.d2s#1a2b3c4d')
    expect(create.mock.invocationCallOrder[0]).toBeLessThan(add.mock.invocationCallOrder[0])
    expect(toasts()).toEqual([['ok', 'Added to Neuve: Anneau.']])
  })
  it("s'arrête au premier refus du backend : un toast d'erreur, sans résumé", async () => {
    favourites.lists = [{ name: 'Runes', entries: [] }]
    const add = vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'Objet introuvable'))
    await addToFavouriteList('Runes', [SHAKO, RING_MULE])
    expect(add).toHaveBeenCalledOnce()
    expect(toasts()).toEqual([['error', 'Objet introuvable']])
  })
  it("n'ajoute rien à une liste dont la création est refusée", async () => {
    const taken = new ApiError(409, 'FAVOURITE_LIST_EXISTS', 'Liste existante')
    vi.spyOn(api, 'createFavouriteList').mockRejectedValue(taken)
    const add = vi.spyOn(api, 'addFavourite')
    await addToFavouriteList('runes', [SHAKO], true)
    expect(add).not.toHaveBeenCalled()
    expect(toasts()).toEqual([['error', 'Liste existante']])
  })
})

describe('changements des listes qui renvoient leur refus (sous-onglet Favoris)', () => {
  const refused = new ApiError(409, 'FAVOURITE_LIST_EXISTS', 'Liste existante')
  const AFTER: FavouritesView = { lists: [{ name: 'Gear', entries: [RING] }] }

  it('appliquent les listes reçues, chacune par sa route', async () => {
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
      [() => removeFromList('Gear', '1a2b3c4d'), take, ['Gear', '1a2b3c4d']],
    ] as const) {
      favourites.lists = VIEW.lists
      await change()
      expect(spy).toHaveBeenCalledWith(...args)
      expect(listNames()).toEqual(['Gear'])
    }
    expect(toasts()).toEqual([])
  })
  it('lèvent le refus du backend, sans toast, et gardent les listes', async () => {
    favourites.lists = VIEW.lists
    vi.spyOn(api, 'renameFavouriteList').mockRejectedValue(refused)
    await expect(renameList('Build', 'Runes')).rejects.toBe(refused)
    expect(toasts()).toEqual([])
    expect(favourites.lists).toEqual(VIEW.lists)
  })
})

describe("mise d'une liste dans le tampon", () => {
  const buffered = { reference: 'ref|ring', name: 'Anneau', itemId: '/Mule.d2s#1a2b3c4d' } as BufferedItem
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

  it('montre le nouveau tampon, applique les listes reçues et résume le sort des objets dans un succès', async () => {
    favourites.lists = VIEW.lists
    const put = vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue(
      result({
        added: ['Anneau', 'Shako'],
        alreadyInBuffer: ['Arachnid Mesh'],
        notFound: ['Bul-Kathos Wedding Band'],
        firstCopyOnly: ['Shako'],
      }),
    )
    await favouritesToBuffer('Runes')
    expect(put).toHaveBeenCalledWith('Runes')
    expect(moveBuffer.entries).toEqual([buffered])
    expect(listNames()).toEqual(['Runes'])
    expect(toasts()).toEqual([
      [
        'ok',
        'Put in the buffer: Anneau, Shako. Already in the buffer: Arachnid Mesh. Not found: Bul-Kathos Wedding Band. ' +
          'First copy only (duplicated identifier): Shako.',
      ],
    ])
  })
  it("annonce sans succès une liste dont aucun objet n'est entré dans le tampon", async () => {
    vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue(result({ notFound: ['Bul-Kathos Wedding Band'] }))
    await favouritesToBuffer('Runes')
    expect(toasts()).toEqual([['info', 'Not found: Bul-Kathos Wedding Band.']])
  })
  it('lève le refus du backend, sans toast, et garde les listes', async () => {
    favourites.lists = VIEW.lists
    const refused = new ApiError(404, 'FAVOURITE_LIST_NOT_FOUND', 'Liste inconnue')
    vi.spyOn(api, 'favouritesToBuffer').mockRejectedValue(refused)
    await expect(favouritesToBuffer('Runes')).rejects.toBe(refused)
    expect(toasts()).toEqual([])
    expect(favourites.lists).toEqual(VIEW.lists)
  })
})
