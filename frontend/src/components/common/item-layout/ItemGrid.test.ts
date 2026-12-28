/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, DescribedItem, FavouriteList, ItemRecord, OccupiedCells, Status } from '../../../api'
import { favourites } from '../../../favourites'
import { endItemDrag } from '../../../itemDrag'
import { moveBuffer } from '../../../moveBuffer'
import { store } from '../../../store'
import { clearPicks, togglePick } from '../../../selection'
import ItemGrid from './ItemGrid.vue'

function record(id: string, x: number, y: number, over: Partial<DescribedItem> = {}): ItemRecord {
  const item = {
    name: `Item ${id}`,
    code: 'hax',
    category: 'weap',
    quality: 'magic',
    runeword: false,
    ethereal: false,
    invWidth: 1,
    invHeight: 3,
    equipSlots: [4, 5, 11, 12],
    ...over,
  } as DescribedItem
  return { id, x, y, item } as ItemRecord
}

const AXE = record('a', 2, 1)
const RING = record('r', 0, 0, {
  code: 'zzz',
  category: 'ring',
  quality: 'set',
  ethereal: true,
  invWidth: null,
  invHeight: null,
  equipSlots: [6, 7],
})
const RUNEWORD = record('w', 5, 0, { quality: 'normal', runeword: true, invWidth: 2 })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('item grid', () => {
  it('sets the number of columns and rows of the grid', () => {
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4 } })
    expect(w.get('.grid.cells').attributes('style')).toBe('--cols: 10; --rows: 4;')
    expect(w.findAll('.grid > *')).toHaveLength(0)
  })

  it('places each item at its position and size, with its name as tooltip and the colour of its quality', () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING, RUNEWORD], cols: 10, rows: 4, selectedId: 'w' } })
    const tiles = w.findAll('button.tile')
    expect(tiles.map((b) => [b.attributes('title'), b.attributes('style'), b.classes()])).toEqual([
      ['Item a', 'grid-column: 3 / span 1; grid-row: 2 / span 3;', ['tile', 'q-magic']],
      // unknown size: one cell
      ['Item r', 'grid-column: 1 / span 1; grid-row: 1 / span 1;', ['tile', 'q-set', 'eth']],
      ['Item w', 'grid-column: 6 / span 2; grid-row: 1 / span 3;', ['tile', 'q-runeword', 'sel']],
    ])
  })

  it('frames the tile of a rune like the one of an ordinary item: only its name is orange', () => {
    const rune = record('k', 0, 0, { code: 'r01', category: 'rune', quality: 'normal', invHeight: 1 })
    const tile = mount(ItemGrid, { props: { items: [rune], cols: 10, rows: 4 } }).get('button.tile')
    expect(tile.classes()).toEqual(['tile', 'q-normal'])
  })

  it('shows the real image of the item, or the pictogram of its category', () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    const [axe, ring] = w.findAll('button.tile')
    expect(axe.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
    expect(axe.get('img').attributes('alt')).toBe('')
    expect(axe.find('svg').exists()).toBe(false)
    expect(ring.find('img').exists()).toBe(false)
    expect(ring.findAll('svg path').map((p) => p.attributes('d'))).toEqual([
      'M12 9 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z',
      'M10 9.4 l2 -4.4 2 4.4',
    ])
  })

  it('sends the clicked item', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    await w.findAll('button.tile')[1].trigger('click')
    expect(w.emitted('select')).toEqual([[RING]])
  })

  it('hatches the cells of the hidden items not served, with a tooltip in the language of the interface', () => {
    store.status = { language: 'fr' } as Status
    const hidden = [{ location: 'inventory', x: 9, y: 3, width: 1, height: 1 }]
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, hidden } })
    const cell = w.get('.hidden-cell')
    expect(cell.attributes('style')).toBe('grid-column: 10 / span 1; grid-row: 4 / span 1;')
    expect(cell.attributes('title')).toBe('Objet divers (non listé)')
  })

  it('shows the requested free spots in green', () => {
    const highlight = [
      { x: 0, y: 0, w: 1, h: 2 },
      { x: 4, y: 1, w: 2, h: 2 },
    ]
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, highlight } })
    expect(w.findAll('.spot').map((s) => s.attributes('style'))).toEqual([
      'grid-column: 1 / span 1; grid-row: 1 / span 2;',
      'grid-column: 5 / span 2; grid-row: 2 / span 2;',
    ])
  })
})

describe('items picked for a move', () => {
  afterEach(clearPicks)

  it('marks the tile of the picked items, and only it', () => {
    togglePick({ ...AXE, location: 'inventory', ownerId: '/Azula' })
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    const tiles = w.findAll('.tile')
    expect(tiles[0].classes()).toContain('picked')
    expect(tiles[1].classes()).not.toContain('picked')
  })

  it('follows the selection when it changes, without changing the item shown', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, selectedId: 'a' } })
    expect(w.findAll('.tile.picked')).toHaveLength(0)

    togglePick({ ...RING, location: 'inventory', ownerId: '/Azula' })
    await w.vm.$nextTick()

    expect(w.findAll('.tile.picked').map((t) => t.attributes('title'))).toEqual(['Item r'])
    expect(w.findAll('.tile.sel').map((t) => t.attributes('title'))).toEqual(['Item a'])
  })

  it('ticks a picked item in its bottom left corner, the one the other marks leave free', () => {
    togglePick({ ...AXE, location: 'inventory', ownerId: '/Azula' })
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, selectedId: 'r' } })
    expect(w.findAll('.tile').map((t) => t.find('.pick-mark').exists())).toEqual([true, false])
    const tick = w.get('.pick-mark')
    expect(tick.text()).toBe('✓')
    expect(tick.classes()).toEqual(expect.arrayContaining(['corner', 'corner-left', 'corner-bottom']))
  })

  it('keeps the tick on an item both picked and shown', () => {
    togglePick({ ...AXE, location: 'inventory', ownerId: '/Azula' })
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4, selectedId: 'a' } })
    expect(w.get('.tile').classes()).toEqual(expect.arrayContaining(['sel', 'picked']))
    expect(w.find('.pick-mark').exists()).toBe(true)
  })

  it('tells the item shown and the picked items to a screen reader', () => {
    togglePick({ ...AXE, location: 'inventory', ownerId: '/Azula' })
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, selectedId: 'r' } })
    expect(w.findAll('.tile').map((t) => [t.attributes('aria-pressed'), t.attributes('aria-current')])).toEqual([
      ['true', undefined],
      ['false', 'true'],
    ])
    expect(w.get('.pick-mark').attributes('aria-hidden')).toBe('true')
  })

  it('shows no pick on a read-only grid (backup copy), whose items have the ids of the live ones', () => {
    togglePick({ ...AXE, location: 'inventory', ownerId: '/Azula' })
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4, readOnly: true } })
    expect(w.find('.pick-mark').exists()).toBe(false)
    expect(w.get('.tile').classes()).not.toContain('picked')
    expect(w.get('.tile').attributes('aria-pressed')).toBe('false')
  })
})

describe('drag and drop (Transfer tab)', () => {
  /** drag event sent by hand, to read afterwards whether it was accepted (preventDefault) */
  const dispatch = (el: Element, type: string) => {
    const e = new Event(type, { bubbles: true, cancelable: true })
    el.dispatchEvent(e)
    return e
  }

  it('has neither a draggable tile nor a drop cell without drag and drop', () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4 } })
    expect(w.get('button.tile').attributes('draggable')).toBe('false')
    expect(w.find('.drop-cell').exists()).toBe(false)
  })

  it('makes the tiles draggable and sends the item held, its id in the data of the drag', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, movable: true } })
    const tile = w.findAll('button.tile')[1]
    expect(tile.attributes('draggable')).toBe('true')
    const dataTransfer = new DataTransfer()
    await tile.trigger('dragstart', { dataTransfer })
    expect(w.emitted('drag')).toEqual([[RING]])
    expect(dataTransfer.getData('text/plain')).toBe('r')
    expect(dataTransfer.effectAllowed).toBe('move')
  })

  it('lays a drop cell on each cell of the grid, under the items', () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 3, rows: 2, movable: true } })
    const cells = w.findAll('.drop-cell')
    expect(cells.map((c) => c.attributes('style'))).toEqual([
      'grid-column: 1 / span 1; grid-row: 1 / span 1;',
      'grid-column: 2 / span 1; grid-row: 1 / span 1;',
      'grid-column: 3 / span 1; grid-row: 1 / span 1;',
      'grid-column: 1 / span 1; grid-row: 2 / span 1;',
      'grid-column: 2 / span 1; grid-row: 2 / span 1;',
      'grid-column: 3 / span 1; grid-row: 2 / span 1;',
    ])
    // the cells first: the tiles are drawn above them
    expect(w.get('.grid').element.lastElementChild!.classList.contains('tile')).toBe(true)
  })

  it('accepts the hovering of the cells and sends the cell of the drop, top left corner of the item', async () => {
    const w = mount(ItemGrid, { props: { items: [], cols: 3, rows: 2, movable: true } })
    const cell = w.findAll('.drop-cell')[5]
    expect(dispatch(cell.element, 'dragover').defaultPrevented).toBe(true)
    const drop = dispatch(cell.element, 'drop')
    expect(drop.defaultPrevented).toBe(true)
    expect(w.emitted('drop')).toEqual([[{ x: 2, y: 1 }]])
  })

  it('sends the hovered item, and nothing when the pointer leaves it', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, movable: true } })
    const [axe, ring] = w.findAll('button.tile')
    await axe.trigger('mouseenter')
    await axe.trigger('mouseleave')
    await ring.trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[AXE], [RING]])
  })
})

describe('items of the buffer, on the grid', () => {
  afterEach(() => (moveBuffer.entries = []))

  it('marks the tile of an item of the buffer with a small icon, and only it', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RUNEWORD], cols: 10, rows: 4 } })
    expect(w.findAll('.tile .buffer-mark')).toHaveLength(0)

    moveBuffer.entries = [{ reference: 'ref-a', name: 'Item a', itemId: 'a' } as BufferedItem]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.buffer-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Item a'])
    expect(marked[0].get('.buffer-mark').attributes('title')).toBe('In the buffer')
  })
})

describe('items of the favourite lists, on the grid', () => {
  afterEach(() => {
    favourites.lists = []
    moveBuffer.entries = []
  })
  const runes = { name: 'Runes', entries: [{ id: 'ga', copies: [{ id: 'a' }] }] } as FavouriteList

  it('marks the tile of an item of a list with a gold ★ in its bottom right corner, and only it', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RUNEWORD], cols: 10, rows: 4 } })
    expect(w.findAll('.tile .favourite-mark')).toHaveLength(0)

    favourites.lists = [runes]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.favourite-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Item a'])
    expect(marked[0].get('.favourite-mark').attributes('title')).toBe('In: Runes')
    expect(marked[0].get('.favourite-mark').classes()).toContain('corner-bottom')
  })

  it('marks neither the favourites nor the buffer when read only (backup copy)', () => {
    favourites.lists = [runes]
    moveBuffer.entries = [{ reference: 'ref-a', name: 'Item a', itemId: 'a' } as BufferedItem]
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4, readOnly: true } })
    expect(w.find('.tile .favourite-mark').exists()).toBe(false)
    expect(w.find('.tile .buffer-mark').exists()).toBe(false)
  })
})

describe('duplicated game identifier, on the grid', () => {
  it('marks the tile of an item with a duplicated identifier with an orange ⧉, top left, and only it', () => {
    const w = mount(ItemGrid, { props: { items: [{ ...AXE, duplicateId: true }, RUNEWORD], cols: 10, rows: 4 } })
    const marked = w.findAll('button.tile').filter((t) => t.find('.duplicate-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Item a'])
    expect(marked[0].get('.duplicate-mark').classes()).toContain('corner-left')
  })
})

describe('arriving items (preview of "Move to…")', () => {
  it('tells apart the tiles of the arriving items, and only them', () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING, RUNEWORD], cols: 10, rows: 4, arriving: ['a', 'w'] } })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('arriving')])).toEqual([
      ['Item a', true],
      ['Item r', false],
      ['Item w', true],
    ])
  })

  it('tells no tile apart without an arriving item', () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4 } })
    expect(w.find('.tile.arriving').exists()).toBe(false)
  })
})

describe('unusable items (requirements not met, like the red background of the game)', () => {
  it('marks the tiles of the unusable items, and only them, the selected one included', () => {
    const w = mount(ItemGrid, {
      props: { items: [AXE, RING, RUNEWORD], cols: 10, rows: 4, unusable: ['r', 'w'], selectedId: 'w' },
    })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('unusable'), b.classes('sel')])).toEqual(
      [
        ['Item a', false, false],
        ['Item r', true, false],
        ['Item w', true, true],
      ],
    )
  })

  it('marks no tile without a list', () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4 } })
    expect(w.find('.tile.unusable').exists()).toBe(false)
  })
})

describe('items dimmed by a filter, on the grid', () => {
  it('dims the tiles listed, and only them: they can still be clicked', async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, dimmed: ['a'] } })
    expect(w.findAll('.tile').map((b) => b.classes('dimmed'))).toEqual([true, false])
    await w.findAll('.tile')[0].trigger('click')
    expect(w.emitted('select')).toEqual([[AXE]])
  })

  it('dims no tile without a list', () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    expect(w.findAll('.tile.dimmed')).toHaveLength(0)
  })
})

describe('footprint of the dragged item, on the grid', () => {
  afterEach(endItemDrag)

  const grid = (items: ItemRecord[], extra: { hidden?: OccupiedCells[]; owner?: string } = {}) =>
    mount(ItemGrid, { props: { items, cols: 10, rows: 4, movable: true, ...extra } })
  /** cell (x, y) of a grid of 10 columns */
  const cell = (w: VueWrapper, x: number, y: number) => w.findAll('.drop-cell')[y * 10 + x]
  const grab = (w: VueWrapper, title: string) =>
    w.get(`button.tile[title="${title}"]`).trigger('dragstart', { dataTransfer: new DataTransfer() })
  /** footprints shown: their place, and whether they are red */
  const footprints = (w: VueWrapper) =>
    w.findAll('.footprint').map((f) => [f.attributes('style'), f.classes().includes('bad')])

  it('outlines in white the cells the item would take, the hovered cell being its top left corner', async () => {
    const w = grid([AXE, RUNEWORD])
    await grab(w, 'Item w')
    await cell(w, 0, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 1 / span 2; grid-row: 1 / span 3;', false]])
    expect(w.get('.footprint').classes()).toEqual(['footprint'])
  })

  it('turns red, cut to its part inside the grid, when the item would leave it', async () => {
    const w = grid([RUNEWORD])
    await grab(w, 'Item w')
    await cell(w, 9, 2).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 10 / span 1; grid-row: 3 / span 2;', true]])
  })

  it('turns red over another item, but not over the cells the dragged item leaves', async () => {
    const w = grid([AXE, RUNEWORD])
    await grab(w, 'Item w')
    // columns 5 and 6: column 6 is its own
    await cell(w, 4, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 5 / span 2; grid-row: 1 / span 3;', false]])
    // columns 2 and 3: the axe is in column 3
    await cell(w, 1, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 2 / span 2; grid-row: 1 / span 3;', true]])
  })

  it('counts the hidden cells of the hidden items as taken', async () => {
    const hidden = [{ location: 'inventory', x: 0, y: 3, width: 1, height: 1 }]
    const w = grid([AXE], { hidden })
    await grab(w, 'Item a')
    await cell(w, 0, 1).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 1 / span 1; grid-row: 2 / span 3;', true]])
    await cell(w, 1, 1).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 2 / span 1; grid-row: 2 / span 3;', false]])
  })

  it('takes one cell for an item of unknown size, and an item of another grid keeps its size', async () => {
    const from = grid([RING, RUNEWORD])
    const to = grid([AXE])
    await grab(from, 'Item r')
    await cell(to, 3, 3).trigger('dragenter')
    expect(footprints(to)).toEqual([['grid-column: 4 / span 1; grid-row: 4 / span 1;', false]])
    await grab(from, 'Item w')
    await cell(to, 1, 1).trigger('dragenter')
    expect(footprints(to)).toEqual([['grid-column: 2 / span 2; grid-row: 2 / span 3;', true]])
    expect(footprints(from)).toEqual([])
  })

  it('turns red on the grid of another owner for a compact item (it stays in its file)', async () => {
    const rune = { ...record('k', 0, 0, { invHeight: 1 }), ownerId: '/Azula', compact: true }
    const own = grid([rune], { owner: '/Azula' })
    const other = grid([], { owner: '/Bob' })
    await grab(own, 'Item k')
    await cell(other, 3, 3).trigger('dragenter')
    expect(footprints(other)).toEqual([['grid-column: 4 / span 1; grid-row: 4 / span 1;', true]])
    await cell(own, 3, 3).trigger('dragenter')
    expect(footprints(own)).toEqual([['grid-column: 4 / span 1; grid-row: 4 / span 1;', false]])
  })

  it('shows a single footprint: it follows the hovered cell, from cell to cell and from grid to grid', async () => {
    const one = grid([AXE])
    const two = grid([])
    await grab(one, 'Item a')
    // the browser enters the new cell before leaving the old one
    await cell(one, 5, 0).trigger('dragenter')
    await cell(one, 6, 0).trigger('dragenter')
    await cell(one, 5, 0).trigger('dragleave')
    expect(footprints(one)).toEqual([['grid-column: 7 / span 1; grid-row: 1 / span 3;', false]])
    await cell(two, 0, 0).trigger('dragenter')
    await cell(one, 6, 0).trigger('dragleave')
    expect(footprints(one)).toEqual([])
    expect(footprints(two)).toEqual([['grid-column: 1 / span 1; grid-row: 1 / span 3;', false]])
  })

  it('disappears when leaving the grid, on the drop and at the end of the drag', async () => {
    const w = grid([AXE])
    await grab(w, 'Item a')
    await cell(w, 5, 0).trigger('dragenter')
    await cell(w, 5, 0).trigger('dragleave')
    expect(footprints(w)).toEqual([])

    await cell(w, 5, 0).trigger('dragenter')
    await cell(w, 5, 0).trigger('drop')
    expect(footprints(w)).toEqual([])
    expect(w.emitted('drop')).toEqual([[{ x: 5, y: 0 }]])
    // the drop ends the drag
    await cell(w, 6, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([])

    await grab(w, 'Item a')
    await cell(w, 5, 0).trigger('dragenter')
    await w.get('button.tile').trigger('dragend')
    expect(footprints(w)).toEqual([])
  })

  it('shows nothing for a drag that does not come from an item (a file, a text)', async () => {
    const w = grid([AXE])
    await cell(w, 5, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([])
  })
})
