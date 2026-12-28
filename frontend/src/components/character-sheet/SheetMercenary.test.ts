/** @module-tag component */
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import {
  resetSheet,
  layoutPart,
  currentTab,
  tabPanel,
  full,
  ITEMS,
  sheet,
  tooltipItem,
  MERC,
  MERC_TWO_SWORDS,
  INFO,
  MERC_ITEM,
  WITH_MERC,
  WEARER_STATS,
  answer,
  wearer,
  columns,
  rows,
  column,
  strength,
  advanced,
  combat,
} from '../../characterSheet.fixture'
import { PIERCE } from '../../statValues.fixture'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)
beforeEach(resetSheet)

describe('Mercenary tab', () => {
  it('Mercenary: card, doll and statistics, then below resistances and advanced statistics', async () => {
    answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
    const merc = wearer(w, 'mercenary')
    const children = [...merc.element.children]
    const card = merc.findComponent({ name: 'MercenaryCard' })
    expect(card.props('mercenary')).toEqual(INFO)
    expect(children.indexOf(card.element)).toBe(0)
    const help = merc.get('.help-line')
    expect(children.indexOf(help.element)).toBe(1)
    expect(help.text()).toBe('Click an underlined value to see where it comes from.')
    // the two rows of statistics
    const body = merc.get('.merc-body')
    expect(children.indexOf(body.element)).toBe(2)
    expect(rows(w, 'mercenary')).toEqual([
      ['doll', 'Statistics'],
      ['Resistances', 'Advanced statistics'],
    ])
    expect(body.element.lastElementChild!.classList.contains('stats-row')).toBe(true)
    const doll = layoutPart(w, 'mercenary')
    expect(merc.get('.wearer-body').element.firstElementChild!.firstElementChild).toBe(doll.element)
    expect(doll.props()).toMatchObject({ name: 'Azula', items: [...ITEMS, MERC_ITEM], hasMercenary: true })
    expect(layoutPart(w, 'equipment')).toBeUndefined()
    expect(columns(w, 'mercenary')).toEqual([['Statistics'], ['Resistances'], ['Advanced statistics']])
    expect(strength(w, 'mercenary', 'Statistics')).toEqual(['100', '130'])
    expect(combat(w, 'mercenary')).toEqual([
      ['Defense', '200', '450'],
      ['Attack rating', '2,506', '7,137'],
      ['Damage', '5–12'],
    ])
    // its defence, its attack rating and its damage with its main statistics, only there; each panel shows its part
    const tables = (title: string) =>
      column(w, 'mercenary', title)
        .findAll('table')
        .map((t) => t.classes().join(' '))
    expect(tables('Statistics')).toEqual(['stats', 'stats combat'])
    expect(tables('Resistances')).toEqual(['resistances'])
    expect(tables('Advanced statistics')).toEqual([])
    expect(advanced(w, 'mercenary')).toEqual(['Level 12 Meditation Aura When Equipped'])
    const panels = w.findAllComponents({ name: 'StatsPanel' })
    expect(panels.map((p) => [p.props('only'), p.props('defense'), p.props('damage')])).toEqual([
      ['main', MERC.defense, MERC.damage],
      ['resistances', undefined, []],
    ])
    for (const p of panels)
      expect(p.props()).toMatchObject({
        base: MERC.base,
        equipped: MERC.equipped,
        sources: MERC.equippedSources,
      })
    expect(column(w, 'mercenary', 'Statistics').text()).not.toContain('points')
    expect(tabPanel(w).find('.group-title').exists()).toBe(false)
  })

  it('Mercenary: with two swords, the attack rating and the damage of each one under its name', async () => {
    const swords = [full('grief', 'mercenary'), full('phase-blade', 'mercenary')]
    answer({ mercenaryStats: MERC_TWO_SWORDS, mercenary: INFO, items: [...ITEMS, ...swords] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(combat(w, 'mercenary')).toEqual([
      ['Defense', '200', '450'],
      ['Grief'],
      ['Attack rating', '500', '968'],
      ['Damage', '524–613'],
      ['Phase Blade'],
      ['Attack rating', '500', '968'],
      ['Damage', '119–183'],
    ])
    await wearer(w, 'mercenary').findAll('tr.weapon button.link')[1].trigger('click')
    expect(tooltipItem(w).props('item')).toMatchObject({ name: 'phase-blade' })
  })

  it('Mercenary: no help on the values without its statistics', async () => {
    answer({ mercenaryStats: null, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(wearer(w, 'mercenary').find('.help-line').exists()).toBe(false)
  })

  it('Mercenary: the auras of its items in the side window; an item clicked there is chosen', async () => {
    const auras = [
      {
        skill: 'Meditation',
        name: 'Meditation',
        element: null,
        level: 17,
        sources: [{ kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 17 }],
      },
    ]
    answer({ mercenaryStats: MERC, mercenary: { ...INFO, auras }, items: [...ITEMS, MERC_ITEM] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    expect(tabPanel(w).findComponent({ name: 'MercenaryAuras' }).exists()).toBe(false)
    const panel = w.get('.preview').getComponent({ name: 'MercenaryAuras' })
    expect(panel.props('auras')).toEqual(auras)
    expect(panel.get('.panel-title').text()).toBe('Auras')
    await panel.get('button.link').trigger('click')
    expect(currentTab(w)).toBe('Mercenary')
    expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
    expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
  })

  it('Mercenary: shows the card of an item named in the detail of a value or of the level of its skill', async () => {
    answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    for (const name of ['MercenaryCard', 'StatsPanel', 'AdvancedStats']) {
      const blocks = w.findAllComponents({ name })
      expect(blocks, name).not.toHaveLength(0)
      for (const from of blocks) {
        from.vm.$emit('pick', 'Insight')
        await flushPromises()
        expect(tooltipItem(w).props('item'), name).toMatchObject({ name: 'Insight' })
        await w.get('.item-cards button.close').trigger('click')
        expect(tooltipItem(w).exists()).toBe(false)
      }
    }
  })

  it('Mercenary: no group of passive skills nor of their chances, even when the character has some', async () => {
    const dodge = { skillId: 13, name: 'Dodge', level: 7, lines: ['42% chance'] }
    const stats = { ...WEARER_STATS, passiveChances: [[PIERCE], [PIERCE]], passiveSkills: [[dodge], [dodge]] }
    answer({ stats, mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
    const w = await sheet(WITH_MERC, {}, 'Mercenary')
    const block = column(w, 'mercenary', 'Advanced statistics')
    expect(block.find('h5').exists()).toBe(false)
    expect(advanced(w, 'mercenary')).toEqual(['Level 12 Meditation Aura When Equipped'])
  })
})
