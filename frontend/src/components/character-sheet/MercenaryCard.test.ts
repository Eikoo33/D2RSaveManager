/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { MercenaryInfo, SourceLine, Status } from '../../api'
import { store } from '../../store'
import prayer from '../../assets/skills/prayer.png'
import MercenaryCard from './MercenaryCard.vue'

/** mercenary of act 2, level 94, halfway to the next level */
const MERC: MercenaryInfo = {
  name: 'Hazade',
  kind: 'Desert Mercenary',
  act: 2,
  difficulty: 2,
  variant: 'Prayer',
  variantSkill: 'Prayer',
  variantSkillLevel: 20,
  variantSkillLevelWithItems: 20,
  variantSkillLevelSources: [{ kind: 'base', name: null, pieces: null, itemId: null, value: 20 }],
  auras: [],
  dead: false,
  level: 94,
  experience: 1_250_000,
  levelExperience: 1_000_000,
  nextLevelExperience: 1_500_000,
}

/** mercenary without a variant skill: level 0, without a detail */
const NO_SKILL_LEVEL = { variantSkillLevel: 0, variantSkillLevelWithItems: 0, variantSkillLevelSources: [] }
/** level 20 raised to 24 by the items: two items and a set bonus */
const RAISED: SourceLine[] = [
  { kind: 'base', name: null, pieces: null, itemId: null, value: 20 },
  { kind: 'item', name: 'Insight', pieces: null, itemId: null, value: 1 },
  { kind: 'item', name: 'Treachery', pieces: null, itemId: null, value: 2 },
  { kind: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 2, itemId: null, value: 1 },
]

const card = (over: Partial<MercenaryInfo> = {}) => mount(MercenaryCard, { props: { mercenary: { ...MERC, ...over } } })
type W = ReturnType<typeof card>
/** text shown, spaces (no-break ones included) collapsed */
const text = (w: W, selector: string) => w.get(selector).text().replace(/\s+/g, ' ')
const bar = (w: W) => w.get('[role="progressbar"]')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('mercenary card', () => {
  it('shows its name, its type, its act and its difficulty, the icon and the name of its variant, its level', () => {
    const w = card()
    expect(text(w, '.merc-name')).toBe('Hazade')
    expect(text(w, '.merc-kind')).toBe('Desert Mercenary · Act 2 · Nightmare')
    const icon = w.get('.merc-hire img.skill-icon')
    expect(icon.attributes('src')).toBe(prayer)
    // the name is written next to it
    expect(icon.attributes('alt')).toBe('')
    expect(icon.element.nextElementSibling!.textContent).toBe('Prayer')
    expect(text(w, '.merc-hire')).toBe('Prayer lvl 20')
    expect(text(w, '.xp-level')).toBe('Level 94')
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('names each difficulty on the line of the type', () => {
    expect(text(card({ difficulty: 1 }), '.merc-kind')).toBe('Desert Mercenary · Act 2 · Normal')
    expect(text(card({ difficulty: 3 }), '.merc-kind')).toBe('Desert Mercenary · Act 2 · Hell')
  })

  it('leaves out the line of hire without a variant nor a skill level', () => {
    const w = card({ variant: '', variantSkill: '', ...NO_SKILL_LEVEL })
    expect(w.find('.merc-hire').exists()).toBe(false)
    expect(w.find('.skill-icon').exists()).toBe(false)
    expect(text(card({ variant: '', variantSkill: '' }), '.merc-hire')).toBe('lvl 20')
  })

  it('writes only the name of the variant when its skill has no icon', () => {
    const w = card({ variant: 'Not A Skill', variantSkill: 'Not A Skill' })
    expect(text(w, '.merc-hire')).toBe('Not A Skill lvl 20')
    expect(w.find('.skill-icon').exists()).toBe(false)
    expect(text(card({ variantSkill: '', ...NO_SKILL_LEVEL }), '.merc-hire')).toBe('Prayer')
  })

  it('shows the level of the variant skill, in blue when the items raise it', () => {
    const level = card().get('.skill-level')
    expect(level.classes()).not.toContain('raised')
    expect(level.classes()).toContain('detailed')
    const raised = card({ variantSkillLevelWithItems: 24, variantSkillLevelSources: RAISED }).get('.skill-level')
    expect(raised.text()).toBe('lvl 24')
    expect(raised.classes()).toContain('raised')
  })

  it('details the level of the skill by source on hover, total included', async () => {
    const w = card({ variantSkillLevelWithItems: 24, variantSkillLevelSources: RAISED })
    expect(w.find('[role="tooltip"]').exists()).toBe(false)
    await w.get('.skill-level').trigger('mouseenter')
    const rows = w.findAll('[role="tooltip"] tr').map((r) => r.findAll('th, td').map((c) => c.text()))
    expect(rows).toEqual([
      ['Base', '20'],
      ['Insight', '+1'],
      ['Treachery', '+2'],
      ['Tal Rasha’s Wrappings (2 pieces)', '+1'],
      ['Total', '24'],
    ])
    await w.get('.skill-level').trigger('mouseleave')
    expect(w.find('[role="tooltip"]').exists()).toBe(false)
  })

  it('pins the detail of the level with the focus, and asks to show the item clicked in it', async () => {
    const sources = RAISED.map((l) => (l.name === 'Insight' ? { ...l, itemId: 'insight' } : l))
    const w = card({ variantSkillLevelWithItems: 24, variantSkillLevelSources: sources })
    const level = w.get('.skill-level button.value')
    expect(level.text()).toBe('lvl 24')
    await level.trigger('focusin')
    const link = w.get('.sources button.link')
    expect(link.text()).toBe('Insight')
    await link.trigger('click')
    expect(w.emitted('pick')).toEqual([['insight']])
  })

  it('shows no level without a variant skill', () => {
    expect(card({ variantSkill: '', ...NO_SKILL_LEVEL }).find('.skill-level').exists()).toBe(false)
  })

  it('marks a dead mercenary', () => {
    const badge = card({ dead: true }).get('.badge')
    expect(badge.classes()).toContain('dead')
    expect(badge.text()).toBe('Dead')
  })

  it('shows the progress towards the next level, rounded down, and the experience', () => {
    const w = card({ experience: 1_499_999 })
    expect(bar(w).attributes('aria-valuenow')).toBe('99')
    expect(bar(w).attributes('aria-valuemin')).toBe('0')
    expect(bar(w).attributes('aria-valuemax')).toBe('100')
    expect(bar(w).attributes('aria-label')).toBe('Experience towards the next level')
    expect(w.get('.xp-fill').attributes('style')).toBe('width: 99%;')
    expect(text(w, '.xp-text')).toBe('Experience: 1,499,999 (99%)')
    expect(card().get('.xp-fill').attributes('style')).toBe('width: 50%;')
  })

  it('fills the bar at the maximum level', () => {
    const w = card({ level: 98, nextLevelExperience: null })
    expect(bar(w).attributes('aria-valuenow')).toBe('100')
    expect(w.get('.xp-fill').attributes('style')).toBe('width: 100%;')
    expect(text(w, '.xp-text')).toBe('Experience: 1,250,000 (max level)')
  })

  it('in French', () => {
    store.status = { language: 'fr' } as Status
    const w = card({ dead: true })
    expect(text(w, '.merc-kind')).toBe('Desert Mercenary · Acte 2 · Cauchemar')
    expect(text(w, '.merc-hire')).toBe('Prayer niv. 20')
    expect(text(w, '.xp-level')).toBe('Niveau 94')
    expect(w.get('.badge').text()).toBe('Mort')
    expect(bar(w).attributes('aria-label')).toBe('Expérience vers le niveau suivant')
    expect(text(w, '.xp-text')).toBe('Expérience : 1 250 000 (50 %)')
    expect(text(card({ nextLevelExperience: null }), '.xp-text')).toBe('Expérience : 1 250 000 (niveau maximum)')
  })
})
