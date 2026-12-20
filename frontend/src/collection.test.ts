import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import { api, ApiError, type CollectionView, type Status } from './api'
import {
  collection,
  collectionPercent,
  collectionSummary,
  currentCollectionSummary,
  followCollection,
  loadCollection,
  markCollectionSeen,
  restoreCollection,
  startCollection,
} from './collection'
import { formatDate } from './i18n'
import { store } from './store'

/** collection commencée du mode affiché, avec `novelties` nouveautés */
const view = (novelties = 0, found = 12): CollectionView => ({
  gameMode: { gameKind: 'rotw', hardcore: false },
  state: 'started',
  startedAt: Date.UTC(2026, 11, 1),
  found,
  total: 688,
  novelties,
  originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
  categories: [],
  lastFinds: [],
  progress: [],
})

/** vue qui suit la collection */
const Follower = defineComponent({
  setup() {
    followCollection()
    return () => h('div')
  },
})

/** onglets gardés en vie comme ceux de l'application : `shown` montre ou cache la vue qui suit la collection */
function tabs() {
  const shown = ref(true)
  const w = mount(
    defineComponent({
      setup: () => () => h(KeepAlive, null, [shown.value ? h(Follower, { key: 'c' }) : h('p', { key: 'o' })]),
    }),
  )
  return { w, shown }
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', collectionNovelties: 0, gameMode: { gameKind: 'rotw', hardcore: false } } as Status
  store.revision = 0
  collection.view = null
  collection.loading = false
  collection.error = null
})

describe('lecture de la collection', () => {
  it('garde la vue lue, et signale la lecture en cours', async () => {
    let done!: (v: CollectionView) => void
    vi.spyOn(api, 'collection').mockReturnValue(new Promise((r) => (done = r)))
    const loading = loadCollection()
    expect(collection.loading).toBe(true)
    done(view())
    await loading
    expect(collection.loading).toBe(false)
    expect(collection.view).toEqual(view())
    expect(collection.error).toBeNull()
  })

  it("garde le message d'un échec, effacé par la lecture suivante réussie", async () => {
    vi.spyOn(api, 'collection').mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Disque illisible'))
    await loadCollection()
    expect(collection.error).toBe('Disque illisible')
    expect(collection.loading).toBe(false)
    vi.mocked(api.collection).mockResolvedValue(view())
    await loadCollection()
    expect(collection.error).toBeNull()
    expect(collection.view).toEqual(view())
  })
})

describe('démarrage', () => {
  it('démarre la collection avec le choix donné, relit la vue et renvoie ce qui a été repris', async () => {
    const start = vi.spyOn(api, 'startCollection').mockResolvedValue({ fromChronicle: 40, foundBefore: 7 })
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    await expect(startCollection('takeOver')).resolves.toEqual({ fromChronicle: 40, foundBefore: 7 })
    expect(start).toHaveBeenCalledWith('takeOver')
    expect(collection.view).toEqual(view())
  })

  it('transmet un refus sans relire la vue', async () => {
    const refusal = new ApiError(409, 'COLLECTION_ALREADY_STARTED', 'Déjà commencée')
    vi.spyOn(api, 'startCollection').mockRejectedValue(refusal)
    const read = vi.spyOn(api, 'collection')
    await expect(startCollection('new')).rejects.toBe(refusal)
    expect(read).not.toHaveBeenCalled()
  })
})

describe("restauration d'une copie", () => {
  const restored = { day: '20261219-ROTW', startedAt: Date.UTC(2026, 10, 1), found: 12, setAside: null }

  it("restaure la copie du jour donné, puis consulte la collection restaurée : ses nouveautés sont vues", async () => {
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(restored)
    vi.spyOn(api, 'collection').mockResolvedValue(view(4))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 4 })
    store.status!.collectionNovelties = 4
    await expect(restoreCollection('20261219-ROTW')).resolves.toEqual(restored)
    expect(restore).toHaveBeenCalledWith('20261219-ROTW')
    expect(collection.view).toEqual(view(4))
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
  })

  it('transmet un refus sans relire la vue', async () => {
    const refusal = new ApiError(409, 'BACKUP_RUNNING', 'Une copie est en cours')
    vi.spyOn(api, 'restoreCollection').mockRejectedValue(refusal)
    const read = vi.spyOn(api, 'collection')
    await expect(restoreCollection('20261219-ROTW')).rejects.toBe(refusal)
    expect(read).not.toHaveBeenCalled()
  })
})

describe('nouveautés vues', () => {
  it('efface les nouveautés et le compteur du statut', async () => {
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    store.status!.collectionNovelties = 3
    await markCollectionSeen()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
  })

  it('sans statut lu, efface seulement les nouveautés', async () => {
    vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    store.status = null
    await expect(markCollectionSeen()).resolves.toBeUndefined()
    expect(store.status).toBeNull()
  })

  it('transmet un refus, le compteur reste', async () => {
    vi.spyOn(api, 'markCollectionSeen').mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Disque plein'))
    store.status!.collectionNovelties = 3
    await expect(markCollectionSeen()).rejects.toThrow('Disque plein')
    expect(store.status!.collectionNovelties).toBe(3)
  })
})

describe('suivi par la vue de la collection', () => {
  it("lit la collection à l'affichage, sans effacer de nouveauté quand il n'y en a pas", async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const seen = vi.spyOn(api, 'markCollectionSeen')
    mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    expect(collection.view).toEqual(view())
    expect(seen).not.toHaveBeenCalled()
  })

  it('consulter la collection efface ses nouveautés, une fois la vue lue avec elles', async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view(2))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 2 })
    store.status!.collectionNovelties = 2
    mount(Follower)
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
    // la vue lue garde les nouveautés qu'elle montre
    expect(collection.view!.novelties).toBe(2)
  })

  it("un effacement refusé laisse le compteur, sans message : la consultation suivante réessaie", async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view(2))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Disque plein'))
    store.status!.collectionNovelties = 2
    mount(Follower)
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(2)
    expect(store.toasts).toEqual([])
  })

  it("une lecture échouée n'efface rien, même si la vue gardée d'avant avait des nouveautés", async () => {
    collection.view = view(2)
    vi.spyOn(api, 'collection').mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    const seen = vi.spyOn(api, 'markCollectionSeen')
    mount(Follower)
    await flushPromises()
    expect(seen).not.toHaveBeenCalled()
  })

  it("relit la collection à chaque retour sur l'onglet, une seule fois, et rien pendant qu'il est caché", async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const { shown } = tabs()
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(1)
    shown.value = false
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(1)
    shown.value = true
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
  })

  it('relit la collection quand les sauvegardes ou le mode affiché changent, et efface les nouveautés', async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 1 })
    tabs()
    await flushPromises()
    // un scan pendant que l'onglet est affiché : une nouvelle trouvaille
    read.mockResolvedValue(view(1, 13))
    store.status!.collectionNovelties = 1
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(collection.view!.found).toBe(13)
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
    // un autre mode affiché, sans nouveauté
    read.mockResolvedValue(view())
    store.status!.gameMode = { gameKind: 'expansion', hardcore: true }
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(3)
    expect(seen).toHaveBeenCalledOnce()
  })

  it("ne relit plus rien une fois la vue fermée", async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const w = mount(Follower)
    await flushPromises()
    w.unmount()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
  })
})

describe('pourcentage trouvé', () => {
  it.each([
    [0, 688, 0],
    [12, 688, 1],
    [344, 688, 50],
    [687, 688, 99],
    [688, 688, 100],
    [0, 0, 0],
  ])('%i sur %i : %i %%', (found, total, percent) => {
    expect(collectionPercent(found, total)).toBe(percent)
  })
})

describe('résumé d’une collection', () => {
  const started = Date.UTC(2026, 11, 1)

  it('dit le début et les trouvailles', () => {
    expect(collectionSummary(started, 1234)).toBe(`started on ${formatDate(started)}, 1,234 found`)
  })

  it('dit la collection actuelle commencée par son début et ses trouvailles', () => {
    expect(currentCollectionSummary({ state: 'started', startedAt: started, found: 12 })).toBe(
      `started on ${formatDate(started)}, 12 found`,
    )
  })

  it.each([
    ['notStarted', 'not started'],
    ['unreadable', 'cannot be read'],
  ] as const)('dit la collection actuelle %s', (state, text) => {
    expect(currentCollectionSummary({ state, startedAt: null, found: null })).toBe(text)
  })

  it('accepte la vue de l’onglet Collection', () => {
    expect(currentCollectionSummary(view(0, 7))).toBe(`started on ${formatDate(view().startedAt!)}, 7 found`)
  })
})
