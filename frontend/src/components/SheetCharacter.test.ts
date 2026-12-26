import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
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
  strength,
  advanced,
  combat,
} from '../characterSheet.fixture'
import { advancedLine, characterStats, statsWithSkills, TWO_WEAPONS } from '../statValues.fixture'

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
    expect(wearer(w, 'character').element.firstElementChild).toBe(doll.element)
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
    const stats = { ...WEARER_STATS, withSkills: [withSkills, null], twoWeapons: [TWO_WEAPONS, null] }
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

  it('Character: no damage for a save that could not be read', async () => {
    answer({ items: [], stats: characterStats([null, null]) })
    const w = await sheet({ ...CHARACTER, classId: -1, error: 'Unexpected end of file' }, {}, 'Character')
    expect(combat(w, 'character')).toEqual([
      ['Defense', '0', '0'],
      ['Attack rating', '0', '0'],
    ])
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
    answer({ experience, items: [...ITEMS, SECOND_WEAPON] })
    const w = await sheet(CHARACTER, {}, 'Character')
    const xp = w.get('.sheet-bar > .character-xp')
    expect(xp.element.nextElementSibling).toBe(weaponSetChoice(w).element)
    expect(xp.findComponent({ name: 'ExperienceBar' }).props()).toEqual({ level: 80, ...experience })
    expect(xp.get('.xp-level').text()).toBe('Level 80')
    expect(xp.get('.xp-text').text()).toBe('Experience: 150 (25%)')
    // also without a weapon set to choose, and on this tab only
    answer({ experience })
    const alone = await sheet(CHARACTER, {}, 'Character')
    expect(alone.find('.sheet-bar .character-xp').exists()).toBe(true)
    for (const label of ['Overview', 'Skills', 'Items']) {
      await openTab(alone, label)
      expect(alone.find('.character-xp').exists(), label).toBe(false)
    }
  })

  it('Character: explains the colours of the values above its blocks', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    const legend = w.getComponent({ name: 'LegendRow' })
    expect(legend.element.nextElementSibling).toBe(wearer(w, 'character').element)
    expect(legend.findAll('.sample').map((s) => [s.classes()[1], s.element.parentElement!.textContent])).toEqual([
      ['raised', 'Raised by items or skills'],
      ['lowered', 'Lowered by items'],
      ['capped', 'At its maximum'],
    ])
    expect(legend.get('.help').text()).toBe('Click an underlined value to see where it comes from.')
  })

  it('Character: neither level nor experience bar without a known experience', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(w.find('.sheet-bar').exists()).toBe(false)
    expect(w.find('[role="progressbar"]').exists()).toBe(false)
  })
})
