import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { MercenaryInfo, SourceLine, Status } from '../api'
import { store } from '../store'
import prayer from '../assets/skills/prayer.png'
import MercenaryCard from './MercenaryCard.vue'

/** mercenaire de l'acte 2, niveau 94, à mi-chemin du niveau suivant */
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

/** mercenaire sans compétence de variante : niveau 0, sans détail */
const NO_SKILL_LEVEL = { variantSkillLevel: 0, variantSkillLevelWithItems: 0, variantSkillLevelSources: [] }
/** niveau 20 monté à 24 par les objets : deux objets et un bonus de set */
const RAISED: SourceLine[] = [
  { kind: 'base', name: null, pieces: null, itemId: null, value: 20 },
  { kind: 'item', name: 'Insight', pieces: null, itemId: null, value: 1 },
  { kind: 'item', name: 'Treachery', pieces: null, itemId: null, value: 2 },
  { kind: 'setBonus', name: 'Tal Rasha’s Wrappings', pieces: 2, itemId: null, value: 1 },
]

const card = (over: Partial<MercenaryInfo> = {}) => mount(MercenaryCard, { props: { mercenary: { ...MERC, ...over } } })
type W = ReturnType<typeof card>
/** texte affiché, espaces (insécables compris) regroupés */
const text = (w: W, selector: string) => w.get(selector).text().replace(/\s+/g, ' ')
const bar = (w: W) => w.get('[role="progressbar"]')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('carte du mercenaire', () => {
  it("montre son nom, son type, son acte et sa difficulté, l'icône de sa variante et son niveau", () => {
    const w = card()
    expect(text(w, '.merc-name')).toBe('Hazade')
    expect(text(w, '.merc-kind')).toBe('Desert Mercenary · Act 2 · Nightmare')
    const icon = w.get('.merc-hire img.skill-icon')
    expect(icon.attributes('src')).toBe(prayer)
    expect(icon.attributes('alt')).toBe('Prayer')
    expect(icon.attributes('title')).toBe('Prayer')
    expect(text(w, '.merc-hire')).toBe('lvl 20')
    expect(text(w, '.xp-level')).toBe('Level 94')
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('nomme chaque difficulté sur la ligne du type', () => {
    expect(text(card({ difficulty: 1 }), '.merc-kind')).toBe('Desert Mercenary · Act 2 · Normal')
    expect(text(card({ difficulty: 3 }), '.merc-kind')).toBe('Desert Mercenary · Act 2 · Hell')
  })

  it("omet la ligne d'embauche sans variante ni niveau de compétence", () => {
    const w = card({ variant: '', variantSkill: '', ...NO_SKILL_LEVEL })
    expect(w.find('.merc-hire').exists()).toBe(false)
    expect(w.find('.skill-icon').exists()).toBe(false)
    expect(text(card({ variant: '', variantSkill: '' }), '.merc-hire')).toBe('lvl 20')
  })

  it("écrit le nom de la variante quand sa compétence n'a pas d'icône", () => {
    const w = card({ variant: 'Not A Skill', variantSkill: 'Not A Skill' })
    expect(text(w, '.merc-hire')).toBe('Not A Skill lvl 20')
    expect(w.find('.skill-icon').exists()).toBe(false)
    expect(text(card({ variantSkill: '', ...NO_SKILL_LEVEL }), '.merc-hire')).toBe('Prayer')
  })

  it('montre le niveau de la compétence de variante, en bleu quand les objets le montent', () => {
    const level = card().get('.skill-level')
    expect(level.classes()).not.toContain('raised')
    expect(level.classes()).toContain('detailed')
    const raised = card({ variantSkillLevelWithItems: 24, variantSkillLevelSources: RAISED }).get('.skill-level')
    expect(raised.text()).toBe('lvl 24')
    expect(raised.classes()).toContain('raised')
  })

  it('détaille au survol le niveau de la compétence par source, total compris', async () => {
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

  it("ne montre aucun niveau sans compétence de variante", () => {
    expect(card({ variantSkill: '', ...NO_SKILL_LEVEL }).find('.skill-level').exists()).toBe(false)
  })

  it('signale un mercenaire mort', () => {
    const badge = card({ dead: true }).get('.badge')
    expect(badge.classes()).toContain('dead')
    expect(badge.text()).toBe('Dead')
  })

  it("montre la progression vers le niveau suivant, arrondie à l'inférieur, et l'expérience", () => {
    const w = card({ experience: 1_499_999 })
    expect(bar(w).attributes('aria-valuenow')).toBe('99')
    expect(bar(w).attributes('aria-valuemin')).toBe('0')
    expect(bar(w).attributes('aria-valuemax')).toBe('100')
    expect(bar(w).attributes('aria-label')).toBe('Experience towards the next level')
    expect(w.get('.xp-fill').attributes('style')).toBe('width: 99%;')
    expect(text(w, '.xp-text')).toBe('Experience: 1,499,999 (99%)')
    expect(card().get('.xp-fill').attributes('style')).toBe('width: 50%;')
  })

  it('remplit la barre au niveau maximum', () => {
    const w = card({ level: 98, nextLevelExperience: null })
    expect(bar(w).attributes('aria-valuenow')).toBe('100')
    expect(w.get('.xp-fill').attributes('style')).toBe('width: 100%;')
    expect(text(w, '.xp-text')).toBe('Experience: 1,250,000 (max level)')
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    const w = card({ dead: true })
    expect(text(w, '.merc-kind')).toBe('Desert Mercenary · Acte 2 · Cauchemar')
    expect(text(w, '.merc-hire')).toBe('niv. 20')
    expect(w.get('.skill-icon').attributes('title')).toBe('Prayer')
    expect(text(w, '.xp-level')).toBe('Niveau 94')
    expect(w.get('.badge').text()).toBe('Mort')
    expect(bar(w).attributes('aria-label')).toBe('Expérience vers le niveau suivant')
    expect(text(w, '.xp-text')).toBe('Expérience : 1 250 000 (50 %)')
    expect(text(card({ nextLevelExperience: null }), '.xp-text')).toBe('Expérience : 1 250 000 (niveau maximum)')
  })
})
