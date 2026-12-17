import { describe, expect, it } from 'vitest'
import { CLASS_IMAGE, classColor } from './classIcons'

describe('couleur des classes', () => {
  it('donne la teinte de chaque classe connue', () => {
    expect(classColor(0)).toBe('#d9b04e')
    expect(classColor(1)).toBe('#6fa8ff')
    expect(classColor(7)).toBe('#e0574f')
  })

  it("garde l'or pour une classe inconnue", () => {
    expect(classColor(8)).toBe('var(--gold)')
    expect(classColor(-1)).toBe('var(--gold)')
  })
})

describe('images', () => {
  it("associe à chaque classe l'image de son nom, dans l'ordre du jeu", () => {
    const files = CLASS_IMAGE.map((url) => url?.split('/').pop())
    expect(files).toEqual([
      'amazon.webp',
      'sorceress.webp',
      'necromancer.webp',
      'paladin.webp',
      'barbarian.webp',
      'druid.webp',
      'assassin.webp',
      'warlock.webp',
    ])
  })
})
