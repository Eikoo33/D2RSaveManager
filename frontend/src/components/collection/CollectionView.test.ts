/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CollectionEntry,
  type CollectionGroup,
  type CollectionView as View,
  type DatedCollections,
  type Status,
} from '../../api'
import { collection } from '../../collection'
import { dialog } from '../../dialogs'
import { store } from '../../store'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import CollectionSelector from './CollectionSelector.vue'
import CollectionStats from './CollectionStats.vue'
import CollectionSummary from './CollectionSummary.vue'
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
  /** titles of the three windows */
  const titles = (w: Awaited<ReturnType<typeof open>>) => w.findAll('h2').map((h) => h.text())

  it('is three windows: the collections, the collection shown and its statistics', async () => {
    const w = await open(view({ state: 'started', found: 3 }))
    expect(titles(w)).toEqual(['Collections', 'Global collection', 'Statistics'])
    expect(w.get('.collections').findComponent(CollectionSelector).exists()).toBe(true)
    expect(w.get('.collections').findComponent(CollectionSummary).exists()).toBe(true)
    expect(w.get('.wall-window').findComponent(CollectionWall).exists()).toBe(true)
    expect(w.get('.statistics').findComponent(CollectionStats).exists()).toBe(true)
    expect(w.text()).not.toContain('The collection shows the uniques')
  })

  it('names its windows in the language of the interface', async () => {
    store.status!.language = 'fr'
    expect(titles(await open(view()))).toEqual(['Collections', 'Collection globale', 'Statistiques'])
  })

  it.each([
    ['not started', view(), '.state'],
    ['unreadable', view({ state: 'unreadable', total: 0, categories: [] }), '.error-text'],
  ])('keeps its windows without a collection (%s), the message in the middle one', async (_name, v, message) => {
    const w = await open(v)
    expect(titles(w)).toEqual(['Collections', 'Global collection', 'Statistics'])
    expect(w.get('.wall-window').find(message).exists()).toBe(true)
    expect(w.get('.collections').findComponent(CollectionSelector).exists()).toBe(true)
    expect(w.findComponent(CollectionSummary).exists()).toBe(false)
    expect(w.findComponent(CollectionStats).exists()).toBe(false)
  })

  it('tells that it loads as long as the collection is not read', async () => {
    vi.spyOn(api, 'collection').mockReturnValue(new Promise(() => {}))
    const w = mount(CollectionView)
    await flushPromises()
    expect(w.get('.wall-window .loading').text()).toBe('Loading…')
    expect(w.find('.state').exists()).toBe(false)
  })

  it('not started: tells that it will start by itself, then what there is to find, without a start button', async () => {
    const w = await open(view())
    expect(w.get('.state').text()).toBe(
      'No save of this game mode has been found yet. The collection will start by itself at the first scan that finds one.',
    )
    expect(w.find('button.start').exists()).toBe(false)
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

  it('keeps the wall, the summary, the statistics and the open card while a scan has the collection read again', async () => {
    const entry = (key: string, name: string): CollectionEntry => ({
      key,
      name,
      code: 'uap',
      category: 'helm',
      uniqueId: 1,
      setItemId: null,
      runes: [],
      state: 'owned',
      find: { foundAt: Date.UTC(2026, 11, 2), origin: 'scan', source: null, novelty: false },
      copies: [],
    })
    const read = (found: number, ...entries: CollectionEntry[]) =>
      view({ state: 'started', found, categories: [{ ...category('uniques', 'Uniques', 421, found), entries }] })
    const shako = entry('unique:1', 'Harlequin Crest')
    const w = mount(CollectionView, { attachTo: document.body })
    vi.spyOn(api, 'collection').mockResolvedValue(read(1, shako))
    await flushPromises()
    await w.get('button.tile').trigger('click')
    expect(w.get('.entry-detail').text()).toContain('Harlequin Crest')
    const page = w.get('.collection-view').html()
    const kept = () =>
      ['.collections', '.collection-summary', '.wall > .body', 'button.tile', '.entry-detail', '.collection-stats'].map(
        (part) => w.get(part).element,
      )
    const before = kept()

    let answer!: (v: View) => void
    vi.spyOn(api, 'collection').mockReturnValue(new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    expect(w.get('.collection-view').html()).toBe(page)
    answer(read(2, shako, entry('unique:2', 'Tyrael')))
    await flushPromises()
    expect(w.get('.found').text()).toContain('2 / 688')
    expect(w.findAll('button.tile')).toHaveLength(2)
    expect(kept().every((el, i) => el === before[i])).toBe(true)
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
    expect(w.get('.wall-window .error-text').text()).toBe('Backend unreachable: is it running?')
    expect(w.find('.found').exists()).toBe(false)
    expect(w.findComponent(CollectionStats).exists()).toBe(false)
  })
})

describe('restoration of a backup from the Collection tab', () => {
  const restoreButton = (w: Awaited<ReturnType<typeof open>>) => w.get('button.restore')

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

describe('ways from the side windows to the wall', () => {
  /** real click of the pointer: the press, then the click, seen by the page */
  async function click(el: Element) {
    el.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    ;(el as HTMLElement).focus()
    el.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
  }
  const rune = {
    key: 'rune:r01',
    name: 'El Rune',
    code: 'r01',
    category: 'rune',
    uniqueId: null,
    setItemId: null,
    runes: [],
    state: 'owned' as const,
    find: { foundAt: 1, origin: 'scan' as const, source: null, novelty: false },
    copies: [],
  }
  const withRune = view({
    state: 'started',
    found: 1,
    categories: [{ ...category('runes', 'Runes', 33, 1), entries: [rune] }],
    lastFinds: [{ key: 'rune:r01', name: 'El Rune', foundAt: 1, origin: 'scan', source: null }],
  })

  async function openAttached() {
    vi.spyOn(api, 'collection').mockResolvedValue(withRune)
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const w = mount(CollectionView, { attachTo: document.body })
    await flushPromises()
    return w
  }

  it('opens on the wall the card of a last find that is clicked, and leaves it open', async () => {
    const w = await openAttached()
    await click(w.get('.last-finds .name').element)
    expect(w.get('.wall-window .entry-detail h3').text()).toBe('El Rune')
    // a second click keeps it
    await click(w.get('.last-finds .name').element)
    expect(w.findAll('.entry-detail')).toHaveLength(1)
  })

  it('goes to the section of a category that is clicked', async () => {
    const w = await openAttached()
    await click(w.get('.categories .link').element)
    expect(document.activeElement).toBe(w.get('.wall-window .group-head button').element)
  })
})

describe('dated collection and trophies in the Collection tab', () => {
  const STARTED = Date.UTC(2026, 11, 1)
  const TROPHY = { startedAt: Date.UTC(2026, 0, 1), endedAt: Date.UTC(2026, 0, 9), found: 688 }
  const withDated = overview({
    dated: { state: 'inProgress', startedAt: STARTED, endedAt: null, found: 3 },
    trophies: [TROPHY],
  })

  it('shows the list of the collections, on the dated collection read', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated)
    const w = await open(view({ state: 'started', found: 3 }))
    expect(w.getComponent(CollectionSelector).findAll('.choice')).toHaveLength(3)
  })

  it('shows the dated collection and a trophy with the same wall, and restores from the global one only', async () => {
    vi.mocked(api.datedCollections).mockResolvedValue(withDated)
    const global = view({ state: 'started', found: 3 })
    const dated = view({ state: 'started', startedAt: STARTED, found: 1 })
    const read = vi.spyOn(api, 'collection').mockResolvedValue(global)
    const w = mount(CollectionView)
    await flushPromises()
    const choose = async (line: number) => {
      await w.findAll('.choice')[line].trigger('click')
      await flushPromises()
    }
    const restorable = () => w.get('button.restore').attributes('disabled') === undefined
    expect(restorable()).toBe(true)
    read.mockResolvedValue(dated)
    await choose(1)
    expect(w.getComponent(CollectionWall).props('view')).toEqual(dated)
    expect(w.get('.found').text()).toBe('1 / 688 found (< 1%)')
    expect(restorable()).toBe(false)
    await choose(2)
    expect(read).toHaveBeenLastCalledWith({ which: 'trophy', started: TROPHY.startedAt })
    expect(restorable()).toBe(false)
    await choose(0)
    expect(restorable()).toBe(true)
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
    expect(w.get('.choices [aria-current]').text()).toContain('Dated collection, since ')
    expect(w.get('.wall-window h2').text()).toContain('Dated collection, since ')
    expect(w.find('button.start').exists()).toBe(false)
    expect(w.get('button.delete').text()).toBe('Delete the dated collection')
  })
})
