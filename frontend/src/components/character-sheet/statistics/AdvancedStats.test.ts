/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { AdvancedStatLine, PassiveChance, PassiveSkill, Status } from '../../../api'
import { advancedLine, CRITICAL_STRIKE, itemLine, PIERCE, skillLine } from '../../../statValues.fixture'
import { store } from '../../../store'
import AdvancedStats from './AdvancedStats.vue'

const panel = (lines: AdvancedStatLine[], withSkills?: AdvancedStatLine[], passiveSkills?: PassiveSkill[]) =>
  mount(AdvancedStats, { props: { lines, withSkills, passiveSkills }, attachTo: document.body })
/** the block of a character without any line but its chances and its passive skills */
const chances = (passiveChances: PassiveChance[], passiveSkills: PassiveSkill[] = []) =>
  mount(AdvancedStats, { props: { lines: [], passiveChances, passiveSkills }, attachTo: document.body })
/** titles and rows of the block, in the order of the page */
const shown = (w: ReturnType<typeof panel>) =>
  [...w.element.parentElement!.querySelectorAll('li, h5')].map((e) => e.textContent)
/** lines of the detail shown: [label, share] */
const detail = (w: ReturnType<typeof panel>) =>
  w.findAll('.sources tr').map((tr) => tr.findAll('th, td').map((c) => c.text()))

enableAutoUnmount(afterEach)
beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('advanced statistics of a wearer', () => {
  it('shows the text of each line as received, in the order received', () => {
    const w = panel([
      advancedLine({ text: '111% Better Chance of Getting Magic Items' }),
      advancedLine({ stat: 'item_aura', layer: 120, text: 'Level 12 Meditation Aura When Equipped' }),
      advancedLine({ stat: 'item_aura', layer: 98, text: 'Level 5 Might Aura When Equipped' }),
    ])
    expect(w.findAll('li').map((l) => l.text())).toEqual([
      '111% Better Chance of Getting Magic Items',
      'Level 12 Meditation Aura When Equipped',
      'Level 5 Might Aura When Equipped',
    ])
  })

  it('keeps its lines as received, in the language of the items, under a title in the one of the interface', () => {
    const texts = () => {
      const w = panel([advancedLine({ text: 'As received' })], [advancedLine({ text: 'With a skill' })])
      return shown(w)
    }
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(texts()).toEqual(['As received', 'Avec compétences', 'With a skill'])
    document.body.innerHTML = ''
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    expect(texts()).toEqual(['As received', 'With skills', 'With a skill'])
  })

  it('shows a dash instead of the list without any line', () => {
    const w = panel([])
    expect(w.find('ul').exists()).toBe(false)
    expect(w.get('.none').text()).toBe('—')
  })

  it('opens the detail by source of a line on a click: its sources, then their total', async () => {
    const line = (name: string, value: number) => ({ kind: 'item' as const, name, pieces: null, itemId: name, value })
    const w = panel([
      advancedLine({ text: '80% Extra Gold from Monsters', value: 80, sources: [line('Shako', 74), line('Ring', 6)] }),
    ])
    expect(w.find('.sources').exists()).toBe(false)
    const text = w.get('li button.value')
    expect(text.text()).toBe('80% Extra Gold from Monsters')
    await text.trigger('click')
    expect(detail(w)).toEqual([
      ['Shako', '+74'],
      ['Ring', '+6'],
      ['Total', '80'],
    ])
  })

  it('asks to show the item clicked in the detail of a line', async () => {
    const w = panel([advancedLine()])
    await w.get('li button.value').trigger('click')
    await w.get('.sources button.link').trigger('click')
    expect(w.emitted('pick')).toEqual([['Shako']])
  })

  it('names the sources of a text without a number, and shows neither their shares nor a total', async () => {
    const source = { kind: 'item' as const, name: 'Flame Rift', pieces: null, itemId: 'rift', value: 300 }
    const text = 'Monster Fire Immunity is Sundered'
    const w = panel([advancedLine({ text, value: 300, numbered: false, sources: [source] })])
    await w.get('li button.value').trigger('click')
    expect(detail(w)).toEqual([['Flame Rift']])
    await w.get('.sources button.link').trigger('click')
    expect(w.emitted('pick')).toEqual([['rift']])
  })

  describe('with the skills', () => {
    const warmth = skillLine('Warmth', 10, 138)
    const REGENERATE = { stat: 'manarecoverybonus', text: 'Regenerate Mana 45%', value: 45 }
    const SKILLED = [
      advancedLine({ ...REGENERATE, text: 'Regenerate Mana 183%', value: 183, sources: [warmth] }),
      advancedLine({ stat: 'passive_fire_mastery', text: '+100% to Fire Skill Damage', value: 100 }),
    ]

    it('lists the lines that the skills change or add under their title, after those of the items', () => {
      const w = panel([advancedLine(REGENERATE)], SKILLED)
      expect(shown(w)).toEqual([
        'Regenerate Mana 45%',
        'With skills',
        'Regenerate Mana 183%',
        '+100% to Fire Skill Damage',
      ])
    })

    it('keeps the dash of the items when the skills alone give lines', () => {
      const w = panel([], SKILLED)
      expect(w.get('.none').text()).toBe('—')
      expect(w.findAll('li')).toHaveLength(2)
    })

    it('has no title without a line of the skills', () => {
      expect(panel([advancedLine()], []).find('h5').exists()).toBe(false)
      expect(panel([advancedLine()]).find('h5').exists()).toBe(false)
    })

    it('names the skill in the detail of its line, and asks to show the item clicked in it', async () => {
      const w = panel([], SKILLED)
      const [regenerate, fire] = w.findAll('li > *')
      await regenerate.trigger('mouseenter')
      expect(detail(w)).toEqual([
        ['Warmth (level 10)', '+138'],
        ['Total', '183'],
      ])
      await regenerate.trigger('mouseleave')
      await fire.trigger('click')
      await w.get('.sources button.link').trigger('click')
      expect(w.emitted('pick')).toEqual([['Shako']])
    })
  })

  const DODGE: PassiveSkill = { skillId: 13, name: 'Dodge', level: 7, lines: ['42% chance'] }

  describe('passive skills', () => {
    const THROWING: PassiveSkill = {
      skillId: 134,
      name: 'Throwing Mastery',
      level: 6,
      lines: ['Replenish Quantity on Critical Strike', 'As received'],
    }
    /** rows of the group: the skill with its level, then each of its lines */
    const passives = (w: ReturnType<typeof panel>) =>
      w.findAll('li.passive').map((row) => row.findAll('.skill, .given > *').map((cell) => cell.text()))

    it('lists each skill with its level and its lines, one under the other, in the last group', () => {
      const items = [advancedLine({ text: 'Of an item' })]
      const w = panel(items, [advancedLine({ text: 'With a skill' })], [DODGE, THROWING])
      expect(shown(w).slice(0, 4)).toEqual(['Of an item', 'With skills', 'With a skill', 'Passive skills'])
      expect(passives(w)).toEqual([
        ['Dodge (level 7)', '42% chance'],
        ['Throwing Mastery (level 6)', 'Replenish Quantity on Critical Strike', 'As received'],
      ])
    })

    it('has no title without a passive skill', () => {
      expect(shown(panel([advancedLine({ text: 'Of an item' })], [], []))).toEqual(['Of an item'])
    })

    it('keeps the dash of the items when the passive skills alone give lines', () => {
      const w = panel([], [], [DODGE])
      expect(w.get('.none').text()).toBe('—')
      expect(passives(w)).toHaveLength(1)
    })

    it('has no detail by source: nothing to click nor to hover', async () => {
      const w = panel([], [], [DODGE])
      const row = w.get('li.passive')
      expect(row.find('button').exists()).toBe(false)
      await row.trigger('mouseenter')
      await row.trigger('click')
      expect(w.find('.sources').exists()).toBe(false)
    })

    it('writes the level in the language of the items, under a title in the one of the interface', () => {
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      const english = panel([], [], [DODGE])
      expect(english.get('h5').text()).toBe('Compétences passives')
      expect(passives(english)).toEqual([['Dodge (level 7)', '42% chance']])
      english.unmount()
      store.status = { language: 'en', itemLanguage: 'fr' } as Status
      const french = panel([], [], [DODGE])
      expect(french.get('h5').text()).toBe('Passive skills')
      expect(passives(french)).toEqual([['Dodge (niveau 7)', '42% chance']])
    })
  })

  describe('chances of critical strike and of pierce', () => {
    /** chance of a critical strike with these rolls */
    const critical = (...rolls: PassiveChance['rolls']): PassiveChance => ({ ...CRITICAL_STRIKE, rolls })
    /** roll of a single skill, of level 6 */
    const roll = (name: string, chance: number, value = chance) => ({
      chance,
      value,
      sources: [skillLine(name, 6, chance)],
    })
    /** opens the detail of the only row, and gives its lines */
    const opened = async (chance: PassiveChance) => {
      const w = chances([chance])
      await w.get('li button.value').trigger('click')
      return detail(w)
    }

    it('come before the passive skills, under the same title, with the text of the game', () => {
      expect(shown(chances([CRITICAL_STRIKE, PIERCE], [DODGE]))).toEqual([
        'Passive skills',
        '75% Chance of Critical Strike',
        '98% Chance to Pierce',
        'Dodge (level 7)42% chance',
      ])
    })

    it('have their title without any passive skill, and no title without any chance', () => {
      const w = chances([PIERCE])
      expect(shown(w)).toEqual(['Passive skills', '98% Chance to Pierce'])
      w.unmount()
      expect(shown(chances([]))).toEqual([])
    })

    it('open the detail of their rolls: the first one as usual, the next one as a part of the rest', async () => {
      const w = chances([CRITICAL_STRIKE])
      await w.get('li > *').trigger('mouseenter')
      expect(detail(w)).toEqual([
        ['Critical Strike (level 15)', '+63%'],
        ['Deadly Strike: 33% of the rest', '+12%'],
        ['Highlord’s Wrath', '33%'],
        ['Total', '75%'],
      ])
      // only the source of the second roll is set back: it does not add up with the other lines
      expect(w.findAll('.sources tr.part').map((tr) => tr.get('th').text())).toEqual(['Highlord’s Wrath'])
    })

    it('ask to show the item clicked in the pinned detail', async () => {
      const w = chances([CRITICAL_STRIKE])
      await w.get('li button.value').trigger('click')
      await w.get('.sources button.link').trigger('click')
      expect(w.emitted('pick')).toEqual([['Highlord’s Wrath']])
    })

    it('open an ordinary detail with a single roll, its cap included', async () => {
      expect(await opened(PIERCE)).toEqual([
        ['Pierce (level 8)', '+65%'],
        ['Razortail', '+33%'],
        ['Total', '98%'],
      ])
      const cap = { kind: 'cap' as const, name: null, pieces: null, itemId: null, value: -8 }
      const sources = [skillLine('Pierce', 10, 75), itemLine('Razortail', 33), cap]
      expect(await opened({ ...PIERCE, value: 100, rolls: [{ chance: 100, value: 100, sources }] })).toEqual([
        ['Pierce (level 10)', '+75%'],
        ['Razortail', '+33%'],
        ['Cap', '-8%'],
        ['Total', '100%'],
      ])
    })

    it('open the detail of a skill alone', async () => {
      expect(await opened({ ...critical(roll('Claw Mastery', 14)), value: 14 })).toEqual([
        ['Claw Mastery (level 6)', '+14%'],
        ['Total', '14%'],
      ])
    })

    it('name a next roll after its skills when they give it', async () => {
      const two = [skillLine('Mace Mastery', 6, 20), skillLine('Levitate', 2, 8)]
      const levitate = { chance: 28, value: 8, sources: two }
      const rolls = [roll('Critical Strike', 63), roll('Blade Mastery', 20, 7), levitate]
      expect(await opened({ ...critical(...rolls), value: 78 })).toEqual([
        ['Critical Strike (level 6)', '+63%'],
        ['Blade Mastery (level 6): 20% of the rest', '+7%'],
        ['Blade Mastery (level 6)', '20%'],
        ['Mace Mastery (level 6), Levitate (level 2): 28% of the rest', '+8%'],
        ['Mace Mastery (level 6)', '20%'],
        ['Levitate (level 2)', '8%'],
        ['Total', '78%'],
      ])
    })

    it('say which line is the one of the thrown weapons', () => {
      const thrown: PassiveChance = { ...critical(roll('Throwing Mastery', 19)), kind: 'thrownCriticalStrike' }
      expect(shown(chances([CRITICAL_STRIKE, thrown])).slice(1)).toEqual([
        '75% Chance of Critical Strike',
        '75% Chance of Critical Strike (thrown weapons)',
      ])
    })

    it('name the mastery of each of two critical strikes, not the skill that both have', () => {
      const both = roll('Critical Strike', 25)
      const items = { chance: 33, value: 12, sources: [itemLine('Highlord’s Wrath', 33)] }
      const sword = critical(both, roll('Blade Mastery', 19), items)
      const axe = critical(both, roll('Axe Mastery', 25), items)
      expect(shown(chances([sword, axe, PIERCE])).slice(1)).toEqual([
        '75% Chance of Critical Strike (Blade Mastery)',
        '75% Chance of Critical Strike (Axe Mastery)',
        '98% Chance to Pierce',
      ])
    })

    it('leave without a name one of two critical strikes whose skills are all in the other one', () => {
      const both = roll('Critical Strike', 25)
      expect(shown(chances([critical(both, roll('Blade Mastery', 19)), critical(both)])).slice(1)).toEqual([
        '75% Chance of Critical Strike (Blade Mastery)',
        '75% Chance of Critical Strike',
      ])
    })

    describe('of each of two weapons', () => {
      const GRIEF = { name: 'Grief', itemId: 'grief' }
      const BLADE = { name: 'Phase Blade', itemId: 'phase-blade' }
      const thrown: PassiveChance = { ...critical(roll('Throwing Mastery', 19)), kind: 'thrownCriticalStrike' }

      it('are named by their weapon, in the order received, whatever their skills', () => {
        const w = chances([
          { ...critical(roll('Blade Mastery', 19)), weapon: GRIEF },
          { ...critical(roll('Axe Mastery', 25)), weapon: BLADE },
          { ...thrown, weapon: GRIEF },
          { ...PIERCE, weapon: BLADE },
        ])
        expect(shown(w).slice(1)).toEqual([
          '75% Chance of Critical Strike (Grief)',
          '75% Chance of Critical Strike (Phase Blade)',
          '75% Chance of Critical Strike (thrown weapons, Grief)',
          '98% Chance to Pierce (Phase Blade)',
        ])
      })

      it('ask to show the weapon clicked, a click that does not open their detail', async () => {
        const w = chances([{ ...PIERCE, weapon: BLADE }])
        const name = w.get('.precision button.link')
        ;(name.element as HTMLElement).focus()
        await name.trigger('click')
        expect(w.emitted('pick')).toEqual([['phase-blade']])
        expect(w.find('.sources').exists()).toBe(false)
        // the row still opens its detail beside the name
        await w.get('li button.value').trigger('click')
        expect(w.find('.sources').exists()).toBe(true)
      })

      it('say in their detail which weapon has the chance, and only then', async () => {
        const w = chances([{ ...PIERCE, weapon: BLADE }, CRITICAL_STRIKE])
        const [pierce, strike] = w.findAll('li > *')
        await pierce!.trigger('mouseenter')
        expect(w.get('.sources caption').text()).toBe('Phase Blade')
        expect(detail(w).at(-1)).toEqual(['Total', '98%'])
        await pierce!.trigger('mouseleave')
        await strike!.trigger('mouseenter')
        expect(w.get('.sources').find('caption').exists()).toBe(false)
      })
    })

    it('name the game words in the language of the items, the sentences in the one of the interface', async () => {
      const chance: PassiveChance = { ...CRITICAL_STRIKE, kind: 'thrownCriticalStrike' }
      store.status = { language: 'fr', itemLanguage: 'en' } as Status
      expect(shown(chances([chance]))).toEqual([
        'Compétences passives',
        '75% Chance of Critical Strike (thrown weapons)',
      ])
      document.body.innerHTML = ''
      expect(await opened(chance)).toEqual([
        ['Critical Strike (niveau 15)', '+63 %'],
        ['Deadly Strike : 33 % du reste', '+12 %'],
        ['Highlord’s Wrath', '33 %'],
        ['Total', '75 %'],
      ])
      document.body.innerHTML = ''
      store.status = { language: 'en', itemLanguage: 'fr' } as Status
      expect(shown(chances([chance]))).toEqual(['Passive skills', '75% Chance of Critical Strike (armes lancées)'])
      document.body.innerHTML = ''
      expect((await opened(chance))[1]).toEqual(['Coup mortel: 33% of the rest', '+12%'])
    })
  })
})
