/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { store } from '../../../store'
import LayoutLegend from './LayoutLegend.vue'

type Props = { readOnly?: boolean; noWearer?: boolean }
/** entries of the legend: class of the sample, then the words */
const entries = (props: Props = {}) =>
  mount(LayoutLegend, { props })
    .findAll('.legend-row > :not(.legend-title, .help)')
    .map((entry) => [entry.get('[aria-hidden="true"]').classes()[0], entry.get('.words').text()])

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('legend of the grids', () => {
  it('explains every mark of a tile, in a legend row', () => {
    expect(mount(LayoutLegend).get('.legend-title').text()).toBe('Legend')
    expect(entries()).toEqual([
      ['unusable', 'Requirements not met'],
      ['favourite', 'Favourite'],
      ['buffer', 'In the buffer'],
      ['duplicate', 'Duplicate'],
    ])
  })

  it('leaves out, on a backup copy, the marks that its tiles never have', () => {
    expect(entries({ readOnly: true })).toEqual([
      ['unusable', 'Requirements not met'],
      ['duplicate', 'Duplicate'],
    ])
  })

  it('leaves out the unmet requirements where no one wears the items, as in a shared stash', () => {
    expect(entries({ noWearer: true }).map(([sample]) => sample)).toEqual(['favourite', 'buffer', 'duplicate'])
  })

  it('ends with the sentence that invites to click an item, on a backup copy too', () => {
    for (const readOnly of [false, true])
      expect(mount(LayoutLegend, { props: { readOnly } }).get('.help').text()).toBe(
        'Click an item to see its properties.',
      )
  })

  it('in French', () => {
    store.status = { language: 'fr' } as Status
    expect(mount(LayoutLegend).get('.help').text()).toBe('Cliquez sur un objet pour voir ses propriétés.')
    expect(entries().map(([, words]) => words)).toEqual([
      'Conditions non remplies',
      'Favori',
      'Dans le tampon',
      'Doublon',
    ])
  })
})
