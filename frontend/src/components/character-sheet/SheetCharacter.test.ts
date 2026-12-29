/** @module-tag component */
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../api'
import {
  CHARACTER,
  resetSheet,
  layoutPart,
  openTab,
  tabPanel,
  ITEMS,
  SECOND_WEAPON,
  weaponSetChoice,
  chooseWeaponSet,
  sheet,
  answer,
  WEARER_STATS,
  wearer,
  rows,
  column,
  columns,
  strength,
  advanced,
  combat,
} from '../../characterSheet.fixture'
import {
  advancedLine,
  characterStats,
  CRITICAL_STRIKE,
  PIERCE,
  statsWithSkills,
  TWO_WEAPONS,
} from '../../statValues.fixture'
import { store } from '../../store'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)
beforeEach(resetSheet)

describe('Character tab', () => {
  it('Character: side by side, doll and statistics, then resistances above advanced statistics', async () => {
    const items = [...ITEMS, SECOND_WEAPON]
    answer({ items })
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(tabPanel(w).find('.group-title').exists()).toBe(false)
    expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
    const doll = layoutPart(w, 'equipment')
    expect(wearer(w, 'character').element.firstElementChild!.firstElementChild).toBe(doll.element)
    expect(doll.props()).toMatchObject({ name: 'Azula', items, weaponSet: 0 })
    expect(layoutPart(w, 'mercenary')).toBeUndefined()
    expect(rows(w)).toEqual([['doll'], ['Statistics'], ['Resistances', 'Advanced statistics']])
    expect(strength(w, 'character', 'Statistics')).toEqual(['30', '45'])
    expect(column(w, 'character', 'Statistics').text()).toContain('Stat points remaining5Skill')
    expect(column(w, 'character', 'Resistances').findAll('table.resistances tbody tr')).toHaveLength(4)
    expect(advanced(w, 'character')).toEqual(['74% Better Chance of Getting Magic Items'])
    await chooseWeaponSet(w, 'II')
    expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
    expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    expect(advanced(w, 'character')).toEqual(['+20% Faster Cast Rate'])
  })

  it('Character: its defence, its attack rating and its damage, those of the weapon set shown', async () => {
    answer({ items: [...ITEMS, SECOND_WEAPON] })
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(combat(w, 'character')).toEqual([
      ['Defense', '5', '383'],
      ['Attack rating', '70', '209'],
      ['Damage', '1–4'],
    ])
    await chooseWeaponSet(w, 'II')
    expect(combat(w, 'character')).toEqual([
      ['Defense', '5', '259'],
      ['Attack rating', '70', '180'],
      ['Damage', '2–6'],
    ])
  })

  it('Character: the values with the skills and those of its two weapons, for the weapon set shown', async () => {
    const values = (n: number) => [n, n, n].map((value) => ({ value, sources: [] }))
    const none = statsWithSkills()
    const withSkills = statsWithSkills({
      stamina: { value: 1059, sources: [] },
      resistances: { ...none.resistances, cold: values(32) },
      advanced: [advancedLine({ text: 'Regenerate Mana 183%' })],
    })
    // as the API answers with two weapons in hand: no damage of its own for this weapon set
    const damage = [null, WEARER_STATS.damage[1]]
    const stats = { ...WEARER_STATS, damage, withSkills: [withSkills, null], twoWeapons: [TWO_WEAPONS, null] }
    answer({ items: [...ITEMS, SECOND_WEAPON], stats })
    const w = await sheet(CHARACTER, {}, 'Character')
    const skilled = () => tabPanel(w).findAll('td.skilled, tr.skilled td').map((td) => td.text())
    expect(combat(w, 'character').map((r) => r[0])).toEqual([
      'Defense',
      'Grief',
      'Attack rating',
      'Damage',
      'Phase Blade',
      'Attack rating',
      'Damage',
    ])
    expect(skilled()).toEqual(['1,059', '1,742', '541–632', '1,742', '136–202', '32', '32', '32'])
    expect(advanced(w, 'character')).toEqual(['74% Better Chance of Getting Magic Items', 'Regenerate Mana 183%'])
    await chooseWeaponSet(w, 'II')
    expect(combat(w, 'character').map((r) => r[0])).toEqual(['Defense', 'Attack rating', 'Damage'])
    expect(skilled()).toEqual([])
    expect(advanced(w, 'character')).toEqual(['+20% Faster Cast Rate'])
  })

  it('Character: the chances of critical strike and of pierce of the weapon set shown', async () => {
    answer({ stats: { ...WEARER_STATS, passiveChances: [[CRITICAL_STRIKE, PIERCE], [PIERCE]] } })
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(advanced(w, 'character').slice(1)).toEqual(['75% Chance of Critical Strike', '98% Chance to Pierce'])
    await chooseWeaponSet(w, 'II')
    expect(advanced(w, 'character').slice(1)).toEqual(['98% Chance to Pierce'])
  })

  it('Character: the passive skills of the weapon set shown, without their group when it has none', async () => {
    // the reference character Anjali: two claws with the weapon set I, no weapon with the other one
    const claws = [
      { skillId: 252, name: 'Claw Mastery', level: 7, lines: ['-20% Requirements'] },
      { skillId: 263, name: 'Weapon Block', level: 7, lines: ['46% chance'] },
    ]
    answer({ stats: { ...WEARER_STATS, passiveSkills: [claws, []] } })
    const w = await sheet(CHARACTER, {}, 'Character')
    const block = () => column(w, 'character', 'Advanced statistics')
    expect(block().findAll('h5').map((title) => title.text())).toEqual(['Passive skills'])
    expect(block().findAll('li.passive .skill').map((skill) => skill.text())).toEqual([
      'Claw Mastery (level 7)',
      'Weapon Block (level 7)',
    ])
    await chooseWeaponSet(w, 'II')
    expect(block().find('h5').exists()).toBe(false)
    expect(block().find('li.passive').exists()).toBe(false)
  })

  it('Character: with an empty second weapon set, the values with bare hands', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    const choice = weaponSetChoice(w)
    expect(choice.exists()).toBe(true)
    expect(choice.findAll('button').map((b) => b.text())).toEqual(['I', 'II'])
    expect(strength(w, 'character', 'Statistics')).toEqual(['30', '45'])
    await chooseWeaponSet(w, 'II')
    expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
    expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    expect(combat(w, 'character').slice(0, 2)).toEqual([
      ['Defense', '5', '259'],
      ['Attack rating', '70', '180'],
    ])
    expect(advanced(w, 'character')).toEqual(['+20% Faster Cast Rate'])
  })

  it('Character: no statistics for a save that could not be read, but those of a save read in part', async () => {
    const error = 'Unexpected end of file'
    answer({ items: [], stats: characterStats([null, null]) })
    const w = await sheet({ ...CHARACTER, classId: -1, error }, {}, 'Character')
    expect(columns(w, 'character')).toEqual([])
    expect(w.get('.partial').text()).toContain(error)
    expect(layoutPart(w, 'equipment').exists()).toBe(true)
    // a save whose items could not all be read has a class and its own values
    answer({ items: [] })
    const partial = await sheet({ ...CHARACTER, error }, {}, 'Character')
    expect(columns(partial, 'character')).toEqual([['Statistics'], ['Resistances'], ['Advanced statistics']])
  })

  it('Character: no legend of the colours for a save that could not be read, but one for a save read in part', async () => {
    const error = 'Unexpected end of file'
    answer({ items: [], stats: characterStats([null, null]) })
    const w = await sheet({ ...CHARACTER, classId: -1, error }, {}, 'Character')
    expect(layoutPart(w, 'equipment').exists()).toBe(true)
    expect(w.findComponent({ name: 'LegendRow' }).exists()).toBe(false)
    answer({ items: [] })
    const partial = await sheet({ ...CHARACTER, error }, {}, 'Character')
    expect(partial.getComponent({ name: 'LegendRow' }).text()).toContain('Click an underlined value')
  })

  it('Character: shows the card of an item named in the detail of a value, from each block', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    const blocks = ['StatsPanel', 'AdvancedStats'].flatMap((name) => w.findAllComponents({ name }))
    expect(blocks).toHaveLength(3)
    for (const block of blocks) {
      block.vm.$emit('pick', 'Shako')
      await flushPromises()
      expect(w.get('.item-cards').getComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Shako' })
      await w.get('.item-cards button.close').trigger('click')
    }
  })

  it('Character: its level and its experience bar on the left of the bar under the tabs', async () => {
    const experience = { experience: 150, levelExperience: 100, nextLevelExperience: 300 }
    answer({ experience })
    const w = await sheet(CHARACTER, {}, 'Character')
    const xp = w.get('.sheet-bar > .character-xp')
    expect(xp.element.nextElementSibling).toBe(weaponSetChoice(w).element)
    expect(xp.findComponent({ name: 'ExperienceBar' }).props()).toEqual({ level: 80, ...experience })
    expect(xp.get('.xp-level').text()).toBe('Level 80')
    expect(xp.get('.xp-text').text()).toBe('Experience: 150 (25%)')
    // on this tab only
    for (const label of ['Overview', 'Skills', 'Items']) {
      await openTab(w, label)
      expect(w.find('.character-xp').exists(), label).toBe(false)
    }
  })

  it('Character: explains the colours of the values above its blocks', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    const legend = w.getComponent({ name: 'LegendRow' })
    expect(legend.element.nextElementSibling).toBe(wearer(w, 'character').element)
    expect(legend.findAll('.sample').map((s) => [s.classes()[1], s.element.parentElement!.textContent])).toEqual([
      ['raised', 'Raised by items or skills'],
      ['lowered', 'Lowered by items or skills'],
      ['capped', 'At its maximum'],
    ])
    expect(legend.get('.help').text()).toBe('Click an underlined value to see where it comes from.')
  })

  it('Character: neither level nor experience bar without a known experience', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(w.get('.sheet-bar').element.children).toHaveLength(1)
    expect(w.find('.character-xp').exists()).toBe(false)
    expect(w.find('[role="progressbar"]').exists()).toBe(false)
  })

  it('Character: no bar under the tabs for a mule without a known experience', async () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    answer()
    const w = await sheet({ ...CHARACTER, name: 'MuleA' }, {}, 'Character')
    expect(w.find('.sheet-bar').exists()).toBe(false)
  })
})
