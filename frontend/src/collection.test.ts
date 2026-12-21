import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import { api, ApiError, type CollectionRestored, type CollectionView, type DatedCollections, type Status } from './api'
import {
  collection,
  chooseCollection,
  collectionPercent,
  collectionPercentText,
  collectionSummary,
  currentCollectionSummary,
  datedOutcomeSentences,
  deleteDatedCollection,
  followCollection,
  loadCollection,
  markCollectionSeen,
  restoreCollection,
  startDatedCollection,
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

/** collection datée et trophées du mode affiché : par défaut, réglage actif, aucune collection datée ni trophée */
const overview = (over: Partial<DatedCollections> = {}): DatedCollections => ({
  enabled: true,
  total: 688,
  dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
  trophies: [],
  trophiesReadable: true,
  ...over,
})

const STARTED = Date.UTC(2026, 11, 1)
const ENDED = Date.UTC(2026, 11, 9)
/** collection datée en cours depuis STARTED, et un trophée */
const withDated = (state: DatedCollections['dated']['state'] = 'inProgress') =>
  overview({
    dated: { state, startedAt: STARTED, endedAt: null, found: 4 },
    trophies: [{ startedAt: Date.UTC(2026, 0, 1), endedAt: ENDED, found: 688 }],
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
  collection.choice = { which: 'global' }
  collection.dated = null
  vi.spyOn(api, 'datedCollections').mockResolvedValue(overview())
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

describe("restauration d'une copie", () => {
  const restored: CollectionRestored = {
    day: '20261219-ROTW',
    startedAt: Date.UTC(2026, 10, 1),
    found: 12,
    setAside: null,
    dated: 'none',
    datedSetAside: null,
    datedWonAsTrophy: false,
    trophiesAdded: 0,
  }

  it("restaure la copie du jour donné, puis consulte la collection restaurée : ses nouveautés sont vues", async () => {
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue(restored)
    vi.spyOn(api, 'collection').mockResolvedValue(view(4))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 4 })
    store.status!.collectionNovelties = 4
    await expect(restoreCollection('20261219-ROTW')).resolves.toEqual(restored)
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', undefined)
    expect(collection.view).toEqual(view(4))
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
  })

  it('transmet le choix de la collection datée', async () => {
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue({ ...restored, dated: 'replaced' })
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    await expect(restoreCollection('20261219-ROTW', 'replace')).resolves.toEqual({ ...restored, dated: 'replaced' })
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', 'replace')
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

describe('pourcentage trouvé écrit', () => {
  it.each([
    [0, 135, '0%', '0 %'],
    [1, 135, '< 1%', '< 1 %'],
    [2, 212, '< 1%', '< 1 %'],
    [3, 212, '1%', '1 %'],
    [675, 676, '99%', '99 %'],
    [676, 676, '100%', '100 %'],
    [0, 0, '0%', '0 %'],
  ])('%i sur %i : %s en anglais, %s en français', (found, total, en, fr) => {
    expect(collectionPercentText(found, total)).toBe(en)
    store.status = { language: 'fr' } as Status
    expect(collectionPercentText(found, total)).toBe(fr)
  })
})

describe('résumé d’une collection', () => {
  const started = Date.UTC(2026, 11, 1)

  it('dit le début et les trouvailles', () => {
    expect(collectionSummary(started, 1234)).toBe(`started on ${formatDate(started)}, 1,234 found`)
  })

  it.each([
    [1, 'en', '1 found'],
    [558, 'fr', '558 trouvés'],
    [1, 'fr', '1 trouvé'],
    [0, 'fr', '0 trouvé'],
  ] as const)('accorde %i trouvaille(s) en %s : %s', (found, language, text) => {
    store.status = { language } as Status
    expect(collectionSummary(started, found)).toMatch(new RegExp(`, ${text}$`))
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

describe('devenir de la collection datée apportée par une restauration ou un import', () => {
  it.each([
    ['none', []],
    ['restored', ['The dated collection is put back.']],
    ['kept', ['The dated collection in progress is kept.']],
    ['replaced', ['The dated collection in progress is replaced.']],
    ['alreadyTrophy', ['The dated collection is not put back: a trophy has its start date.']],
    ['unreadable', ['The dated collection is not put back: it cannot be read.']],
  ] as const)('%s', (outcome, sentences) => {
    expect(datedOutcomeSentences(outcome, null, false)).toEqual(sentences)
  })

  it('dit la mise de côté de la collection datée en cours', () => {
    expect(datedOutcomeSentences('replaced', 'C:\\data\\set-aside\\d.json', false)).toEqual([
      'The dated collection in progress is replaced.',
      'It was set aside in C:\\data\\set-aside\\d.json.',
    ])
  })

  it('dit la collection datée en cours déjà gagnée, finie', () => {
    expect(datedOutcomeSentences('none', 'C:\\data\\set-aside\\d.json', true)).toEqual([
      'The dated collection in progress was already won: a trophy has its start date. It is ended.',
      'It was set aside in C:\\data\\set-aside\\d.json.',
    ])
  })
})

describe('collection datée et trophées', () => {
  it("lit la collection datée et les trophées à chaque consultation, puis la collection globale", async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const dated = vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    mount(Follower)
    await flushPromises()
    expect(dated).toHaveBeenCalledOnce()
    expect(collection.dated).toEqual(withDated())
    expect(read).toHaveBeenCalledWith({ which: 'global' })
    store.revision++
    await flushPromises()
    expect(dated).toHaveBeenCalledTimes(2)
    expect(read).toHaveBeenCalledTimes(2)
  })

  it('lecture refusée de la collection datée : rien d’elle ne se montre, la globale reste', async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    vi.mocked(api.datedCollections).mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Disque illisible'))
    collection.dated = withDated()
    mount(Follower)
    await flushPromises()
    expect(collection.dated).toBeNull()
    expect(collection.view).toEqual(view())
    expect(collection.error).toBeNull()
  })

  it.each([
    ['la collection datée', { which: 'dated' }],
    ['un trophée', { which: 'trophy', started: Date.UTC(2026, 0, 1) }],
  ] as const)('choisir %s la lit et la montre', async (_name, choice) => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection(choice)
    expect(collection.choice).toEqual(choice)
    expect(read).toHaveBeenCalledWith(choice)
  })

  it.each([
    ['en pause', 'paused'],
    ['complète', 'complete'],
  ] as const)('la collection datée %s se montre aussi', async (_name, state) => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated(state))
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection({ which: 'dated' })
    expect(read).toHaveBeenCalledWith({ which: 'dated' })
  })

  it.each([
    ['la collection datée illisible', withDated('unreadable'), { which: 'dated' }],
    ['la collection datée absente', overview(), { which: 'dated' }],
    ['un trophée absent', withDated(), { which: 'trophy', started: 1 }],
    ['la collection datée, réglage coupé', overview({ enabled: false, dated: withDated().dated }), { which: 'dated' }],
    [
      'un trophée, réglage coupé',
      overview({ enabled: false, trophies: withDated().trophies }),
      { which: 'trophy', started: Date.UTC(2026, 0, 1) },
    ],
  ] as const)('%s ne se montre pas : retour à la collection globale', async (_name, dated, choice) => {
    vi.mocked(api.datedCollections).mockResolvedValue(dated)
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection(choice)
    expect(collection.choice).toEqual({ which: 'global' })
    expect(read).toHaveBeenCalledOnce()
    expect(read).toHaveBeenCalledWith({ which: 'global' })
  })

  it('sans collection datée lue, ni la collection datée ni un trophée ne se montrent', async () => {
    vi.mocked(api.datedCollections).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection({ which: 'dated' })
    expect(read).toHaveBeenCalledWith({ which: 'global' })
  })

  it.each(['DATED_COLLECTIONS_TURNED_OFF', 'DATED_COLLECTION_NOT_FOUND', 'TROPHY_NOT_FOUND'])(
    'lecture refusée (%s) : relit la collection datée et revient à la collection globale',
    async (code) => {
      vi.mocked(api.datedCollections).mockResolvedValue(withDated())
      const read = vi
        .spyOn(api, 'collection')
        .mockRejectedValueOnce(new ApiError(404, code, 'Disparue'))
        .mockResolvedValue(view())
      await chooseCollection({ which: 'dated' })
      expect(collection.choice).toEqual({ which: 'global' })
      expect(api.datedCollections).toHaveBeenCalledTimes(2)
      expect(read.mock.calls).toEqual([[{ which: 'dated' }], [{ which: 'global' }]])
      expect(collection.view).toEqual(view())
      expect(collection.error).toBeNull()
    },
  )

  it('une autre lecture refusée garde la collection choisie et montre le message', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockRejectedValue(new ApiError(409, 'TROPHIES_UNREADABLE', 'Trophées illisibles'))
    await chooseCollection({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(collection.choice).toEqual({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(collection.error).toBe('Trophées illisibles')
  })

  it('la collection globale refusée ne se relit pas en boucle', async () => {
    const read = vi.spyOn(api, 'collection').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_NOT_FOUND', 'x'))
    await chooseCollection({ which: 'global' })
    expect(read).toHaveBeenCalledOnce()
    expect(collection.error).toBe('x')
  })

  it('consulter la collection datée efface les nouveautés ; un trophée n’écrit rien', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view(2))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 2 })
    await chooseCollection({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(seen).not.toHaveBeenCalled()
    await chooseCollection({ which: 'dated' })
    expect(seen).toHaveBeenCalledOnce()
  })

  it('un autre mode affiché revient à la collection globale', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    tabs()
    await flushPromises()
    await chooseCollection({ which: 'dated' })
    store.status!.gameMode = { gameKind: 'expansion', hardcore: false }
    await flushPromises()
    expect(collection.choice).toEqual({ which: 'global' })
    expect(read).toHaveBeenLastCalledWith({ which: 'global' })
    // un changement des sauvegardes garde la collection choisie
    await chooseCollection({ which: 'dated' })
    store.revision++
    await flushPromises()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(read).toHaveBeenLastCalledWith({ which: 'dated' })
  })
})

describe('nouveautés de la collection datée', () => {
  it('globale montrée sans nouveauté, nouveautés de la collection datée au statut : les efface', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    store.status!.collectionNovelties = 3
    mount(Follower)
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
  })

  it('un trophée montré n’efface jamais les nouveautés du statut', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    const seen = vi.spyOn(api, 'markCollectionSeen')
    store.status!.collectionNovelties = 3
    await chooseCollection({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(seen).not.toHaveBeenCalled()
  })

  it('sans statut lu, seules les nouveautés de la vue comptent', async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    const seen = vi.spyOn(api, 'markCollectionSeen')
    store.status = null
    await chooseCollection({ which: 'global' })
    expect(seen).not.toHaveBeenCalled()
  })
})

describe('collection datée et trophées, onglet caché', () => {
  it('un autre mode affiché revient à la collection globale, sans rien lire tant que l’onglet est caché', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const { shown } = tabs()
    await flushPromises()
    await chooseCollection({ which: 'dated' })
    shown.value = false
    await flushPromises()
    store.status!.gameMode = { gameKind: 'expansion', hardcore: false }
    await flushPromises()
    expect(collection.choice).toEqual({ which: 'global' })
    expect(read).toHaveBeenCalledTimes(2)
  })
})

describe('début et suppression de la collection datée', () => {
  it('commence la collection datée, la choisit, puis signale le changement', async () => {
    const start = vi.spyOn(api, 'startDatedCollection').mockResolvedValue({ startedAt: STARTED })
    const status = vi.spyOn(api, 'status').mockResolvedValue({ collectionNovelties: 0 } as Status)
    await startDatedCollection()
    expect(start).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(store.revision).toBe(1)
    expect(status).toHaveBeenCalledOnce()
  })

  it('transmet un refus du début, après avoir relu la collection datée et la collection montrée', async () => {
    const refusal = new ApiError(409, 'DATED_COLLECTION_IN_PROGRESS', 'Déjà en cours')
    vi.spyOn(api, 'startDatedCollection').mockRejectedValue(refusal)
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    await expect(startDatedCollection()).rejects.toBe(refusal)
    expect(collection.dated).toEqual(withDated())
    expect(api.collection).toHaveBeenCalledWith({ which: 'global' })
    expect(collection.choice).toEqual({ which: 'global' })
    expect(store.revision).toBe(0)
  })

  it('supprime la collection datée, revient à la globale, signale le changement, renvoie la réponse', async () => {
    const deleted = { found: 4, setAside: 'C:\\data\\set-aside\\20261221\\dated-collection-ROTW-101500.json' }
    const remove = vi.spyOn(api, 'deleteDatedCollection').mockResolvedValue(deleted)
    const status = vi.spyOn(api, 'status').mockResolvedValue({ collectionNovelties: 0 } as Status)
    collection.choice = { which: 'dated' }
    await expect(deleteDatedCollection()).resolves.toEqual(deleted)
    expect(remove).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'global' })
    expect(store.revision).toBe(1)
    expect(status).toHaveBeenCalledOnce()
  })

  it('transmet un refus de la suppression, après relecture ; la collection datée reste montrée', async () => {
    const refusal = new ApiError(500, 'IO_ERROR', 'Pas mise de côté')
    vi.spyOn(api, 'deleteDatedCollection').mockRejectedValue(refusal)
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    collection.choice = { which: 'dated' }
    await expect(deleteDatedCollection()).rejects.toBe(refusal)
    expect(api.datedCollections).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(store.revision).toBe(0)
  })

  it('suppression refusée car réglage coupé : relue, la collection globale est montrée', async () => {
    const refusal = new ApiError(409, 'DATED_COLLECTIONS_TURNED_OFF', 'Désactivées')
    vi.spyOn(api, 'deleteDatedCollection').mockRejectedValue(refusal)
    vi.mocked(api.datedCollections).mockResolvedValue(overview({ enabled: false }))
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    collection.choice = { which: 'dated' }
    await expect(deleteDatedCollection()).rejects.toBe(refusal)
    expect(collection.choice).toEqual({ which: 'global' })
    expect(api.collection).toHaveBeenCalledWith({ which: 'global' })
  })
})
