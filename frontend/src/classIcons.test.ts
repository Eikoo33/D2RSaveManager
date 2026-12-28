/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { CLASS_IMAGE, classColor } from './classIcons'

describe('class colours', () => {
  it('gives the colour of each known class', () => {
    expect(classColor(0)).toBe('#d9b04e')
    expect(classColor(1)).toBe('#6fa8ff')
    expect(classColor(7)).toBe('var(--game-red)')
  })

  it('keeps the gold for an unknown class', () => {
    expect(classColor(8)).toBe('var(--gold)')
    expect(classColor(-1)).toBe('var(--gold)')
  })
})

describe('images', () => {
  it('gives each class the image of its name, in the order of the game', () => {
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
