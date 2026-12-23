import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { CollectionGroup, CollectionView, Status } from '../api'
import { store } from '../store'
import CollectionStats from './CollectionStats.vue'

/** category of the wall, without a subgroup nor an entry */
const category = (key: string, label: string, total: number, found = 0): CollectionGroup => ({
  key,
  label,
  found,
  total,
  groups: [],
  entries: [],
})

/** 7 December 2026, 3:04 PM, local time */
const AT = new Date(2026, 11, 7, 15, 4).getTime()

/** started collection of the mode shown */
function view(over: Partial<CollectionView> = {}): CollectionView {
  return {
    gameMode: { gameKind: 'rotw', hardcore: false },
    state: 'started',
    startedAt: AT,
    found: 687,
    total: 688,
    novelties: 0,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: [
      category('uniques', 'Uniques', 421, 420),
      category('setItems', 'Set items', 159, 159),
      category('runes', 'Runes', 33, 33),
      category('runewords', 'Runewords', 75, 75),
    ],
    lastFinds: [],
    progress: [],
    ...over,
  }
}

const stats = (v: CollectionView) => mount(CollectionStats, { props: { view: v } })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('summary of the collection', () => {
  it('tells what is found out of the total, its percentage rounded down and its bar', () => {
    const w = stats(view())
    expect(w.get('.found').text()).toBe('687 / 688 found (99%)')
    const bar = w.get('.summary > [role="progressbar"]')
    expect(bar.attributes('aria-label')).toBe('Collection')
    expect(bar.attributes('aria-valuenow')).toBe('99')
    expect(bar.get('.fill').attributes('style')).toBe('width: 99%;')
    expect(bar.classes()).not.toContain('complete')
  })

  it('has a bar per category: label, count, percentage', () => {
    const w = stats(view())
    const rows = w.findAll('.categories li')
    expect(rows.map((r) => [r.get('.label').text(), r.get('.count').text(), r.get('.percent').text()])).toEqual([
      ['Uniques', '420 / 421', '99%'],
      ['Set items', '159 / 159', '100%'],
      ['Runes', '33 / 33', '100%'],
      ['Runewords', '75 / 75', '100%'],
    ])
    expect(rows[1].get('[role="progressbar"]').attributes('aria-label')).toBe('Set items')
  })

  it('shows 100%: the bar and the percentage are marked complete', () => {
    const w = stats(view({ found: 688 }))
    expect(w.get('.summary > [role="progressbar"]').classes()).toContain('complete')
    const rows = w.findAll('.categories li')
    expect(rows[0].classes()).not.toContain('complete')
    expect(rows[1].classes()).toContain('complete')
    expect(rows[1].get('[role="progressbar"]').classes()).toContain('complete')
  })

  it('gives 0%, never complete, when there is nothing to find', () => {
    const w = stats(view({ found: 0, total: 0, categories: [category('runes', 'Runes', 0)] }))
    expect(w.get('.found').text()).toBe('0 / 0 found (0%)')
    expect(w.get('.categories .percent').text()).toBe('0%')
    expect(w.find('.complete').exists()).toBe(false)
  })

  it('writes "< 1%", never 0%, for finds under 1%', () => {
    const w = stats(view({ found: 3, total: 688, categories: [category('setItems', 'Set items', 135, 1)] }))
    expect(w.get('.found').text()).toBe('3 / 688 found (< 1%)')
    expect(w.get('.categories .percent').text()).toBe('< 1%')
    store.status!.language = 'fr'
    const fr = stats(view({ found: 3, total: 688, categories: [category('setItems', 'Set items', 135, 1)] }))
    expect(fr.get('.found').text()).toBe('3 / 688 trouvés (< 1 %)')
    expect(fr.get('.categories .percent').text()).toBe('< 1 %')
  })

  it('writes the numbers in the format of the language in French', () => {
    store.status!.language = 'fr'
    const w = stats(view({ found: 1000, total: 1000, categories: [category('uniques', 'Uniques', 1421, 1421)] }))
    expect(w.get('.found').text()).toBe('1\u202f000 / 1\u202f000 trouvés (100 %)')
    expect(w.get('.categories .count').text()).toBe('1\u202f421 / 1\u202f421')
    expect(w.get('.categories .percent').text()).toBe('100 %')
  })
})

describe('last finds of the collection', () => {
  it('come in the order received: name, date and time, origin, source when there is one', () => {
    const w = stats(
      view({
        lastFinds: [
          { key: 'unique:120', name: 'Shako', foundAt: AT, origin: 'chronicle', source: 'Baal' },
          { key: 'set:3', name: 'Tal Rasha’s Guardianship', foundAt: AT, origin: 'scan', source: null },
          { key: 'rune:r33', name: 'Zod Rune', foundAt: AT, origin: 'foundBefore', source: null },
          { key: 'runeword:Enigma', name: 'Enigma', foundAt: AT, origin: 'chronicle', source: null },
        ],
      }),
    )
    expect(w.get('.recent h3').text()).toBe('Last finds')
    const rows = w.findAll('.last-finds li')
    expect(rows.map((r) => r.get('.name').text())).toEqual(['Shako', 'Tal Rasha’s Guardianship', 'Zod Rune', 'Enigma'])
    expect(rows.map((r) => r.get('time').text())).toEqual(Array(4).fill('12/07/2026, 03:04 PM'))
    expect(rows.map((r) => r.get('.origin').text())).toEqual(['Chronicle', 'Scan', 'Found before', 'Chronicle'])
    expect(rows.map((r) => r.find('.source').exists())).toEqual([true, false, false, false])
    expect(rows[0].get('.source').text()).toBe('Baal')
  })

  it('write their name in the colour of its kind, as in the game', () => {
    const w = stats(
      view({
        lastFinds: [
          { key: 'unique:1', name: 'a', foundAt: AT, origin: 'scan', source: null },
          { key: 'set:1', name: 'b', foundAt: AT, origin: 'scan', source: null },
          { key: 'rune:r01', name: 'c', foundAt: AT, origin: 'scan', source: null },
          { key: 'runeword:Spirit', name: 'd', foundAt: AT, origin: 'scan', source: null },
        ],
      }),
    )
    expect(w.findAll('.last-finds .name').map((n) => n.classes())).toEqual([
      ['name', 'q-unique'],
      ['name', 'q-set'],
      ['name', 'q-rune'],
      ['name', 'q-runeword'],
    ])
  })

  it('give way to a short sentence when there is no find', () => {
    const w = stats(view())
    expect(w.find('.last-finds').exists()).toBe(false)
    expect(w.get('.no-finds').text()).toBe('No find yet.')
  })

  it('follows the language of the interface', () => {
    store.status!.language = 'fr'
    const w = stats(view())
    expect(w.get('.recent h3').text()).toBe('Dernières trouvailles')
    expect(w.get('.no-finds').text()).toBe("Aucune trouvaille pour l'instant.")
  })
})

describe('progress of the collection', () => {
  it('is drawn by the chart, on the total of the collection', () => {
    const w = stats(view({ progress: [{ date: '2026-12-01', found: 344 }] }))
    expect(w.get('.progress h3').text()).toBe('Progress')
    expect(w.get('.progress svg').attributes('aria-label')).toBe('On 12/01/2026: 344 / 688 found')
  })

  it('follows the language of the interface', () => {
    store.status!.language = 'fr'
    expect(stats(view()).get('.progress h3').text()).toBe('Progression')
  })
})
