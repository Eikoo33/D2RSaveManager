/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord, OccupiedCells } from './api'
import { freeSpace, gridSpace, ITEM_SIZES, sizeText, stashSpace } from './freeSpace'

/** minimal item put in a grid; only its size counts here */
function record(location: string, x: number, y: number, w?: number, h?: number): ItemRecord {
  return { location, x, y, item: { invWidth: w, invHeight: h } as DescribedItem } as ItemRecord
}

function fit(space: ReturnType<typeof freeSpace>, w: number, h: number) {
  return space.fits.find((f) => f.w === w && f.h === h)!
}

describe('freeSpace', () => {
  it('counts all the room when the character is empty', () => {
    const s = freeSpace([])
    expect(s.grids.map((g) => [g.key, g.free, g.total])).toEqual([
      ['inventory', 40, 40],
      ['stash', 100, 100],
    ])
    expect(s.free).toBe(140)
    expect(s.total).toBe(140)
    expect(s.fits.map((f) => [f.w, f.h])).toEqual(ITEM_SIZES)
    // 2×4: 5 in the inventory (one row of 4 lines), 5 × 2 in the stash
    expect(fit(s, 2, 4).n).toBe(15)
    expect(fit(s, 1, 1).n).toBe(140)
  })

  it('counts the real size of the items, 1×1 by default, and the hidden cells (potions)', () => {
    const items = [record('inventory', 0, 0, 2, 3), record('inventory', 9, 3), record('stash', 0, 0, 10, 10)]
    const hidden: OccupiedCells[] = [{ location: 'inventory', x: 5, y: 0, width: 1, height: 1 }]
    const s = freeSpace(items, hidden)
    expect(s.grids[0].free).toBe(40 - 6 - 1 - 1)
    expect(s.grids[1].free).toBe(0)
    // the items equipped or elsewhere take no grid
    expect(freeSpace([record('equipped', 0, 0, 2, 4)]).free).toBe(140)
  })

  it('gives the taken cells of each grid, row by row, for a drawing', () => {
    const hidden: OccupiedCells[] = [{ location: 'inventory', x: 9, y: 3, width: 1, height: 1 }]
    const [inventory, stash] = freeSpace([record('inventory', 0, 0, 2, 3)], hidden).grids
    const taken = ({ taken }: typeof inventory) =>
      taken.map((row) => row.map((cell) => (cell ? '#' : '.')).join(''))
    expect(taken(inventory)).toEqual(['##........', '##........', '##........', '.........#'])
    expect(taken(stash)).toEqual(Array(10).fill('..........'))
  })

  it('ignores the part of an item that goes out of the grid', () => {
    const s = freeSpace([record('inventory', 9, 3, 2, 2), record('inventory', -1, -1, 2, 2)])
    expect(s.grids[0].free).toBe(38)
  })

  it('puts the items greedily from the top left corner, without overlap', () => {
    const full = Array.from({ length: 40 }, (_, i) => record('inventory', i % 10, Math.floor(i / 10)))
    // inventory full except the cell (3, 2)
    const s = freeSpace(full.filter((r) => !(r.x === 3 && r.y === 2)).concat(record('stash', 0, 0, 10, 10)))
    expect(fit(s, 1, 1).spots).toEqual([{ location: 'inventory', x: 3, y: 2, w: 1, h: 1 }])
    expect(fit(s, 1, 2).n).toBe(0)
    const empty = freeSpace([record('stash', 0, 0, 10, 10)])
    expect(fit(empty, 2, 2).spots.slice(0, 2)).toEqual([
      { location: 'inventory', x: 0, y: 0, w: 2, h: 2 },
      { location: 'inventory', x: 2, y: 0, w: 2, h: 2 },
    ])
  })
})

describe('sizeText', () => {
  it('writes a size as its width and its height in cells', () => {
    expect(ITEM_SIZES.map(([w, h]) => sizeText(w, h))).toEqual(['1×1', '1×2', '1×3', '2×1', '2×2', '2×3', '2×4'])
  })
})

describe('gridSpace', () => {
  const TAB = { key: 'stash-tab-2', cols: 10, rows: 10 }

  it('counts the free cells of one tab of a shared stash: its items and its hidden cells only', () => {
    const items = [record('stash-tab-2', 0, 0, 2, 4), record('stash-tab-2', 9, 9), record('stash-tab-1', 0, 0, 10, 10)]
    const hidden: OccupiedCells[] = [
      { location: 'stash-tab-2', x: 4, y: 0, width: 1, height: 2 },
      { location: 'stash-tab-1', x: 6, y: 0, width: 1, height: 2 },
    ]
    expect(gridSpace(TAB, items, hidden)).toEqual({ ...TAB, free: 100 - 8 - 1 - 2, total: 100 })
  })
})

describe('stashSpace', () => {
  it('counts the free cells of each normal tab of a shared stash, empty ones included, and of all of them', () => {
    const items = [record('stash-tab-1', 0, 0, 2, 3), record('stash-runes', 0, 0, 5, 5)]
    const hidden = [{ location: 'stash-tab-3', x: 4, y: 0, width: 1, height: 2 }] as OccupiedCells[]
    const tab = { cols: 10, rows: 10, total: 100 }
    expect(stashSpace(3, items, hidden)).toEqual({
      tabs: [
        { ...tab, key: 'stash-tab-1', free: 94 },
        { ...tab, key: 'stash-tab-2', free: 100 },
        { ...tab, key: 'stash-tab-3', free: 98 },
      ],
      free: 292,
      total: 300,
    })
  })
})
