import { enableAutoUnmount, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { ItemRecord, OccupiedCells, StashInfo, Status } from '../api'
import { endItemDrag, itemDrag } from '../itemDrag'
import { store } from '../store'
import StashTabs from './StashTabs.vue'

const STASH = { id: '/Shared.d2i', name: 'Shared stash', normalTabs: 3 } as StashInfo

/** item `n` of the stash, of 2 × 3 cells, at the top left corner of the tab `tab` */
const rec = (n: number, tab: number) =>
  ({
    id: `/Shared.d2i#${n}`,
    item: {
      name: `Item ${n}`,
      code: 'hax',
      category: 'weap',
      quality: 'magic',
      invWidth: 2,
      invHeight: 3,
      equipSlots: [],
    },
    ownerId: '/Shared.d2i',
    location: `stash-tab-${tab}`,
    x: 0,
    y: 0,
  }) as unknown as ItemRecord
const cells = (tab: number, x: number, width: number): OccupiedCells =>
  ({ location: `stash-tab-${tab}`, x, y: 0, width, height: 1 })

enableAutoUnmount(afterEach)
afterEach(endItemDrag)
beforeEach(() => {
  store.status = { language: 'en' } as Status
})

const open = (props: Partial<InstanceType<typeof StashTabs>['$props']> = {}) =>
  mount(StashTabs, {
    props: { stash: STASH, items: [rec(1, 1), rec(2, 3)], hiddenItems: [], hidden: [], read: true, ...props },
    attachTo: document.body,
  })
const tabs = (w: VueWrapper) => w.findAll('[role="tablist"] [role="tab"]')
const shownGrids = (w: VueWrapper) =>
  w.findAll('section.grid-block').filter((s) => s.isVisible()).map((s) => s.get('.panel-title').text())
const selected = (w: VueWrapper) => tabs(w).map((b) => b.attributes('aria-selected'))

describe('tabs of a shared stash in the Transfer tab', () => {
  it('shows a tab per normal tab of the stash and the grid of the first one alone', () => {
    const w = open()
    expect(tabs(w).map((b) => b.get('.name').text())).toEqual(['Tab 1', 'Tab 2', 'Tab 3'])
    expect(selected(w)).toEqual(['true', 'false', 'false'])
    expect(shownGrids(w)).toEqual(['Tab 1 (1)'])
  })

  it('opens the clicked tab, without a drag too', async () => {
    const w = open()
    await tabs(w)[2]!.trigger('click')
    expect(selected(w)).toEqual(['false', 'false', 'true'])
    expect(shownGrids(w)).toEqual(['Tab 3 (1)'])
  })

  it('writes the free cells of each tab, explained by its tooltip, and those of the open tab in a line', async () => {
    const w = open()
    expect(tabs(w).map((b) => b.get('.free').text())).toEqual(['94', '100', '94'])
    expect(tabs(w)[0]!.attributes('title')).toBe('94 free cells out of 100')
    expect(w.get('.free-line').text()).toBe('94 free cells out of 100')
    await tabs(w)[1]!.trigger('click')
    expect(w.get('.free-line').text()).toBe('100 free cells out of 100')
    store.status = { language: 'fr' } as Status
    await w.vm.$nextTick()
    expect(tabs(w)[0]!.get('.name').text()).toBe('Onglet 1')
    expect(w.get('.free-line').text()).toBe('100 cases libres sur 100')
  })

  it('counts as taken the cells of the hidden items, served or not', () => {
    const tome = rec(3, 2)
    const w = open({ hiddenItems: [tome], hidden: [{ ...cells(2, 0, 2), height: 3 }, cells(3, 5, 1)] })
    expect(tabs(w).map((b) => b.get('.free').text())).toEqual(['94', '94', '93'])
    expect(w.findAll('section.grid-block').map((s) => s.findAll('.hidden-cell').length)).toEqual([0, 0, 1])
  })

  it('writes no figure while the stash is not read', () => {
    const w = open({ items: [], read: false })
    expect(w.find('.free').exists()).toBe(false)
    expect(w.find('.free-line').exists()).toBe(false)
    expect(tabs(w)[0]!.attributes('title')).toBeUndefined()
  })

  it('opens the tab an item is dragged over, never one hovered by something else', async () => {
    const w = open()
    await tabs(w)[1]!.trigger('dragenter')
    expect(shownGrids(w)).toEqual(['Tab 1 (1)'])
    await w.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(itemDrag.item).not.toBeNull()
    await tabs(w)[1]!.trigger('dragenter')
    expect(shownGrids(w)).toEqual(['Tab 2 (0)'])
  })

  it('keeps the dragged tile in the page when its tab closes, so that the end of its drag is heard', async () => {
    const w = open()
    const tile = w.get('.tile')
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tabs(w)[1]!.trigger('dragenter')
    expect(tile.element.isConnected).toBe(true)
    await tile.trigger('dragend')
    expect(itemDrag.item).toBeNull()
  })

  it('writes "refused here" next to the title of the tab that refused the drop, and there only', async () => {
    const w = open()
    expect(w.find('.refused-here').exists()).toBe(false)
    await w.setProps({ refusedAt: 'stash-tab-2' })
    expect(w.findAll('.panel-title').map((p) => p.text())).toEqual(['Tab 1 (1)', 'Tab 2 (0) refused here', 'Tab 3 (1)'])
    expect(w.get('.refused-here').classes()).toContain('error-text')
  })

  it('sends the clicked, dragged and hovered item, and the tab and the cell of a drop', async () => {
    const w = open()
    const tile = w.get('.tile')
    await tile.trigger('click')
    await tile.trigger('mouseenter')
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tabs(w)[1]!.trigger('dragenter')
    await w.findAll('section.grid-block')[1]!.findAll('.drop-cell')[34]!.trigger('drop')
    for (const event of ['select', 'hover', 'drag']) expect(w.emitted(event), event).toEqual([[rec(1, 1)]])
    expect(w.emitted('drop')).toEqual([[{ place: 'stash-tab-2', cell: { x: 4, y: 3 } }]])
  })
})
