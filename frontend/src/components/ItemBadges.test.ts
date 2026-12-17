import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemStatBadge, Status } from '../api'
import { CLASS_COLOR, CLASS_IMAGE } from '../classIcons'
import { store } from '../store'
import ItemBadges from './ItemBadges.vue'

function item(over: Partial<DescribedItem> = {}): DescribedItem {
  return { code: 'cm1', ethereal: false, sockets: 0, socketed: [], properties: [], ...over } as DescribedItem
}

/** un badge envoyé par le backend pour la propriété d'indice `property` */
const stat = (s: ItemStatBadge['stat'], property: number, value: number, more: Partial<ItemStatBadge> = {}) =>
  ({ stat: s, property, value, ...more }) as ItemStatBadge

const badges = (it: DescribedItem) => mount(ItemBadges, { props: { item: it } }).findAll('.item-badge')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("icônes d'état d'un objet", () => {
  it("n'affiche aucune icône pour un objet ordinaire", () => {
    const w = mount(ItemBadges, { props: { item: item({ code: 'hax' }) } })
    expect(w.get('.item-badges').findAll('.item-badge')).toHaveLength(0)
  })

  it("dessine l'état éthéré en trait seul, sans teinte ni texte, avec son nom pour les lecteurs d'écran", () => {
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

  it("affiche le nombre de châsses à côté de l'icône, en français aussi", () => {
    store.status = { language: 'fr' } as Status
    const [b] = badges(item({ code: 'hax', sockets: 4, socketed: [item(), item()] }))
    expect(b.get('.text').text()).toBe('4')
    expect(b.attributes('title')).toBe('4 châsses (2 remplies)')
  })

  it('teinte une résistance de la couleur de son élément, icône et bordure', () => {
    const [b] = badges(item({ properties: ['Feuerwiderstand +11%'], badges: [stat('fireResist', 0, 11)] }))
    expect(b.classes()).toContain('badge-res-fire')
    expect(b.attributes('style')).toBe('color: #ff7a45; border-color: #ff7a4566;')
    expect(b.get('.text').text()).toBe('11%')
    expect(b.findAll('svg path').map((p) => p.attributes('style'))).toEqual([undefined])
  })

  it('remplit les quarts du disque des toutes résistances, mais pas son cercle', () => {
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

  it("montre l'icône de la classe d'un grand charme de compétences, bordée de sa couleur, à la place du tracé", () => {
    const [b] = badges(
      item({
        code: 'cm3',
        properties: ['+1 to Fire Skills (Sorceress Only)'],
        badges: [stat('skillTab', 0, 1, { classId: 1, text: '+1 to Fire Skills' })],
      }),
    )
    expect(b.classes()).toContain('badge-skilltab')
    // l'image porte la teinte : le badge garde ses couleurs
    expect(b.attributes('style')).toBeUndefined()
    const img = b.get('img.class-icon')
    expect(img.attributes('src')).toBe(CLASS_IMAGE[1])
    expect(img.attributes('alt')).toBe('')
    expect(img.attributes('style')).toBe(`border-color: ${CLASS_COLOR[1]};`)
    expect(b.find('svg').exists()).toBe(false)
    expect(b.get('.text').text()).toBe('+1 to Fire Skills')
    expect(b.attributes('title')).toBe('+1 to Fire Skills (Sorceress Only)')
  })

  it("n'affiche que le texte d'un grand charme de compétences dont la classe est inconnue", () => {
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
