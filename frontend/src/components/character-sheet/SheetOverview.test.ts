/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type ItemRecord, type Status } from '../../api'
import {
  answer,
  type Answer,
  CHARACTER,
  chooseWeaponSet,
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
  type W,
  WEARER_STATS,
  WITH_MERC,
} from '../../characterSheet.fixture'
import { ATTACK, skillButton, SMITE } from '../../selectedSkills.fixture'
import { statsWithSkills } from '../../statValues.fixture'
import { store } from '../../store'
import CharacterDetail from './CharacterDetail.vue'
import SheetOverview from './SheetOverview.vue'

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

  describe('summary of the key values', () => {
    const BUTTONS = { usable: [ATTACK, SMITE], left: skillButton(0), right: skillButton(97), auras: [] }
    const SETS = { ...WEARER_STATS, skillButtons: [BUTTONS, { ...BUTTONS, left: skillButton(97) }] }
    /** sheet rendered with its real layout, which holds the summary */
    async function opened(over: Answer = {}, character = CHARACTER, extra: Record<string, unknown> = {}) {
      answer({ stats: SETS, ...over })
      const w = mount(CharacterDetail, {
        props: { character, folders: [], ...extra },
        global: { stubs: STUBS.filter((s) => s !== 'CharacterLayout') },
      })
      await flushPromises()
      return w
    }
    const summaryOf = (w: W) => w.findComponent({ name: 'OverviewSummary' })
    const values = (w: W) => text(summaryOf(w).text())

    it('ends the layout, after the three columns', async () => {
      const w = await opened()
      expect(summaryOf(w).element).toBe(tabPanel(w).get('.layout-panels').element.lastElementChild)
      expect(summaryOf(w).element.parentElement!.children).toHaveLength(4)
      expect(tabPanel(w).get('.layout-panels').classes()).toContain('with-summary')
    })

    it('follows the weapon set shown', async () => {
      const w = await opened()
      expect(values(w)).toContain('Defense383')
      expect(values(w)).toContain('Left buttonAttack')
      await chooseWeaponSet(w, 'II')
      expect(values(w)).toContain('Defense259')
      expect(values(w)).toContain('Left buttonSmite')
    })

    it('takes the values of a new reading, like the one that a choice of the auras or of the skills asks', async () => {
      const w = await opened()
      const defense = { value: 5000, sources: [] }
      answer({ stats: { ...SETS, withSkills: [statsWithSkills({ defense }), null] } })
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(values(w)).toContain('Defense5,000')
    })

    it('is on the sheet of a backup copy too', async () => {
      vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, stats: SETS } as never)
      expect(summaryOf(await opened({}, CHARACTER, { backupDay: '20261216-ROTW' })).exists()).toBe(true)
    })

    it.each<[string, Answer, CharacterInfo]>([
      ['a mule', {}, { ...CHARACTER, name: 'MuleA' }],
      ['a save that could not be read', { stats: WEARER_STATS }, { ...CHARACTER, classId: -1 }],
    ])('is not there for %s', async (_, over, character) => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await opened(over, character)
      expect(tabPanel(w).findAll('.layout-panels > .column').length).toBeGreaterThan(0)
      expect(summaryOf(w).exists()).toBe(false)
      expect(tabPanel(w).get('.layout-panels').classes()).not.toContain('with-summary')
    })

    it('is not there without statistics', () => {
      const props = { character: CHARACTER, mule: false, items: [], hiddenCells: [], hiddenItems: [], weaponSet: 0 }
      const w = mount(SheetOverview, {
        props: { ...props, stats: null, mercenaryStats: null, filter: '', highlight: [] },
      })
      expect(w.findAll('.layout-panels > .column')).toHaveLength(3)
      expect(w.findComponent({ name: 'OverviewSummary' }).exists()).toBe(false)
    })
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
