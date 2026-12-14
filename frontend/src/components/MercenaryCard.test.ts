import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { MercenaryInfo, Status } from '../api'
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
  dead: false,
  level: 94,
  experience: 1_250_000,
  levelExperience: 1_000_000,
  nextLevelExperience: 1_500_000,
}

const card = (over: Partial<MercenaryInfo> = {}) => mount(MercenaryCard, { props: { mercenary: { ...MERC, ...over } } })
type W = ReturnType<typeof card>
/** texte affiché, espaces (insécables compris) regroupés */
const text = (w: W, selector: string) => w.get(selector).text().replace(/\s+/g, ' ')
const bar = (w: W) => w.get('[role="progressbar"]')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('carte du mercenaire', () => {
  it("montre son nom, son type, son acte, l'icône de sa variante, sa difficulté et son niveau", () => {
    const w = card()
    expect(text(w, '.merc-name')).toBe('Hazade')
    expect(text(w, '.merc-kind')).toBe('Desert Mercenary · Act 2')
    const icon = w.get('.merc-hire img.skill-icon')
    expect(icon.attributes('src')).toBe(prayer)
    expect(icon.attributes('alt')).toBe('Prayer')
    expect(icon.attributes('title')).toBe('Prayer')
    expect(text(w, '.merc-hire')).toBe('· Nightmare')
    expect(text(w, '.merc-level')).toBe('Level 94')
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('omet une variante vide, et nomme chaque difficulté', () => {
    const w = card({ variant: '', variantSkill: '', difficulty: 1 })
    expect(text(w, '.merc-hire')).toBe('Normal')
    expect(w.find('.skill-icon').exists()).toBe(false)
    expect(text(card({ variant: '', variantSkill: '', difficulty: 3 }), '.merc-hire')).toBe('Hell')
  })

  it("écrit le nom de la variante quand sa compétence n'a pas d'icône", () => {
    const w = card({ variant: 'Jab', variantSkill: 'Jab' })
    expect(text(w, '.merc-hire')).toBe('Jab · Nightmare')
    expect(w.find('.skill-icon').exists()).toBe(false)
    expect(text(card({ variantSkill: '' }), '.merc-hire')).toBe('Prayer · Nightmare')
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
    expect(text(w, '.merc-kind')).toBe('Desert Mercenary · Acte 2')
    expect(text(w, '.merc-hire')).toBe('· Cauchemar')
    expect(w.get('.skill-icon').attributes('title')).toBe('Prayer')
    expect(text(w, '.merc-level')).toBe('Niveau 94')
    expect(w.get('.badge').text()).toBe('Mort')
    expect(bar(w).attributes('aria-label')).toBe('Expérience vers le niveau suivant')
    expect(text(w, '.xp-text')).toBe('Expérience : 1 250 000 (50 %)')
    expect(text(card({ nextLevelExperience: null }), '.xp-text')).toBe('Expérience : 1 250 000 (niveau maximum)')
  })
})
