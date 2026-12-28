/** @module-tag component */
import { enableAutoUnmount, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, OccupiedCells, StashInfo, Status } from '../../../api'
import { endItemDrag } from '../../../itemDrag'
import { store } from '../../../store'
import StashGrids from './StashGrids.vue'

const STASH = { id: '/Shared.d2i', name: 'Shared stash', normalTabs: 5 } as StashInfo

/** item `n` of the stash, of 2 × 3 cells, at the top left corner of the tab `tab` */
const rec = (n: number, tab: number) =>
  ({
    id: `/Shared.d2i#${n}`,
    item: { name: `Item ${n}`, code: 'hax', category: 'weap', quality: 'magic', invWidth: 2, invHeight: 3 },
    ownerId: '/Shared.d2i',
    location: `stash-tab-${tab}`,
    x: 0,
    y: 0,
  }) as unknown as ItemRecord
/** cells of the first row of a tab */
const cells = (tab: number, x: number, width: number): OccupiedCells =>
  ({ location: `stash-tab-${tab}`, x, y: 0, width, height: 1 })

enableAutoUnmount(afterEach)
afterEach(endItemDrag)
beforeEach(() => {
  store.status = { language: 'en' } as Status
})

const open = (props: Partial<InstanceType<typeof StashGrids>['$props']> = {}) =>
  mount(StashGrids, {
    props: { stash: STASH, items: [rec(1, 1), rec(2, 3)], hiddenItems: [], hidden: [], read: true, ...props },
    attachTo: document.body,
  })
const shown = (w: VueWrapper) => w.findAll('section.grid-block').filter((s) => s.isVisible())
const titles = (w: VueWrapper) => shown(w).map((s) => s.get('.panel-title').text())

describe('grids of the normal tabs of a shared stash', () => {
  it('shows the five tabs together, each with its name, its number of items and its free cells', () => {
    const w = open()
    expect(w.classes()).toContain('overview')
    expect(titles(w)).toEqual([
      'Tab 1 (1) 94 free',
      'Tab 2 (0) 100 free',
      'Tab 3 (1) 94 free',
      'Tab 4 (0) 100 free',
      'Tab 5 (0) 100 free',
    ])
    expect(w.get('.panel-title [title]').attributes('title')).toBe('94 free cells out of 100')
  })

  it('writes above the grids the free cells of all the tabs', () => {
    const w = open()
    expect(w.findAll('.free-line').map((p) => p.text())).toEqual(['488 free cells out of 500'])
  })

  it('writes the free cells in French, in the singular for one cell', () => {
    store.status = { language: 'fr' } as Status
    const full = { ...cells(1, 0, 10), height: 10 }
    const w = open({ items: [], hidden: [full, { ...cells(2, 0, 10), height: 9 }, { ...cells(2, 0, 9), y: 9 }] })
    expect(titles(w).slice(0, 3)).toEqual(['Onglet 1 (0) 0 libre', 'Onglet 2 (0) 1 libre', 'Onglet 3 (0) 100 libres'])
    expect(w.get('.free-line').text()).toBe('301 cases libres sur 500')
  })

  it('shows the normal tabs that the stash has when there are fewer than five', () => {
    const w = open({ stash: { ...STASH, normalTabs: 2 } })
    expect(titles(w)).toEqual(['Tab 1 (1) 94 free', 'Tab 2 (0) 100 free'])
  })

  it('writes no figure of free cells while the stash is not read', () => {
    const w = open({ items: [], read: false })
    expect(titles(w)[0]).toBe('Tab 1 (0)')
    expect(w.find('.free-line').exists()).toBe(false)
  })

  it('shows one tab alone, its free cells in the line above its grid and no longer in its title', async () => {
    const w = open({ alone: 'stash-tab-3' })
    expect(w.classes()).not.toContain('overview')
    expect(titles(w)).toEqual(['Tab 3 (1)'])
    expect(w.findAll('.free-line').map((p) => p.text())).toEqual(['94 free cells out of 100'])
    await w.setProps({ read: false })
    expect(w.find('.free-line').exists()).toBe(false)
  })

  it('draws the hidden items and hatches the hidden cells of each tab, neither counted as an item', () => {
    const w = open({ hiddenItems: [rec(3, 2)], hidden: [{ ...cells(2, 0, 2), height: 3 }, cells(4, 5, 1)] })
    expect(titles(w).slice(1, 4)).toEqual(['Tab 2 (0) 94 free', 'Tab 3 (1) 94 free', 'Tab 4 (0) 99 free'])
    expect(shown(w).map((s) => s.findAll('.tile').length)).toEqual([1, 1, 1, 0, 0])
    expect(shown(w).map((s) => s.findAll('.hidden-cell').length)).toEqual([0, 0, 0, 1, 0])
  })

  it('marks the item of the card in gold, and the tab that refused the last drop', () => {
    const w = open({ selectedId: '/Shared.d2i#2', refusedAt: 'stash-tab-4' })
    expect(w.findAll('.tile.sel').map((b) => b.attributes('title'))).toEqual(['Item 2'])
    expect(titles(w).filter((title) => title.includes('refused here'))).toEqual(['Tab 4 (0) 100 free refused here'])
  })

  it('dims the items left out by a filter, hidden ones included, in every tab', () => {
    const w = open({ hiddenItems: [rec(3, 2)], dimmed: ['/Shared.d2i#2', '/Shared.d2i#3'] })
    expect(w.findAll('.tile.dimmed').map((b) => b.attributes('title'))).toEqual(['Item 3', 'Item 2'])
  })

  it('holds its items when its page moves none: nothing to drag, nowhere to drop, a click still selects', async () => {
    const w = open()
    expect(w.find('.drop-cell').exists()).toBe(false)
    expect(w.get('.tile').attributes('draggable')).toBe('false')
    await w.get('.tile').trigger('click')
    expect(w.emitted('select')).toEqual([[rec(1, 1)]])
  })

  it('sends the clicked, hovered and dragged item of any tab, and the tab and the cell of a drop', async () => {
    const w = open({ movable: true })
    const tile = shown(w)[2]!.get('.tile')
    await tile.trigger('click')
    await tile.trigger('mouseenter')
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    await shown(w)[4]!.findAll('.drop-cell')[34]!.trigger('drop')
    for (const event of ['select', 'hover', 'drag']) expect(w.emitted(event), event).toEqual([[rec(2, 3)]])
    expect(w.emitted('drop')).toEqual([[{ place: 'stash-tab-5', cell: { x: 4, y: 3 } }]])
  })
})
