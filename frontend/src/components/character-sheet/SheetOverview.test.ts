/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type ItemRecord, type Status } from '../../api'
import {
  CHARACTER,
  EMPTY_SHEET,
  resetSheet,
  overviewLayout,
  openTab,
  tabPanel,
  STUBS,
  full,
  ITEMS,
  overview,
  sheet,
  text,
  WITH_MERC,
} from '../../characterSheet.fixture'
import { store } from '../../store'
import CharacterDetail from './CharacterDetail.vue'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)
beforeEach(resetSheet)

describe('Overview tab', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
  })

  describe('Overview in three columns, like the Transfer tab', () => {
    const BOX = full('Horadric Cube', 'inventory', { code: 'box' })
    /** sheet rendered with its real layout; titles of the panels, column by column */
    async function columns(character: CharacterInfo, items: ItemRecord[]) {
      vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items } as never)
      const w = mount(CharacterDetail, {
        props: { character, folders: [] },
        global: { stubs: STUBS.filter((s) => s !== 'CharacterLayout') },
      })
      await flushPromises()
      return tabPanel(w)
        .findAll('.layout-panels > .column')
        .map((c) => c.findAll('.panel-title').map((t) => text(t.text())))
    }

    it('doll of the character then the one of the mercenary below, inventory and cube, personal stash', async () => {
      expect(await columns(WITH_MERC, [...ITEMS, BOX])).toEqual([
        ['Equipment (1)', 'Mercenary (0)'],
        ['Inventory (3)', 'Horadric Cube (1)'],
        ['Personal stash (0)'],
      ])
    })

    it('without a mercenary nor a cube, neither the doll of the mercenary nor the cube', async () => {
      expect(await columns(CHARACTER, ITEMS)).toEqual([['Equipment (1)'], ['Inventory (2)'], ['Personal stash (0)']])
    })

    it('for a mule, neither doll nor cube: its inventory, then its personal stash', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const mule = { ...WITH_MERC, name: 'MuleA' }
      expect(await columns(mule, [...ITEMS, BOX, full('Insight', 'mercenary')])).toEqual([
        ['Inventory (3)'],
        ['Personal stash (0)'],
      ])
    })
  })

  it('explains the marks of the tiles above the layout, those of the saves left out on a backup copy', async () => {
    const w = await overview()
    const legend = w.getComponent({ name: 'LayoutLegend' })
    expect(legend.text()).toMatch(/^Legend/)
    expect(legend.element.nextElementSibling).toBe(overviewLayout(w).element)
    expect(legend.props('readOnly')).toBe(false)
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
    const copy = await sheet(CHARACTER, { backupDay: '20261216-ROTW' }, 'Overview')
    expect(copy.getComponent({ name: 'LayoutLegend' }).props('readOnly')).toBe(true)
  })

  describe('free space of a mule', () => {
    it('is shown for a mule only', async () => {
      const w = await overview()
      expect(w.findComponent({ name: 'FreeSpacePanel' }).exists()).toBe(false)
    })

    it('in the Overview, above the legend and the grids that it highlights at the hovered spots', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...CHARACTER, name: 'MuleA' })
      const panel = w.findComponent({ name: 'FreeSpacePanel' })
      expect(panel.element.parentElement).toBe(tabPanel(w).element)
      expect(panel.element.nextElementSibling).toBe(w.getComponent({ name: 'LayoutLegend' }).element)
      expect(panel.props('items')).toEqual(ITEMS)
      const spots = [{ location: 'stash', x: 1, y: 2, width: 2, height: 3 }]
      panel.vm.$emit('highlight', spots)
      await flushPromises()
      expect(overviewLayout(w).props('highlight')).toEqual(spots)
      expect(w.findAllComponents({ name: 'CharacterLayout' })).toHaveLength(1)
      for (const label of ['Character', 'Items']) {
        await openTab(w, label)
        expect(w.findComponent({ name: 'FreeSpacePanel' }).exists(), label).toBe(false)
      }
    })
  })
})
