/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { AdvancedStatLine, PassiveSkill, Status } from '../../../api'
import { advancedLine, skillLine } from '../../../statValues.fixture'
import { store } from '../../../store'
import AdvancedStats from './AdvancedStats.vue'

const panel = (lines: AdvancedStatLine[], withSkills?: AdvancedStatLine[], passiveSkills?: PassiveSkill[]) =>
  mount(AdvancedStats, { props: { lines, withSkills, passiveSkills }, attachTo: document.body })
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

  describe('passive skills', () => {
    const DODGE: PassiveSkill = { skillId: 13, name: 'Dodge', level: 7, lines: ['42% chance'] }
    const THROWING: PassiveSkill = {
      skillId: 134,
      name: 'Throwing Mastery',
      level: 6,
      lines: ['19% Chance of Critical Strike', '30% Chance to Pierce'],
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
        ['Throwing Mastery (level 6)', '19% Chance of Critical Strike', '30% Chance to Pierce'],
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
})
