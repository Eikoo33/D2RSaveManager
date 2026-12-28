/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord, OccupiedCells, Status } from '../../../api'
import { store } from '../../../store'
import FreeSpacePanel from './FreeSpacePanel.vue'

/** item of the inventory of w × h cells placed at (x, y) */
const record = (x: number, y: number, w: number, h: number) =>
  ({ location: 'inventory', x, y, item: { invWidth: w, invHeight: h } as DescribedItem }) as ItemRecord

/** inventory: only the first column is free (4 cells); personal stash full (potions) */
const ITEMS = [record(1, 0, 9, 4)]
const HIDDEN: OccupiedCells[] = [{ location: 'stash', x: 0, y: 0, width: 10, height: 10 }]

const panel = () => mount(FreeSpacePanel, { props: { items: ITEMS, hidden: HIDDEN } })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('free room of a character', () => {
  it('counts the free cells of the inventory and of the personal stash', () => {
    const first = panel().findAll('.line')[0]
    expect(first.get('strong').text()).toBe('4 free cells out of 140')
    expect(first.get('.muted').text()).toBe('Inventory 4 / 40 · Personal stash 0 / 100')
  })

  it('says it in French', () => {
    store.status = { language: 'fr' } as Status
    const w = panel()
    expect(w.findAll('.line')[0].text()).toBe('4 cases libres sur 140Inventaire 4 / 40 · Coffre personnel 0 / 100')
    expect(w.get('.fits .faint').text()).toBe('Place pour :')
    expect(w.get('.fit').attributes('title')).toBe('4 objets de plus de 1 × 1 cases (chaque taille comptée seule)')
    const fits = w.findAll('.fit').map((f) => f.attributes('title'))
    expect([fits[2], fits[3]]).toEqual([
      '1 objet de plus de 1 × 3 cases (chaque taille comptée seule)',
      '0 objet de plus de 2 × 1 cases (chaque taille comptée seule)',
    ])
  })

  it('puts a single free cell in the singular, and 0 too in French', () => {
    const one = mount(FreeSpacePanel, { props: { items: [...ITEMS, record(0, 0, 1, 3)], hidden: HIDDEN } })
    expect(one.get('strong').text()).toBe('1 free cell out of 140')
    store.status = { language: 'fr' } as Status
    const none = mount(FreeSpacePanel, { props: { items: [record(0, 0, 10, 4)], hidden: HIDDEN } })
    expect(none.get('strong').text()).toBe('0 case libre sur 140')
  })

  it('shows for each size its shape cell by cell and the number of items that still fit', () => {
    const w = panel()
    expect(w.get('.fits .faint').text()).toBe('Room left for:')
    const fits = w.findAll('.fit')
    expect(fits.map((f) => [f.text(), f.classes('none'), f.attributes('tabindex')])).toEqual([
      ['1×1 4', false, '0'],
      ['1×2 2', false, '0'],
      ['1×3 1', false, '0'],
      ['2×1 0', true, undefined],
      ['2×2 0', true, undefined],
      ['2×3 0', true, undefined],
      ['2×4 0', true, undefined],
    ])
    expect(fits[2].attributes('title')).toBe('1 more item of 1 × 3 cells (each size counted on its own)')
    const shape = fits[5].get('.shape')
    expect(shape.attributes('style')).toBe('--w: 2; --h: 3;')
    expect(shape.attributes('aria-hidden')).toBe('true')
    expect(shape.findAll('.cell')).toHaveLength(6)
  })

  it('always shows under the sizes what their numbers mean and how to see the spots', () => {
    const help = () => panel().get('.fits + .fits-help').text()
    expect(help()).toBe('How many more items of each size still fit. Hover a size to see where.')
    store.status = { language: 'fr' } as Status
    expect(help()).toBe("Nombre d'objets de chaque taille qui tiennent encore. Survolez une taille pour voir où.")
  })

  it('has a frame and its help on the sheet; plain in the Transfer tab, which can leave the help out', () => {
    expect(panel().get('.free-space').classes()).not.toContain('plain')
    const w = mount(FreeSpacePanel, { props: { items: ITEMS, plain: true, help: false } })
    expect(w.get('.free-space').classes()).toContain('plain')
    expect(w.findAll('.line')).toHaveLength(2)
    expect(w.find('.fits-help').exists()).toBe(false)
  })

  it('sends the spots of a size on hover or focus, and removes them when leaving it', async () => {
    const w = panel()
    const fit = w.findAll('.fit')[1]
    const spots = [
      { location: 'inventory', x: 0, y: 0, w: 1, h: 2 },
      { location: 'inventory', x: 0, y: 2, w: 1, h: 2 },
    ]
    await fit.trigger('mouseenter')
    await fit.trigger('mouseleave')
    await fit.trigger('focus')
    await fit.trigger('blur')
    expect(w.emitted('highlight')).toEqual([[spots], [[]], [spots], [[]]])
  })

  it('counts everything as free for an empty mule, without hidden cells', () => {
    const w = mount(FreeSpacePanel, { props: { items: [] } })
    expect(w.get('strong').text()).toBe('140 free cells out of 140')
    expect(w.findAll('.fit.none')).toHaveLength(0)
  })
})
