import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { CollectionEntry, CollectionGroup, CollectionView, EntryState, Status } from '../api'
import { store } from '../store'
import CollectionEntryDetail from './CollectionEntryDetail.vue'
import CollectionWall from './CollectionWall.vue'

/** entry of the wall in the given state */
function entry(key: string, state: EntryState): CollectionEntry {
  return {
    key,
    name: `Name ${key}`,
    code: 'cap',
    category: 'helm',
    uniqueId: null,
    setItemId: null,
    runes: [],
    state,
    find: state === 'missing' ? null : { foundAt: 1, origin: 'scan', source: null, novelty: false },
    copies: [],
  }
}

const group = (
  key: string,
  label: string,
  found: number,
  total: number,
  entries: CollectionEntry[],
  groups: CollectionGroup[] = [],
): CollectionGroup => ({ key, label, found, total, groups, entries })

/** the wall: the uniques on three levels, then the runes without a subgroup */
function view(categories?: CollectionGroup[]): CollectionView {
  return {
    gameMode: { gameKind: 'rotw', hardcore: false },
    state: 'started',
    startedAt: 1,
    found: 2,
    total: 4,
    novelties: 0,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: categories ?? [
      group('uniques', 'Uniques', 2, 3, [], [
        group('weapons', 'Weapons', 1, 2, [], [
          group('normal', 'Normal', 1, 2, [entry('unique:1', 'missing'), entry('unique:2', 'owned')]),
        ]),
        group('armour', 'Defensive equipment', 1, 1, [], [
          group('helm', 'Helms', 1, 1, [entry('unique:3', 'notOwned')]),
        ]),
      ]),
      group('runes', 'Runes', 0, 1, [entry('rune:r01', 'missing')]),
    ],
    lastFinds: [],
    progress: [],
  }
}

const mountWall = (v = view()) => mount(CollectionWall, { props: { view: v }, attachTo: document.body })

/** titles of the groups shown, each with its heading level */
const heads = (w: ReturnType<typeof mountWall>) =>
  w.findAll('.group-head').map((h) => `${h.element.tagName} ${h.get('.label').text()} ${h.get('.count').text()}`)

/** names of the tiles shown */
const tiles = (w: ReturnType<typeof mountWall>) => w.findAll('.tile').map((t) => t.attributes('aria-label'))

/** button of the filter with this label, its count left out */
const filterButton = (w: ReturnType<typeof mountWall>, label: string) =>
  w.findAll('.filter button').find((b) => b.text().replace(/ \d+$/, '') === label)!

/** found tile of this key */
const tile = (w: ReturnType<typeof mountWall>, key: string) => w.get(`button.tile[aria-label^="Name ${key} "]`)

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.navigate = null
  localStorage.clear()
})

describe('wall of the collection', () => {
  it('shows the tree received at any depth, each group with its numbers and its percentage', () => {
    const w = mountWall()
    expect(heads(w)).toEqual([
      'H3 Uniques 2 / 3 (66%)',
      'H4 Weapons 1 / 2 (50%)',
      'H5 Normal 1 / 2 (50%)',
      'H4 Defensive equipment 1 / 1 (100%)',
      'H5 Helms 1 / 1 (100%)',
      'H3 Runes 0 / 1 (0%)',
    ])
    expect(w.get('.fold').attributes('title')).toBe('2 / 3 found (66%)')
    expect(tiles(w)).toEqual([
      'Name unique:1 (missing)',
      'Name unique:2 (found)',
      'Name unique:3 (found, no longer owned)',
      'Name rune:r01 (missing)',
    ])
  })

  it('indents each depth by one step up to the fourth, then keeps the same indent', () => {
    const w = mountWall(
      view([
        group('uniques', 'Uniques', 1, 1, [], [
          group('weapons', 'Weapons', 1, 1, [], [
            group('axes', 'Axes', 1, 1, [], [
              group('elite', 'Elite', 1, 1, [], [group('deeper', 'Deeper', 1, 1, [entry('unique:1', 'owned')])]),
            ]),
          ]),
        ]),
      ]),
    )
    expect(w.findAll('.group').map((g) => `${g.get('.label').text()} ${g.classes().join(' ')}`)).toEqual([
      'Uniques group depth-0',
      'Weapons group depth-1',
      'Axes group depth-2',
      'Elite group depth-3',
      'Deeper group depth-3',
    ])
  })

  it('filters the entries, hides the empty groups and counts in the titles what the filter shows', async () => {
    const w = mountWall()
    expect(filterButton(w, 'All').attributes('aria-pressed')).toBe('true')
    await filterButton(w, 'Missing').trigger('click')
    expect(filterButton(w, 'Missing').attributes('aria-pressed')).toBe('true')
    expect(filterButton(w, 'All').attributes('aria-pressed')).toBe('false')
    expect(tiles(w)).toEqual(['Name unique:1 (missing)', 'Name rune:r01 (missing)'])
    expect(heads(w)).toEqual([
      'H3 Uniques 1 / 3 (33%)',
      'H4 Weapons 1 / 2 (50%)',
      'H5 Normal 1 / 2 (50%)',
      'H3 Runes 1 / 1 (100%)',
    ])
    expect(w.get('.fold').attributes('title')).toBe('1 / 3 missing (33%)')
    await filterButton(w, 'Found').trigger('click')
    expect(tiles(w)).toEqual(['Name unique:2 (found)', 'Name unique:3 (found, no longer owned)'])
    expect(heads(w)[0]).toBe('H3 Uniques 2 / 3 (66%)')
    expect(w.get('.fold').attributes('title')).toBe('2 / 3 found (66%)')
    await filterButton(w, 'No longer owned').trigger('click')
    expect(tiles(w)).toEqual(['Name unique:3 (found, no longer owned)'])
    expect(heads(w)).toEqual(['H3 Uniques 1 / 3 (33%)', 'H4 Defensive equipment 1 / 1 (100%)', 'H5 Helms 1 / 1 (100%)'])
    expect(w.get('.fold').attributes('title')).toBe('1 / 3 no longer owned (33%)')
    expect(w.find('.empty').exists()).toBe(false)
    await filterButton(w, 'All').trigger('click')
    expect(tiles(w)).toHaveLength(4)
  })

  it('counts what each filter shows, the same numbers whatever the filter and the folded groups', async () => {
    const w = mountWall()
    const counts = () => w.findAll('.filter button').map((b) => b.text())
    const all = ['All 4', 'Missing 2', 'Found 2', 'No longer owned 1']
    expect(counts()).toEqual(all)
    await filterButton(w, 'Missing').trigger('click')
    await w.get('.fold-all button:last-child').trigger('click')
    expect(counts()).toEqual(all)
  })

  it('says that no entry matches the filter', async () => {
    const w = mountWall(view([group('runes', 'Runes', 0, 1, [entry('rune:r01', 'missing')])]))
    await filterButton(w, 'No longer owned').trigger('click')
    expect(w.get('.empty').text()).toBe('No entry matches this filter.')
    expect(w.findAll('.group-head')).toHaveLength(0)
  })

  it('folds a group and its subgroups, and remembers it', async () => {
    const w = mountWall()
    const fold = w.findAll('.group-head button')[1]
    expect(fold.attributes('aria-expanded')).toBe('true')
    await fold.trigger('click')
    expect(w.findAll('.group-head button')[1].attributes('aria-expanded')).toBe('false')
    expect(heads(w).map((h) => h.split(' ')[1])).toEqual(['Uniques', 'Weapons', 'Defensive', 'Helms', 'Runes'])
    expect(tiles(w)).not.toContain('Name unique:2 (found)')
    w.unmount()
    const again = mountWall()
    expect(heads(again)).toHaveLength(5)
    await again.findAll('.group-head button')[1].trigger('click')
    expect(heads(again)).toHaveLength(6)
  })

  it('folds the whole tree received, whatever the filter, then unfolds it, and remembers it', async () => {
    const w = mountWall()
    const expandAll = () => w.get('.fold-all button:first-child')
    const collapseAll = () => w.get('.fold-all button:last-child')
    // icons alone: the label is in the tooltip and in the accessible name
    for (const [b, label] of [
      [expandAll(), 'Expand all'],
      [collapseAll(), 'Collapse all'],
    ] as const) {
      expect(b.classes()).toContain('ghost')
      expect(b.text()).toBe('')
      expect(b.find('svg').exists()).toBe(true)
      expect(b.attributes('title')).toBe(label)
      expect(b.attributes('aria-label')).toBe(label)
    }
    expect(expandAll().attributes('disabled')).toBeDefined()
    expect(collapseAll().attributes('disabled')).toBeUndefined()
    // “No longer owned” hides Weapons and Normal: they are folded all the same
    await filterButton(w, 'No longer owned').trigger('click')
    await collapseAll().trigger('click')
    expect(heads(w).map((h) => h.split(' ')[1])).toEqual(['Uniques'])
    expect(tiles(w)).toEqual([])
    expect(collapseAll().attributes('disabled')).toBeDefined()
    await filterButton(w, 'All').trigger('click')
    await w.findAll('.group-head button')[0].trigger('click')
    expect(heads(w).map((h) => h.split(' ')[1])).toEqual(['Uniques', 'Weapons', 'Defensive', 'Runes'])
    const expanded = w.findAll('.group-head button').map((b) => b.attributes('aria-expanded'))
    expect(expanded).toEqual(['true', 'false', 'false', 'false'])
    w.unmount()
    const again = mountWall()
    expect(heads(again)).toHaveLength(4)
    await again.get('.fold-all button:first-child').trigger('click')
    expect(heads(again)).toHaveLength(6)
    expect(tiles(again)).toHaveLength(4)
    expect(again.get('.fold-all button:first-child').attributes('disabled')).toBeDefined()
    expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups.collection')!)).toEqual([])
  })

  it('opens the detail of a found entry next to the wall, and moves the focus to it', async () => {
    const w = mountWall()
    expect(w.findComponent(CollectionEntryDetail).exists()).toBe(false)
    await tile(w, 'unique:3').trigger('click')
    await flushPromises()
    const detail = w.getComponent(CollectionEntryDetail)
    expect(detail.props('entry').key).toBe('unique:3')
    expect(detail.props('originLabels')).toEqual(view().originLabels)
    expect(w.get('.body').classes()).toContain('open')
    expect(tile(w, 'unique:3').classes()).toContain('shown')
    expect(document.activeElement).toBe(detail.element)
  })

  it('closes the detail with Escape and gives the focus back to the tile', async () => {
    const w = mountWall()
    await tile(w, 'unique:2').trigger('click')
    await flushPromises()
    await w.get('.entry-detail').trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(w.findComponent(CollectionEntryDetail).exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'unique:2').element)
  })

  it('closes the detail with ✕ and gives the focus back to the tile', async () => {
    const w = mountWall()
    await tile(w, 'unique:2').trigger('click')
    await flushPromises()
    await w.get('button.close').trigger('click')
    await flushPromises()
    expect(w.findComponent(CollectionEntryDetail).exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'unique:2').element)
  })

  it('closes the detail of an entry that is no longer found in the view read again', async () => {
    const w = mountWall()
    await tile(w, 'unique:2').trigger('click')
    await flushPromises()
    await w.setProps({ view: view([group('runes', 'Runes', 0, 1, [entry('unique:2', 'missing')])]) })
    expect(w.findComponent(CollectionEntryDetail).exists()).toBe(false)
    const before = document.activeElement
    await w.get('.wall').trigger('keydown', { key: 'Escape' })
    await flushPromises()
    expect(document.activeElement).toBe(before)
  })

  it('finds under 1%: “< 1%” in the title and on hover, “< 1 %” in French', () => {
    const v = view([group('weapons', 'Weapons', 2, 212, [entry('unique:1', 'owned')])])
    const w = mountWall(v)
    expect(heads(w)).toEqual(['H3 Weapons 2 / 212 (< 1%)'])
    expect(w.get('.fold').attributes('title')).toBe('2 / 212 found (< 1%)')
    store.status!.language = 'fr'
    const fr = mountWall(v)
    expect(heads(fr)).toEqual(['H3 Weapons 2 / 212 (< 1 %)'])
  })

  it('follows the language of the interface', () => {
    store.status!.language = 'fr'
    const w = mountWall()
    expect(w.findAll('.filter button').map((b) => b.text())).toEqual([
      'Tout 4',
      'Manquants 2',
      'Trouvés 2',
      'Plus possédés 1',
    ])
    expect(w.get('.filter [role="group"]').attributes('aria-label')).toBe('Afficher')
    expect(w.get('.filter .selector-label').text()).toBe('Afficher')
    const fold = w.findAll('.fold-all button')
    expect(fold.map((b) => b.attributes('title'))).toEqual(['Tout déplier', 'Tout replier'])
    expect(fold.map((b) => b.attributes('aria-label'))).toEqual(['Tout déplier', 'Tout replier'])
    expect(heads(w)[0]).toBe('H3 Uniques 2 / 3 (66 %)')
  })
})
