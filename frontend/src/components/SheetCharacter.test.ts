import { enableAutoUnmount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import {
  CHARACTER,
  resetSheet,
  layoutPart,
  tabPanel,
  ITEMS,
  SECOND_WEAPON,
  chooseWeaponSet,
  sheet,
  answer,
  wearer,
  rows,
  column,
  strength,
} from '../characterSheet.fixture'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)
beforeEach(resetSheet)

describe('Character tab', () => {
  it('Character: its doll and its statistics, then below its resistances and the others side by side', async () => {
    const items = [...ITEMS, SECOND_WEAPON]
    answer({ items })
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(tabPanel(w).find('.group-title').exists()).toBe(false)
    expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
    const own = wearer(w, 'character')
    const doll = layoutPart(w, 'equipment')
    expect(own.get('.wearer-body').element.firstElementChild).toBe(doll.element)
    expect(doll.props()).toMatchObject({ name: 'Azula', items, weaponSet: 0 })
    expect(layoutPart(w, 'mercenary')).toBeUndefined()
    expect(rows(w)).toEqual([
      ['doll', 'Statistics'],
      ['Resistances', 'Other'],
    ])
    expect(strength(w, 'character', 'Statistics')).toEqual(['30', '45'])
    expect(column(w, 'character', 'Statistics').text()).toContain('Stat points remaining55')
    expect(column(w, 'character', 'Resistances').findAll('table.resistances tbody tr')).toHaveLength(4)
    expect(column(w, 'character', 'Other').get('.none').text()).toBe('—')
    await chooseWeaponSet(w, 'II')
    expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
    expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
  })

  it('Character: its level and its experience bar at the top, above its doll and its statistics', async () => {
    answer({ experience: { experience: 150, levelExperience: 100, nextLevelExperience: 300 } })
    const w = await sheet(CHARACTER, {}, 'Character')
    const xp = tabPanel(w).get('.character-xp')
    expect(tabPanel(w).element.firstElementChild).toBe(xp.element)
    expect(xp.findComponent({ name: 'ExperienceBar' }).props()).toEqual({
      level: 80,
      experience: 150,
      levelExperience: 100,
      nextLevelExperience: 300,
    })
    expect(xp.get('.xp-level').text()).toBe('Level 80')
    expect(xp.get('.xp-text').text()).toBe('Experience: 150 (25%)')
  })

  it('Character: neither level nor experience bar without a known experience', async () => {
    answer()
    const w = await sheet(CHARACTER, {}, 'Character')
    expect(tabPanel(w).find('.character-xp').exists()).toBe(false)
    expect(tabPanel(w).find('[role="progressbar"]').exists()).toBe(false)
  })
})
