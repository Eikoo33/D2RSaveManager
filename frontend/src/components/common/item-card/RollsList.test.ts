/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, RolledValue, Status } from '../../../api'
import { store } from '../../../store'
import RollsList from './RollsList.vue'

beforeEach(() => {
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
})

const roll = (over: Partial<RolledValue>): RolledValue => ({
  place: 'properties',
  value: 35,
  min: 30,
  max: 50,
  inRange: true,
  ...over,
})
const show = (...rolls: RolledValue[]) =>
  mount(RollsList, {
    props: {
      item: { properties: ['35% Better Chance of Getting Magic Items'], setBonuses: [], rolls } as unknown as DescribedItem,
    },
  })

describe('rolls of an item', () => {
  it('give their text, their value and the two ends of their range', () => {
    const w = show(roll({ line: 0 }), roll({ value: -70, min: -90, max: -70, text: '-70% Target Defense' }))
    expect(w.findAll('li').map((li) => li.findAll('.text, .value, .ends').map((e) => e.text()))).toEqual([
      ['35% Better Chance of Getting Magic Items', '35', '30–50'],
      ['-70% Target Defense', '-70', '-90 – -70'],
    ])
  })

  it('draw their place in their range', () => {
    const w = show(roll({ line: 0 }), roll({ line: 0, value: 50 }))
    expect(w.findAll('.track > .fill').map((bar) => (bar.element as HTMLElement).style.width)).toEqual(['25%', '100%'])
  })

  it.each([
    ['en', 'out of range', 'Outside the current range of the game.'],
    ['fr', 'hors plage', 'Hors de la plage actuelle du jeu.'],
  ])('say in the language of the items (%s) that a value is out of its range', (itemLanguage, label, help) => {
    store.status = { language: itemLanguage === 'en' ? 'fr' : 'en', itemLanguage } as Status
    const w = show(roll({ line: 0, value: 207, min: 250, max: 300, inRange: false }))
    expect(w.findAll('.figures > *').map((e) => e.text())).toEqual([label, '207', '250–300'])
    expect(w.get('.mark').attributes('title')).toBe(help)
    expect(w.find('.track').exists()).toBe(false)
  })

  it('say that a property is missing: its text gives the lowest value, not one of the item', () => {
    const w = show(roll({ value: null, min: 2, max: 5, inRange: false, text: '+2 to Zeal (Paladin Only)' }))
    expect(w.get('.text').text()).toBe('+2 to Zeal (Paladin Only)')
    expect(w.findAll('.figures > *').map((e) => e.text())).toEqual(['missing', '2–5'])
    expect(w.get('.mark').attributes('title')).toBe('The item does not have this property.')
    expect(w.get('li').classes()).toContain('missing')
  })

  it('name the number of sockets, which has no text of the game', () => {
    expect(show(roll({ place: 'sockets', value: 3, min: 2, max: 5 })).get('.text').text()).toBe('Sockets')
  })
})
