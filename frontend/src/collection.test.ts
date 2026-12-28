import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import { api, ApiError, type CollectionRestored, type CollectionView, type DatedCollections, type Status } from './api'
import {
  collection,
  chooseCollection,
  collectionPercent,
  collectionPercentText,
  collectionOptions,
  collectionSummary,
  currentCollectionSummary,
  datedOutcomeSentences,
  deleteDatedCollection,
  followCollection,
  loadCollection,
  markCollectionSeen,
  restoreCollection,
  shownCollectionLabel,
  startDatedCollection,
} from './collection'
import { formatDate } from './i18n'
import { store } from './store'

/** started collection of the mode shown, with `novelties` new finds */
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

/** dated collection and trophies of the mode shown: by default, the setting on, no dated collection nor trophy */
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
/** dated collection in progress since STARTED, and a trophy */
const withDated = (state: DatedCollections['dated']['state'] = 'inProgress') =>
  overview({
    dated: { state, startedAt: STARTED, endedAt: null, found: 4 },
    trophies: [{ startedAt: Date.UTC(2026, 0, 1), endedAt: ENDED, found: 688 }],
  })

/** view that follows the collection */
const Follower = defineComponent({
  setup() {
    followCollection()
    return () => h('div')
  },
})

/** tabs kept alive like those of the application: `shown` shows or hides the view that follows the collection */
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

describe('reading of the collection', { tags: ['unit'] }, () => {
  it('keeps the view read, and tells that a reading is in progress', async () => {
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

  it('keeps the message of a failure, cleared by the next reading that succeeds', async () => {
    vi.spyOn(api, 'collection').mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Unreadable disk'))
    await loadCollection()
    expect(collection.error).toBe('Unreadable disk')
    expect(collection.loading).toBe(false)
    vi.mocked(api.collection).mockResolvedValue(view())
    await loadCollection()
    expect(collection.error).toBeNull()
    expect(collection.view).toEqual(view())
  })
})

describe('restoration of a copy', { tags: ['unit'] }, () => {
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

  it('restores the copy of the given day, then consults the restored collection: its new finds are seen', async () => {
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

  it('passes on the choice of the dated collection', async () => {
    const restore = vi.spyOn(api, 'restoreCollection').mockResolvedValue({ ...restored, dated: 'replaced' })
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    await expect(restoreCollection('20261219-ROTW', 'replace')).resolves.toEqual({ ...restored, dated: 'replaced' })
    expect(restore).toHaveBeenCalledWith('20261219-ROTW', 'replace')
  })

  it('passes on a refusal without reading the view again', async () => {
    const refusal = new ApiError(409, 'BACKUP_RUNNING', 'A backup is running')
    vi.spyOn(api, 'restoreCollection').mockRejectedValue(refusal)
    const read = vi.spyOn(api, 'collection')
    await expect(restoreCollection('20261219-ROTW')).rejects.toBe(refusal)
    expect(read).not.toHaveBeenCalled()
  })
})

describe('new finds seen', { tags: ['unit'] }, () => {
  it('clears the new finds and the counter of the status', async () => {
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    store.status!.collectionNovelties = 3
    await markCollectionSeen()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
  })

  it('without a status read, only clears the new finds', async () => {
    vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    store.status = null
    await expect(markCollectionSeen()).resolves.toBeUndefined()
    expect(store.status).toBeNull()
  })

  it('passes on a refusal, the counter stays', async () => {
    vi.spyOn(api, 'markCollectionSeen').mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Disk full'))
    store.status!.collectionNovelties = 3
    await expect(markCollectionSeen()).rejects.toThrow('Disk full')
    expect(store.status!.collectionNovelties).toBe(3)
  })
})

describe('collection followed by its view', { tags: ['component'] }, () => {
  it('reads the collection when it is shown, without clearing new finds when there are none', async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const seen = vi.spyOn(api, 'markCollectionSeen')
    mount(Follower)
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
    expect(collection.view).toEqual(view())
    expect(seen).not.toHaveBeenCalled()
  })

  it('clears the new finds of a consulted collection, once the view is read with them', async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view(2))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 2 })
    store.status!.collectionNovelties = 2
    mount(Follower)
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
    // the view read keeps the new finds it shows
    expect(collection.view!.novelties).toBe(2)
  })

  it('keeps the counter after a refused clearing, without a message: the next consultation tries again', async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view(2))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Disk full'))
    store.status!.collectionNovelties = 2
    mount(Follower)
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(2)
    expect(store.toasts).toEqual([])
  })

  it('clears nothing after a failed reading, even when the earlier view kept had new finds', async () => {
    collection.view = view(2)
    vi.spyOn(api, 'collection').mockRejectedValue(new ApiError(0, 'OFFLINE', 'offline'))
    const seen = vi.spyOn(api, 'markCollectionSeen')
    mount(Follower)
    await flushPromises()
    expect(seen).not.toHaveBeenCalled()
  })

  it('reads the collection again at each return to the tab, once, and nothing while it is hidden', async () => {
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

  it('reads the collection again when the saves or the mode shown change, and clears the new finds', async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 1 })
    tabs()
    await flushPromises()
    // a scan while the tab is shown: a new find
    read.mockResolvedValue(view(1, 13))
    store.status!.collectionNovelties = 1
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(collection.view!.found).toBe(13)
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
    // another mode shown, without a new find
    read.mockResolvedValue(view())
    store.status!.gameMode = { gameKind: 'expansion', hardcore: true }
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(3)
    expect(seen).toHaveBeenCalledOnce()
  })

  it('reads nothing more once the view is closed', async () => {
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    const w = mount(Follower)
    await flushPromises()
    w.unmount()
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledOnce()
  })
})

describe('percentage found', { tags: ['unit'] }, () => {
  it.each([
    [0, 688, 0],
    [12, 688, 1],
    [344, 688, 50],
    [687, 688, 99],
    [688, 688, 100],
    [0, 0, 0],
  ])('%i of %i: %i%%', (found, total, percent) => {
    expect(collectionPercent(found, total)).toBe(percent)
  })
})

describe('percentage found, written', { tags: ['unit'] }, () => {
  it.each([
    [0, 135, '0%', '0 %'],
    [1, 135, '< 1%', '< 1 %'],
    [2, 212, '< 1%', '< 1 %'],
    [3, 212, '1%', '1 %'],
    [675, 676, '99%', '99 %'],
    [676, 676, '100%', '100 %'],
    [0, 0, '0%', '0 %'],
  ])('%i of %i: %s in English, %s in French', (found, total, en, fr) => {
    expect(collectionPercentText(found, total)).toBe(en)
    store.status = { language: 'fr' } as Status
    expect(collectionPercentText(found, total)).toBe(fr)
  })
})

describe('summary of a collection', { tags: ['unit'] }, () => {
  const started = Date.UTC(2026, 11, 1)

  it('tells the start and the finds', () => {
    expect(collectionSummary(started, 1234)).toBe(`started on ${formatDate(started)}, 1,234 found`)
  })

  it.each([
    [1, 'en', '1 found'],
    [558, 'fr', '558 trouvés'],
    [1, 'fr', '1 trouvé'],
    [0, 'fr', '0 trouvé'],
  ] as const)('agrees the number of finds, %i in %s: %s', (found, language, text) => {
    store.status = { language } as Status
    expect(collectionSummary(started, found)).toMatch(new RegExp(`, ${text}$`))
  })

  it('tells a started current collection by its start and its finds', () => {
    expect(currentCollectionSummary({ state: 'started', startedAt: started, found: 12 })).toBe(
      `started on ${formatDate(started)}, 12 found`,
    )
  })

  it.each([
    ['notStarted', 'not started'],
    ['unreadable', 'cannot be read'],
  ] as const)('tells the current collection %s', (state, text) => {
    expect(currentCollectionSummary({ state, startedAt: null, found: null })).toBe(text)
  })

  it('accepts the view of the Collection tab', () => {
    expect(currentCollectionSummary(view(0, 7))).toBe(`started on ${formatDate(view().startedAt!)}, 7 found`)
  })
})

describe('outcome of the dated collection brought by a restoration or an import', { tags: ['unit'] }, () => {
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

  it('tells that the dated collection in progress is set aside', () => {
    expect(datedOutcomeSentences('replaced', 'C:\\data\\set-aside\\d.json', false)).toEqual([
      'The dated collection in progress is replaced.',
      'It was set aside in C:\\data\\set-aside\\d.json.',
    ])
  })

  it('tells that the dated collection in progress was already won, and ended', () => {
    expect(datedOutcomeSentences('none', 'C:\\data\\set-aside\\d.json', true)).toEqual([
      'The dated collection in progress was already won: a trophy has its start date. It is ended.',
      'It was set aside in C:\\data\\set-aside\\d.json.',
    ])
  })
})

describe('dated collection and trophies', () => {
  it('reads the dated collection and the trophies at each consultation, then the global collection', {
    tags: ['component'],
  }, async () => {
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

  it('shows nothing of a dated collection whose reading is refused, and keeps the global one', {
    tags: ['component'],
  }, async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    vi.mocked(api.datedCollections).mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Unreadable disk'))
    collection.dated = withDated()
    mount(Follower)
    await flushPromises()
    expect(collection.dated).toBeNull()
    expect(collection.view).toEqual(view())
    expect(collection.error).toBeNull()
  })

  it.each([
    ['the dated collection', { which: 'dated' }],
    ['a trophy', { which: 'trophy', started: Date.UTC(2026, 0, 1) }],
  ] as const)('reads and shows %s when it is chosen', { tags: ['unit'] }, async (_name, choice) => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection(choice)
    expect(collection.choice).toEqual(choice)
    expect(read).toHaveBeenCalledWith(choice)
  })

  it.each([
    ['paused', 'paused'],
    ['complete', 'complete'],
  ] as const)('also shows a %s dated collection', { tags: ['unit'] }, async (_name, state) => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated(state))
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection({ which: 'dated' })
    expect(read).toHaveBeenCalledWith({ which: 'dated' })
  })

  it.each([
    ['the unreadable dated collection', withDated('unreadable'), { which: 'dated' }],
    ['the missing dated collection', overview(), { which: 'dated' }],
    ['a missing trophy', withDated(), { which: 'trophy', started: 1 }],
    ['the dated collection, setting off', overview({ enabled: false, dated: withDated().dated }), { which: 'dated' }],
    [
      'a trophy, setting off',
      overview({ enabled: false, trophies: withDated().trophies }),
      { which: 'trophy', started: Date.UTC(2026, 0, 1) },
    ],
  ] as const)('does not show %s: back to the global collection', { tags: ['unit'] }, async (_name, dated, choice) => {
    vi.mocked(api.datedCollections).mockResolvedValue(dated)
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection(choice)
    expect(collection.choice).toEqual({ which: 'global' })
    expect(read).toHaveBeenCalledOnce()
    expect(read).toHaveBeenCalledWith({ which: 'global' })
  })

  it('shows neither the dated collection nor a trophy when they are not read', { tags: ['unit'] }, async () => {
    vi.mocked(api.datedCollections).mockRejectedValue(new ApiError(0, 'OFFLINE', 'offline'))
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    await chooseCollection({ which: 'dated' })
    expect(read).toHaveBeenCalledWith({ which: 'global' })
  })

  it.each(['DATED_COLLECTIONS_TURNED_OFF', 'DATED_COLLECTION_NOT_FOUND', 'TROPHY_NOT_FOUND'])(
    'reads the dated collection again and goes back to the global one after a refused reading (%s)', { tags: ['unit'] },
    async (code) => {
      vi.mocked(api.datedCollections).mockResolvedValue(withDated())
      const read = vi
        .spyOn(api, 'collection')
        .mockRejectedValueOnce(new ApiError(404, code, 'Gone'))
        .mockResolvedValue(view())
      await chooseCollection({ which: 'dated' })
      expect(collection.choice).toEqual({ which: 'global' })
      expect(api.datedCollections).toHaveBeenCalledTimes(2)
      expect(read.mock.calls).toEqual([[{ which: 'dated' }], [{ which: 'global' }]])
      expect(collection.view).toEqual(view())
      expect(collection.error).toBeNull()
    },
  )

  it('keeps the chosen collection and shows the message after another refused reading', {
    tags: ['unit'],
  }, async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockRejectedValue(new ApiError(409, 'TROPHIES_UNREADABLE', 'Unreadable trophies'))
    await chooseCollection({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(collection.choice).toEqual({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(collection.error).toBe('Unreadable trophies')
  })

  it('does not read a refused global collection in a loop', { tags: ['unit'] }, async () => {
    const read = vi.spyOn(api, 'collection').mockRejectedValue(new ApiError(409, 'DATED_COLLECTION_NOT_FOUND', 'x'))
    await chooseCollection({ which: 'global' })
    expect(read).toHaveBeenCalledOnce()
    expect(collection.error).toBe('x')
  })

  it('clears the new finds when the dated collection is consulted; a trophy writes nothing', {
    tags: ['unit'],
  }, async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view(2))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 2 })
    await chooseCollection({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(seen).not.toHaveBeenCalled()
    await chooseCollection({ which: 'dated' })
    expect(seen).toHaveBeenCalledOnce()
  })

  it('goes back to the global collection for another mode', { tags: ['component'] }, async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view())
    tabs()
    await flushPromises()
    await chooseCollection({ which: 'dated' })
    store.status!.gameMode = { gameKind: 'expansion', hardcore: false }
    await flushPromises()
    expect(collection.choice).toEqual({ which: 'global' })
    expect(read).toHaveBeenLastCalledWith({ which: 'global' })
    // a change of the saves keeps the chosen collection
    await chooseCollection({ which: 'dated' })
    store.revision++
    await flushPromises()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(read).toHaveBeenLastCalledWith({ which: 'dated' })
  })
})

describe('new finds of the dated collection', () => {
  it('clears those that the status counts, even when the global collection shown has none', {
    tags: ['component'],
  }, async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    store.status!.collectionNovelties = 3
    mount(Follower)
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(store.status!.collectionNovelties).toBe(0)
  })

  it('never clears those of the status when a trophy is shown', { tags: ['unit'] }, async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    const seen = vi.spyOn(api, 'markCollectionSeen')
    store.status!.collectionNovelties = 3
    await chooseCollection({ which: 'trophy', started: Date.UTC(2026, 0, 1) })
    expect(seen).not.toHaveBeenCalled()
  })

  it('only counts those of the view without a status read', { tags: ['unit'] }, async () => {
    vi.spyOn(api, 'collection').mockResolvedValue(view(0))
    const seen = vi.spyOn(api, 'markCollectionSeen')
    store.status = null
    await chooseCollection({ which: 'global' })
    expect(seen).not.toHaveBeenCalled()
  })
})

describe('label of the collection shown', { tags: ['unit'] }, () => {
  it('is the one of its line in the list', () => {
    collection.dated = withDated('paused')
    expect(shownCollectionLabel()).toBe('Global collection')
    collection.choice = { which: 'dated' }
    expect(shownCollectionLabel()).toBe(`Dated collection, since ${formatDate(STARTED)} (paused)`)
    collection.choice = { which: 'trophy', started: Date.UTC(2026, 0, 1) }
    expect(shownCollectionLabel()).toBe(collectionOptions()[2].label)
    expect(shownCollectionLabel()).toContain('Trophy: ')
  })

  it('stays the one of the global collection until the dated collection just started is read', () => {
    collection.dated = overview()
    collection.choice = { which: 'dated' }
    expect(shownCollectionLabel()).toBe('Global collection')
  })

  it('is the one of the global collection when the dated collection is not read or turned off', () => {
    expect(shownCollectionLabel()).toBe('Global collection')
    collection.dated = overview({ ...withDated(), enabled: false })
    expect(collectionOptions().map((o) => o.label)).toEqual(['Global collection'])
  })
})

describe('dated collection and trophies, tab hidden', { tags: ['component'] }, () => {
  it('goes back to the global collection for another mode, without reading as long as the tab is hidden', async () => {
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

describe('start and deletion of the dated collection', { tags: ['unit'] }, () => {
  it('starts the dated collection, chooses it, then signals the change', async () => {
    const start = vi.spyOn(api, 'startDatedCollection').mockResolvedValue({ startedAt: STARTED })
    const status = vi.spyOn(api, 'status').mockResolvedValue({ collectionNovelties: 0 } as Status)
    await startDatedCollection()
    expect(start).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(store.revision).toBe(1)
    expect(status).toHaveBeenCalledOnce()
  })

  it('passes on a refused start, after reading the dated collection and the collection shown again', async () => {
    const refusal = new ApiError(409, 'DATED_COLLECTION_IN_PROGRESS', 'Already in progress')
    vi.spyOn(api, 'startDatedCollection').mockRejectedValue(refusal)
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    await expect(startDatedCollection()).rejects.toBe(refusal)
    expect(collection.dated).toEqual(withDated())
    expect(api.collection).toHaveBeenCalledWith({ which: 'global' })
    expect(collection.choice).toEqual({ which: 'global' })
    expect(store.revision).toBe(0)
  })

  it('deletes the dated collection, goes back to the global one, signals the change, returns the answer', async () => {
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

  it('passes on a refused deletion, after a new reading; the dated collection stays shown', async () => {
    const refusal = new ApiError(500, 'IO_ERROR', 'Not set aside')
    vi.spyOn(api, 'deleteDatedCollection').mockRejectedValue(refusal)
    vi.mocked(api.datedCollections).mockResolvedValue(withDated())
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    collection.choice = { which: 'dated' }
    await expect(deleteDatedCollection()).rejects.toBe(refusal)
    expect(api.datedCollections).toHaveBeenCalledOnce()
    expect(collection.choice).toEqual({ which: 'dated' })
    expect(store.revision).toBe(0)
  })

  it('shows the global collection when a deletion is refused because the setting is off', async () => {
    const refusal = new ApiError(409, 'DATED_COLLECTIONS_TURNED_OFF', 'Turned off')
    vi.spyOn(api, 'deleteDatedCollection').mockRejectedValue(refusal)
    vi.mocked(api.datedCollections).mockResolvedValue(overview({ enabled: false }))
    vi.spyOn(api, 'collection').mockResolvedValue(view())
    collection.choice = { which: 'dated' }
    await expect(deleteDatedCollection()).rejects.toBe(refusal)
    expect(collection.choice).toEqual({ which: 'global' })
    expect(api.collection).toHaveBeenCalledWith({ which: 'global' })
  })
})
