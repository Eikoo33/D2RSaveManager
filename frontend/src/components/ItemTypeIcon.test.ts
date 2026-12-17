import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import type { DescribedItem } from '../api'
import ItemTypeIcon from './ItemTypeIcon.vue'

function item(over: Partial<DescribedItem> = {}): DescribedItem {
  return {
    code: 'hax',
    category: 'weap',
    categoryLabel: 'Axe',
    quality: 'unique',
    runeword: false,
    invHeight: 3,
    ...over,
  } as DescribedItem
}

describe("icône du type d'objet", () => {
  it("montre l'image réelle d'un objet décrit, teintée par sa qualité, avec sa catégorie en infobulle", () => {
    const w = mount(ItemTypeIcon, { props: { item: item() } })
    const box = w.get('.type-icon')
    expect(box.classes()).toEqual(['type-icon', 'q-unique', 'tall'])
    expect(box.attributes('title')).toBe('Axe')
    expect(box.attributes('aria-label')).toBe('Axe')
    expect(box.attributes('role')).toBe('img')
    expect(w.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
    expect(w.find('svg').exists()).toBe(false)
  })

  it("grandit avec la hauteur de l'objet dans l'inventaire, en 16 px par case, ou 13 px en variante compacte", () => {
    expect(mount(ItemTypeIcon, { props: { item: item() } }).get('.type-icon').attributes('style')).toBe('height: 48px;')
    const small = mount(ItemTypeIcon, { props: { item: item({ invHeight: 4 }), small: true } }).get('.type-icon')
    expect(small.attributes('style')).toBe('height: 52px;')
    expect(small.classes()).toEqual(['type-icon', 'q-unique', 'small', 'tall'])
  })

  it('garde la taille du cadre pour un objet de deux cases de haut ou moins, ou de hauteur inconnue', () => {
    for (const invHeight of [2, null]) {
      const box = mount(ItemTypeIcon, { props: { item: item({ invHeight }) } }).get('.type-icon')
      expect(box.attributes('style')).toBeUndefined()
      expect(box.classes()).not.toContain('tall')
    }
  })

  it('prend la teinte des mots runiques plutôt que celle de la qualité', () => {
    const box = mount(ItemTypeIcon, { props: { item: item({ quality: 'normal', runeword: true }) } }).get('.type-icon')
    expect(box.classes()).toContain('q-runeword')
  })

  it('dessine le pictogramme de la catégorie sans image, à partir du code, de la catégorie et de la qualité', () => {
    const w = mount(ItemTypeIcon, { props: { code: 'zzz', category: 'ring', categoryLabel: 'Ring', quality: 'set' } })
    const box = w.get('.type-icon')
    expect(box.classes()).toEqual(['type-icon', 'q-set'])
    expect(box.attributes('title')).toBe('Ring')
    expect(box.attributes('style')).toBeUndefined()
    expect(w.find('img').exists()).toBe(false)
    expect(w.findAll('svg path').map((p) => p.attributes('d'))).toEqual([
      'M12 9 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z',
      'M10 9.4 l2 -4.4 2 4.4',
    ])
  })

  it("montre l'image propre d'un unique sans l'objet décrit, d'après ses indices (instantané d'un favori)", () => {
    const w = mount(ItemTypeIcon, { props: { code: 'hax', category: 'weap', quality: 'unique', hints: { uniqueId: 0 } } })
    expect(w.get('img').attributes('src')).toMatch(/\/uniques\/thegnasher\.png$/)
  })

  it("montre le parchemin des objets divers, en qualité normale, sans libellé, sans rien savoir de l'objet", () => {
    const w = mount(ItemTypeIcon)
    const box = w.get('.type-icon')
    expect(box.classes()).toEqual(['type-icon', 'q-normal'])
    expect(box.attributes('title')).toBe('')
    expect(w.findAll('svg path').map((p) => p.attributes('d'))).toEqual([
      'M6 5 h11 a2 2 0 0 1 0 4 h-1 v10 h-10 a2 2 0 0 1 0 -4 h1 Z',
      'M9 10 h4',
      'M9 13 h4',
    ])
  })
})
