/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, onTestFinished } from 'vitest'
import { nextTick } from 'vue'
import type { DescribedItem, ItemStatBadge, Status } from '../../../api'
import { CLASS_COLOR, CLASS_IMAGE } from '../../../classIcons'
import { store } from '../../../store'
import ItemBadges from './ItemBadges.vue'

function item(over: Partial<DescribedItem> = {}): DescribedItem {
  return { code: 'cm1', ethereal: false, sockets: 0, socketed: [], properties: [], ...over } as DescribedItem
}

/** a badge sent by the backend for the property of index `property` */
const stat = (s: ItemStatBadge['stat'], property: number, value: number, more: Partial<ItemStatBadge> = {}) =>
  ({ stat: s, property, value, ...more }) as ItemStatBadge

const badges = (it: DescribedItem) => mount(ItemBadges, { props: { item: it } }).findAll('.item-badge')

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
})

describe('status icons of an item', () => {
  it('shows no icon for an ordinary item', () => {
    const w = mount(ItemBadges, { props: { item: item({ code: 'hax' }) } })
    expect(w.get('.item-badges').findAll('.item-badge')).toHaveLength(0)
  })

  it('draws the ethereal state as a stroke alone, without tint nor text, with its name for screen readers', () => {
    const [b] = badges(item({ code: 'hax', ethereal: true }))
    expect(b.classes()).toEqual(['item-badge', 'badge-ethereal'])
    expect(b.attributes('title')).toBe('Ethereal')
    expect(b.attributes('aria-label')).toBe('Ethereal')
    expect(b.attributes('role')).toBe('img')
    expect(b.attributes('style')).toBeUndefined()
    expect(b.find('img').exists()).toBe(false)
    expect(b.find('.text').exists()).toBe(false)
    const paths = b.findAll('svg path')
    expect(paths.map((p) => p.attributes('d'))).toEqual([
      'M4 14 V7 a4 4 0 0 1 8 0 V14 l-2 -1.5 -2 1.5 -2 -1.5 Z',
      'M6.5 7.5 h0.01 M9.5 7.5 h0.01',
    ])
    expect(paths.map((p) => p.attributes('style'))).toEqual([undefined, undefined])
  })

  it('shows the number of sockets next to the icon, in French too', () => {
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    const [b] = badges(item({ code: 'hax', sockets: 4, socketed: [item(), item()] }))
    expect(b.get('.text').text()).toBe('4')
    expect(b.attributes('title')).toBe('4 châsses (2 remplies)')
  })

  it('follows the language of the items when it changes in the settings, not the one of the interface', async () => {
    const w = mount(ItemBadges, { props: { item: item({ sockets: 1, socketed: [item()] }) } })
    const texts = () => {
      const b = w.get('.badge-sockets')
      return [b.get('.words').text(), b.attributes('title'), b.attributes('aria-label')]
    }
    const english = ['socket', '1 socket (1 filled)', '1 socket (1 filled)']
    expect(texts()).toEqual(english)
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    await nextTick()
    expect(texts()).toEqual(english)
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    await nextTick()
    expect(texts()).toEqual(['châsse', '1 châsse (1 remplie)', '1 châsse (1 remplie)'])
  })

  it('writes the meaning of a mark in words after its number', () => {
    const [resist, ethereal, sockets] = badges(
      item({
        ethereal: true,
        sockets: 2,
        properties: ['Lightning Resist +11%'],
        badges: [stat('lightningResist', 0, 11)],
      }),
    )
    const written = (b: typeof resist) => b.findAll('span').map((part) => [part.classes()[0], part.text()])
    expect(written(resist)).toEqual([
      ['text', '11%'],
      ['words', 'lightning resist'],
    ])
    // the line of the game stays in the tooltip
    expect(resist.attributes('title')).toBe('Lightning Resist +11%')
    expect(written(ethereal)).toEqual([['words', 'Ethereal']])
    expect(written(sockets)).toEqual([
      ['text', '2'],
      ['words', 'sockets'],
    ])
  })

  it('tints a resistance with the colour of its element, icon and border', () => {
    const [b] = badges(item({ properties: ['Feuerwiderstand +11%'], badges: [stat('fireResist', 0, 11)] }))
    expect(b.classes()).toContain('badge-res-fire')
    expect(b.attributes('style')).toBe('color: #ff7a45;')
    expect(b.classes()).toContain('tinted')
    expect(b.get('.text').text()).toBe('11%')
    expect(b.findAll('svg path').map((p) => p.attributes('style'))).toEqual([undefined])
  })

  it('fills the quarters of the disc of all resistances, but not its circle', () => {
    const [b] = badges(item({ properties: ['Alle Widerstände +5'], badges: [stat('allResist', 0, 5)] }))
    expect(b.get('.text').text()).toBe('5%')
    expect(b.findAll('svg path').map((p) => p.attributes('style'))).toEqual([
      'fill: #ff7a45; stroke: none;',
      'fill: #7cc7ff; stroke: none;',
      'fill: #ffd84a; stroke: none;',
      'fill: #7fdc5c; stroke: none;',
      undefined,
    ])
  })

  it('shows the class icon of a grand charm of skills, bordered with its colour, instead of the drawing', () => {
    const [b] = badges(
      item({
        code: 'cm3',
        properties: ['+1 to Fire Skills (Sorceress Only)'],
        badges: [stat('skillTab', 0, 1, { classId: 1, text: '+1 to Fire Skills' })],
      }),
    )
    expect(b.classes()).toContain('badge-skilltab')
    // the image carries the tint: the badge keeps its own colours
    expect(b.attributes('style')).toBeUndefined()
    expect(b.classes()).not.toContain('tinted')
    const img = b.get('img.class-icon')
    expect(img.attributes('src')).toBe(CLASS_IMAGE[1])
    expect(img.attributes('alt')).toBe('')
    expect(img.attributes('style')).toBe(`border-color: ${CLASS_COLOR[1]};`)
    expect(b.find('svg').exists()).toBe(false)
    expect(b.get('.text').text()).toBe('+1 to Fire Skills')
    expect(b.find('.words').exists()).toBe(false)
    expect(b.attributes('title')).toBe('+1 to Fire Skills (Sorceress Only)')
  })

  // the red of the Warlock is a variable: no hexadecimal alpha can be appended to it
  it('tints a badge with a colour given by a variable, its border derived from the text', () => {
    const image = CLASS_IMAGE[7]
    onTestFinished(() => void (CLASS_IMAGE[7] = image))
    CLASS_IMAGE[7] = undefined
    const [b] = badges(
      item({
        code: 'cm3',
        properties: ['+1 to Chaos Skills (Warlock Only)'],
        badges: [stat('skillTab', 0, 1, { classId: 7, text: '+1 to Chaos Skills' })],
      }),
    )
    expect(b.attributes('style')).toBe('color: var(--game-red);')
    expect(b.classes()).toContain('tinted')
  })

  it('shows only the text of a grand charm of skills whose class is unknown', () => {
    const [b] = badges(
      item({
        code: 'cm3',
        properties: ['+1 to Fire Skills (Inconnue Only)'],
        badges: [stat('skillTab', 0, 1, { classId: 9, text: '+1 to Fire Skills' })],
      }),
    )
    expect(b.find('img').exists()).toBe(false)
    expect(b.find('svg').exists()).toBe(false)
    expect(b.get('.text').text()).toBe('+1 to Fire Skills (Inconnue Only)')
  })
})
