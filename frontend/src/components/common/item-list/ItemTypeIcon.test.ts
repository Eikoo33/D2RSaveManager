/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import type { DescribedItem } from '../../../api'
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

describe('icon of the type of an item', () => {
  it('shows the real image of a described item, tinted by its quality, with its category as its hint', () => {
    const w = mount(ItemTypeIcon, { props: { item: item() } })
    const box = w.get('.type-icon')
    expect(box.classes()).toEqual(['type-icon', 'q-unique', 'tall'])
    expect(box.attributes('title')).toBe('Axe')
    expect(box.attributes('aria-label')).toBe('Axe')
    expect(box.attributes('role')).toBe('img')
    expect(w.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
    expect(w.find('svg').exists()).toBe(false)
  })

  it('grows with the height of the item in the inventory, 16 px per cell, or 13 px in the compact variant', () => {
    expect(mount(ItemTypeIcon, { props: { item: item() } }).get('.type-icon').attributes('style')).toBe('height: 48px;')
    const small = mount(ItemTypeIcon, { props: { item: item({ invHeight: 4 }), small: true } }).get('.type-icon')
    expect(small.attributes('style')).toBe('height: 52px;')
    expect(small.classes()).toEqual(['type-icon', 'q-unique', 'small', 'tall'])
  })

  it('keeps the size of the frame for an item of two cells of height or less, or of unknown height', () => {
    for (const invHeight of [2, null]) {
      const box = mount(ItemTypeIcon, { props: { item: item({ invHeight }) } }).get('.type-icon')
      expect(box.attributes('style')).toBeUndefined()
      expect(box.classes()).not.toContain('tall')
    }
  })

  it('takes the tint of the runewords rather than the one of the quality', () => {
    const box = mount(ItemTypeIcon, { props: { item: item({ quality: 'normal', runeword: true }) } }).get('.type-icon')
    expect(box.classes()).toContain('q-runeword')
  })

  it('draws the pictogram of the category without an image, from the code, the category and the quality', () => {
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

  it('shows the scroll of the misc items, in normal quality and without a label, for an unknown item', () => {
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
