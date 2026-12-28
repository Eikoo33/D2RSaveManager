/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { CollectionGroup, CollectionView, Status } from '../../api'
import { store } from '../../store'
import CollectionSummary from './CollectionSummary.vue'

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

const summary = (v: CollectionView) => mount(CollectionSummary, { props: { view: v } })

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('summary of the collection', () => {
  it('tells what is found out of the total, its percentage rounded down and its bar', () => {
    const w = summary(view())
    expect(w.get('.found').text()).toBe('687 / 688 found (99%)')
    const bar = w.get('.collection-summary > [role="progressbar"]')
    expect(bar.attributes('aria-label')).toBe('Collection')
    expect(bar.attributes('aria-valuenow')).toBe('99')
    expect(bar.get('.fill').attributes('style')).toBe('width: 99%;')
    expect(bar.classes()).not.toContain('complete')
  })

  it('has a bar per category: label, count, percentage', () => {
    const w = summary(view())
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
    const w = summary(view({ found: 688 }))
    expect(w.get('.collection-summary > [role="progressbar"]').classes()).toContain('complete')
    const rows = w.findAll('.categories li')
    expect(rows[0].classes()).not.toContain('complete')
    expect(rows[1].classes()).toContain('complete')
    expect(rows[1].get('[role="progressbar"]').classes()).toContain('complete')
  })

  it('gives 0%, never complete, when there is nothing to find', () => {
    const w = summary(view({ found: 0, total: 0, categories: [category('runes', 'Runes', 0)] }))
    expect(w.get('.found').text()).toBe('0 / 0 found (0%)')
    expect(w.get('.categories .percent').text()).toBe('0%')
    expect(w.find('.complete').exists()).toBe(false)
  })

  it('writes "< 1%", never 0%, for finds under 1%', () => {
    const w = summary(view({ found: 3, total: 688, categories: [category('setItems', 'Set items', 135, 1)] }))
    expect(w.get('.found').text()).toBe('3 / 688 found (< 1%)')
    expect(w.get('.categories .percent').text()).toBe('< 1%')
    store.status!.language = 'fr'
    const fr = summary(view({ found: 3, total: 688, categories: [category('setItems', 'Set items', 135, 1)] }))
    expect(fr.get('.found').text()).toBe('3 / 688 trouvés (< 1 %)')
    expect(fr.get('.categories .percent').text()).toBe('< 1 %')
  })

  it('writes the numbers in the format of the language in French', () => {
    store.status!.language = 'fr'
    const w = summary(view({ found: 1000, total: 1000, categories: [category('uniques', 'Uniques', 1421, 1421)] }))
    expect(w.get('.found').text()).toBe('1\u202f000 / 1\u202f000 trouvés (100 %)')
    expect(w.get('.categories .count').text()).toBe('1\u202f421 / 1\u202f421')
    expect(w.get('.categories .percent').text()).toBe('100 %')
  })

  it('has a link per category, that emits it', async () => {
    const w = summary(view())
    const links = w.findAll('.categories button')
    expect(links.map((b) => b.text())).toEqual(['Uniques', 'Set items', 'Runes', 'Runewords'])
    expect(links[2].classes()).toContain('link')
    await links[2].trigger('click')
    expect(w.emitted('category')).toEqual([[view().categories[2]]])
    expect(w.get('.help').text()).toBe('Click a category to go to it on the wall.')
    store.status!.language = 'fr'
    expect(summary(view()).get('.help').text()).toBe('Cliquez sur une catégorie pour la voir dans le mur.')
  })
})
