import { describe, expect, it } from 'vitest'
import { CLASS_ABBR, CLASS_IMAGE, classColor, classIndexFromName } from './classIcons'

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

describe('images et abréviations', () => {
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

  it('abrège le Nécromancien et le Démoniste selon la langue', () => {
    expect([CLASS_ABBR.en[2], CLASS_ABBR.en[7]]).toEqual(['Ne', 'Wa'])
    expect([CLASS_ABBR.fr[2], CLASS_ABBR.fr[7]]).toEqual(['Né', 'Dé'])
  })
})

describe('classe nommée', () => {
  it('reconnaît les noms anglais et français, sans accents ni casse ni espaces autour', () => {
    expect(classIndexFromName('Amazon')).toBe(0)
    expect(classIndexFromName('Sorceress')).toBe(1)
    expect(classIndexFromName('Sorcière')).toBe(1)
    expect(classIndexFromName('  NÉCROMANCIEN ')).toBe(2)
    expect(classIndexFromName('Paladin')).toBe(3)
    expect(classIndexFromName('Barbare')).toBe(4)
    expect(classIndexFromName('Druidesse')).toBe(5)
    expect(classIndexFromName('Assassin')).toBe(6)
    expect(classIndexFromName('Warlock')).toBe(7)
    expect(classIndexFromName('Démoniste')).toBe(7)
  })

  it('renvoie -1 pour un nom qui ne commence par aucune classe', () => {
    expect(classIndexFromName('Mule')).toBe(-1)
    expect(classIndexFromName('')).toBe(-1)
  })
})
