import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import ExperienceBar from './ExperienceBar.vue'

type Props = { level: number; experience: number; levelExperience: number; nextLevelExperience: number | null }
/** niveau 94, à mi-chemin du niveau suivant */
const PROPS: Props = { level: 94, experience: 1_250_000, levelExperience: 1_000_000, nextLevelExperience: 1_500_000 }

const bar = (over: Partial<Props> = {}) => mount(ExperienceBar, { props: { ...PROPS, ...over } })
type W = ReturnType<typeof bar>
/** texte affiché, espaces (insécables compris) regroupés */
const text = (w: W, selector: string) => w.get(selector).text().replace(/\s+/g, ' ')
const progress = (w: W) => w.get('[role="progressbar"]')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("niveau et barre d'expérience", () => {
  it('montre le niveau', () => {
    expect(text(bar(), '.xp-level')).toBe('Level 94')
  })

  it("montre la progression vers le niveau suivant, arrondie à l'inférieur, et l'expérience", () => {
    const w = bar({ experience: 1_499_999 })
    expect(progress(w).attributes('aria-valuenow')).toBe('99')
    expect(progress(w).attributes('aria-valuemin')).toBe('0')
    expect(progress(w).attributes('aria-valuemax')).toBe('100')
    expect(progress(w).attributes('aria-label')).toBe('Experience towards the next level')
    expect(w.get('.xp-fill').attributes('style')).toBe('width: 99%;')
    expect(text(w, '.xp-text')).toBe('Experience: 1,499,999 (99%)')
    expect(bar().get('.xp-fill').attributes('style')).toBe('width: 50%;')
  })

  it('remplit la barre au niveau maximum', () => {
    const w = bar({ level: 99, nextLevelExperience: null })
    expect(progress(w).attributes('aria-valuenow')).toBe('100')
    expect(w.get('.xp-fill').attributes('style')).toBe('width: 100%;')
    expect(text(w, '.xp-text')).toBe('Experience: 1,250,000 (max level)')
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    expect(text(bar(), '.xp-level')).toBe('Niveau 94')
    expect(progress(bar()).attributes('aria-label')).toBe('Expérience vers le niveau suivant')
    expect(text(bar(), '.xp-text')).toBe('Expérience : 1 250 000 (50 %)')
    expect(text(bar({ nextLevelExperience: null }), '.xp-text')).toBe('Expérience : 1 250 000 (niveau maximum)')
  })
})
