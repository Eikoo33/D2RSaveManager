import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CollectionGroup,
  type CollectionView as View,
  type DatedCollections,
  type Status,
} from '../api'
import { collection } from '../collection'
import { dialog } from '../dialogs'
import { store } from '../store'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import CollectionSelector from './CollectionSelector.vue'
import CollectionView from './CollectionView.vue'
import CollectionWall from './CollectionWall.vue'

/** category of the wall, without a subgroup nor an entry */
const category = (key: string, label: string, total: number, found = 0): CollectionGroup => ({
  key,
  label,
  found,
  total,
  groups: [],
  entries: [],
})

/** collection of the mode shown, in the given state */
function view(over: Partial<View> = {}): View {
  return {
    gameMode: { gameKind: 'rotw', hardcore: false },
    state: 'notStarted',
    startedAt: null,
    found: 0,
    total: 688,
    novelties: 0,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: [
      category('uniques', 'Uniques', 421),
      category('setItems', 'Set items', 159),
      category('runes', 'Runes', 33),
      category('runewords', 'Runewords', 75),
    ],
    lastFinds: [],
    progress: [],
    ...over,
  }
}

/** dated collection and trophies of the mode shown: by default, the setting on, no dated collection nor trophy */
const overview = (over: Partial<DatedCollections> = {}): DatedCollections => ({
  enabled: true,
  total: 688,
  dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
  trophies: [],
  trophiesReadable: true,
  ...over,
})

/** view mounted on the collection read `v` */
async function open(v: View) {
  vi.spyOn(api, 'collection').mockResolvedValue(v)
  const w = mount(CollectionView)
  await flushPromises()
  return w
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
  // setting of the dated collections turned off: nothing of them is shown
  vi.spyOn(api, 'datedCollections').mockResolvedValue(overview({ enabled: false }))
})

describe('page of the Collection tab', () => {
  it('shows the title of the tab and what the collection shows', async () => {
    const w = await open(view())
    expect(w.get('h2').text()).toBe('Collection')
    expect(w.get('.intro').text()).toBe(
      'The collection shows the uniques, set items, runes and runewords found and missing.',
    )
  })

  it('shows them in the language of the interface', async () => {
    store.status!.language = 'fr'
    const w = await open(view())
    expect(w.get('h2').text()).toBe('Collection')
    expect(w.get('.intro').text()).toBe(
      'La collection montre les uniques, les objets de set, les runes et les mots runiques trouvés et manquants.',
    )
  })

  it('tells that it loads as long as the collection is not read', async () => {
    vi.spyOn(api, 'collection').mockReturnValue(new Promise(() => {}))
    const w = mount(CollectionView)
    await flushPromises()
    expect(w.get('.loading').text()).toBe('Loading…')
    expect(w.find('.state').exists()).toBe(false)
  })

  it('not started: tells that it will start by itself, then what there is to find, without a start button', async () => {
    const w = await open(view())
    expect(w.get('.state').text()).toBe(
      'No save of this game mode has been found yet. The collection will start by itself at the first scan that finds one.',
    )
    expect(w.findAll('button').map((b) => b.text())).toEqual(['Restore a backup…'])
    expect(w.findAll('.to-find li').map((li) => li.text())).toEqual([
      'Uniques: 421 to find',
      'Set items: 159 to find',
      'Runes: 33 to find',
      'Runewords: 75 to find',
    ])
    expect(w.find('.found').exists()).toBe(false)
    expect(w.find('.loading').exists()).toBe(false)
  })

  it('writes the numbers in the format of the language in French', async () => {
    store.status!.language = 'fr'
    const w = await open(view({ categories: [category('uniques', 'Uniques', 1421)] }))
    expect(w.get('.state').text()).toBe(
      "Aucune sauvegarde de ce mode de jeu n'a encore été trouvée. La collection démarrera toute seule au premier scan qui en trouve une.",
    )
    expect(w.get('.to-find li').text()).toBe('Uniques : 1\u202f421 à trouver')
  })

  it('started: what is found out of the total, and its percentage rounded down', async () => {
    const w = await open(view({ state: 'started', startedAt: Date.UTC(2026, 11, 1), found: 687 }))
    expect(w.get('.found').text()).toBe('687 / 688 found (99%)')
    expect(w.find('.state').exists()).toBe(false)
    expect(w.find('.to-find').exists()).toBe(false)
  })

  it('started: its statistics, last finds and progress included', async () => {
    const w = await open(
      view({
        state: 'started',
        found: 1,
        lastFinds: [{ key: 'rune:r01', name: 'El Rune', foundAt: 1, origin: 'scan', source: null }],
        progress: [{ date: '2026-12-01', found: 1 }],
      }),
    )
    expect(w.get('.last-finds .name').text()).toBe('El Rune')
    expect(w.get('.progress svg').attributes('aria-label')).toBe('On 12/01/2026: 1 / 688 found')
  })

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    const w = await open(view({ state: 'started', found: 1000, total: 1000 }))
    expect(w.get('.found').text()).toBe('1\u202f000 / 1\u202f000 trouvés (100 %)')
  })

  it('unreadable: tells it as an error', async () => {
    const w = await open(view({ state: 'unreadable', total: 0, categories: [] }))
    const error = w.get('.error-text')
    expect(error.text()).toBe('The collection of this game mode cannot be read.')
    expect(w.find('.found').exists()).toBe(false)
    expect(w.find('.to-find').exists()).toBe(false)
  })

  it('failed reading: the message of the error, in place of the collection read before', async () => {
    vi.spyOn(api, 'collection')
      .mockResolvedValueOnce(view({ state: 'started', found: 3 }))
      .mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'Backend unreachable: is it running?'))
    const w = mount(CollectionView)
    await flushPromises()
    expect(w.find('.found').exists()).toBe(true)
    store.revision++
    await flushPromises()
    expect(w.get('.error-text').text()).toBe('Backend unreachable: is it running?')
    expect(w.find('.found').exists()).toBe(false)
  })
})

describe('restoration of a backup from the Collection tab', () => {
  const restoreButton = (w: Awaited<ReturnType<typeof open>>) => w.find('button.restore-copy')

  it.each([
    ['not started', view()],
    ['started', view({ state: 'started', startedAt: Date.UTC(2026, 11, 1), found: 3 })],
    ['unreadable', view({ state: 'unreadable', total: 0, categories: [] })],
  ])('opens the window of the backups on the collection read (%s)', async (_name, v) => {
    vi.spyOn(api, 'collectionCopies').mockResolvedValue([])
    const w = await open(v)
    const button = restoreButton(w)
    expect(button.text()).toBe('Restore a backup…')
    expect(button.classes()).toContain('small')
    expect(w.findComponent(CollectionRestoreDialog).exists()).toBe(false)
    await button.trigger('click')
    expect(w.getComponent(CollectionRestoreDialog).props('current')).toEqual(v)
    w.getComponent(CollectionRestoreDialog).vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(CollectionRestoreDialog).exists()).toBe(false)
  })

  it('has no button as long as the collection is not read, nor when its reading fails', async () => {
    vi.spyOn(api, 'collection')
      .mockReturnValueOnce(new Promise(() => {}))
      .mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'Backend unreachable: is it running?'))
    const w = mount(CollectionView)
    await flushPromises()
    expect(restoreButton(w).exists()).toBe(false)
    collection.view = view()
    collection.error = 'Backend unreachable: is it running?'
    await flushPromises()
    expect(restoreButton(w).exists()).toBe(false)
  })

  it('follows the language of the interface', async () => {
    store.status!.language = 'fr'
    const w = await open(view())
    expect(restoreButton(w).text()).toBe('Restaurer un backup…')
  })
})

describe('wall in the Collection tab', () => {
  it('shows the wall of the started collection, on the view read', async () => {
    const v = view({ state: 'started', found: 3 })
    const w = await open(v)
    expect(w.getComponent(CollectionWall).props('view')).toEqual(v)
  })

  it('shows no wall before the start', async () => {
    const w = await open(view())
    expect(w.findComponent(CollectionWall).exists()).toBe(false)
  })
})

describe('dated collection and trophies in the Collection tab', () => {
  const STARTED = Date.UTC(2026, 11, 1)
  const TROPHY = { startedAt: Date.UTC(2026, 0, 1), endedAt: Date.UTC(2026, 0, 9), found: 688 }
  const withDated = overview({
    dated: { state: 'inProgress', startedAt: STARTED, endedAt: null, found: 3 },
    trophies: [TROPHY],
  })

  it('shows the selector under the header, on the dated collection read', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated)
    const w = await open(view({ state: 'started', found: 3 }))
    expect(w.findComponent(CollectionSelector).exists()).toBe(true)
    expect(w.findAll('select option').map((o) => o.attributes('value'))).toEqual([
      'global',
      'dated',
      `trophy:${TROPHY.startedAt}`,
    ])
  })

  it('shows the dated collection and a trophy with the same wall, without a restore button', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated)
    const global = view({ state: 'started', found: 3 })
    const dated = view({ state: 'started', startedAt: STARTED, found: 1 })
    const read = vi.spyOn(api, 'collection').mockResolvedValue(global)
    const w = mount(CollectionView)
    await flushPromises()
    expect(w.find('button.restore-copy').exists()).toBe(true)
    read.mockResolvedValue(dated)
    await w.get('select').setValue('dated')
    await flushPromises()
    expect(w.getComponent(CollectionWall).props('view')).toEqual(dated)
    expect(w.get('.found').text()).toBe('1 / 688 found (< 1%)')
    expect(w.find('button.restore-copy').exists()).toBe(false)
    await w.get('select').setValue(`trophy:${TROPHY.startedAt}`)
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'trophy', started: TROPHY.startedAt })
    expect(w.find('button.restore-copy').exists()).toBe(false)
    await w.get('select').setValue('global')
    await flushPromises()
    expect(w.find('button.restore-copy').exists()).toBe(true)
  })

  it('shows a dated collection as soon as it is started; the badge of the new finds is read again', async () => {
    const dated = vi.mocked(api.datedCollections).mockResolvedValue(overview())
    const read = vi.spyOn(api, 'collection').mockResolvedValue(view({ state: 'started', found: 3 }))
    vi.spyOn(api, 'startDatedCollection').mockResolvedValue({ startedAt: STARTED })
    const status = vi.spyOn(api, 'status').mockResolvedValue(store.status!)
    const w = mount(CollectionView, { attachTo: document.body })
    await flushPromises()
    dated.mockResolvedValue(overview({ dated: { state: 'inProgress', startedAt: STARTED, endedAt: null, found: 0 } }))
    await w.get('button.start').trigger('click')
    dialog.current!.resolve('ok')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith({ which: 'dated' })
    expect(status).toHaveBeenCalledOnce()
    expect((w.get('select').element as HTMLSelectElement).value).toBe('dated')
    expect(w.find('button.start').exists()).toBe(false)
    expect(w.get('button.delete').text()).toBe('Delete the dated collection')
  })
})
