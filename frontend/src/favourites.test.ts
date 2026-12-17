import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { api, ApiError, type FavouriteItem, type FavouritesView, type ItemRecord, type Status } from './api'
import { createFavouriteList, favourites, followFavourites, listNames, listsOf, toggleFavourite } from './favourites'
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
