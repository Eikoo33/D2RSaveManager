import type { ItemRecord, OccupiedCells } from './api'
import { formatNumber, tCount } from './i18n'

/**
 * Free room of the grids: the inventory and the personal stash of a character together (`freeSpace`), one grid alone
 * (`gridSpace`), or the normal tabs of a shared stash (`stashSpace`). The taken cells follow the real size of each
 * item (width × height in cells).
 */

/** grid of cells; `key` is the location of its items (`ItemRecord.location`) */
export interface Grid {
  key: string
  cols: number
  rows: number
}

interface CellCount {
  free: number
  total: number
}

export interface GridSpace extends Grid, CellCount {
  key: 'inventory' | 'stash'
  /** cells of the grid, row by row: true = taken */
  taken: boolean[][]
}

/** free spot for an item: grid, column, row, size in cells */
export interface Spot {
  location: 'inventory' | 'stash'
  x: number
  y: number
  w: number
  h: number
}

export interface FreeSpace {
  grids: GridSpace[]
  free: number
  total: number
  /** number of items of each size that still fit (each size counted on its own), and where to put them */
  fits: { w: number; h: number; n: number; spots: Spot[] }[]
}

const GRIDS = [
  { key: 'inventory' as const, cols: 10, rows: 4 },
  { key: 'stash' as const, cols: 10, rows: 10 },
]

/** usual item sizes of the game: ring, large charm, grand charm, belt, helm, body armour, two-handed weapon */
export const ITEM_SIZES: [number, number][] = [
  [1, 1],
  [1, 2],
  [1, 3],
  [2, 1],
  [2, 2],
  [2, 3],
  [2, 4],
]

/** a size as the interface writes it: width × height, in cells */
export const sizeText = (w: number, h: number) => `${w}×${h}`

/** occupancy grid: true = cell taken */
function occupancy(rects: { x: number; y: number; w: number; h: number }[], cols: number, rows: number): boolean[][] {
  const g = Array.from({ length: rows }, () => Array<boolean>(cols).fill(false))
  for (const r of rects)
    for (let y = Math.max(0, r.y); y < r.y + r.h && y < rows; y++)
      for (let x = Math.max(0, r.x); x < r.x + r.w && x < cols; x++) g[y][x] = true
  return g
}

/** spots of the w × h items that still fit (greedy placement from the top left corner) */
function placeFits(occ: boolean[][], w: number, h: number): { x: number; y: number }[] {
  const g = occ.map((row) => row.slice())
  const spots: { x: number; y: number }[] = []
  for (let y = 0; y + h <= g.length; y++)
    for (let x = 0; x + w <= g[y].length; x++) {
      let ok = true
      for (let dy = 0; dy < h && ok; dy++) for (let dx = 0; dx < w && ok; dx++) if (g[y + dy][x + dx]) ok = false
      if (!ok) continue
      for (let dy = 0; dy < h; dy++) for (let dx = 0; dx < w; dx++) g[y + dy][x + dx] = true
      spots.push({ x, y })
    }
  return spots
}

/** cells of a grid: only the items and the hidden cells placed in it (`grid.key` is their location) take some */
function gridCells(grid: Grid, items: ItemRecord[], hidden: OccupiedCells[]): boolean[][] {
  const rects = [
    ...items.map((r) => ({ location: r.location, x: r.x, y: r.y, w: r.item.invWidth ?? 1, h: r.item.invHeight ?? 1 })),
    ...hidden.map((c) => ({ location: c.location, x: c.x, y: c.y, w: c.width, h: c.height })),
  ]
  return occupancy(rects.filter((r) => r.location === grid.key), grid.cols, grid.rows)
}

const countFree = (occ: boolean[][]) => occ.flat().filter((taken) => !taken).length

/** free cells of one grid, whatever its owner: a tab of a shared stash (`stash-tab-<n>`) for example */
export function gridSpace(grid: Grid, items: ItemRecord[], hidden: OccupiedCells[]): Grid & CellCount {
  return { ...grid, free: countFree(gridCells(grid, items, hidden)), total: grid.cols * grid.rows }
}

/** sentence of the free cells: "33 free cells out of 100" */
export const freeCellsText = ({ free, total }: CellCount) =>
  tCount('mule.free', free, { n: formatNumber(free), total: formatNumber(total) })

const together = (grids: CellCount[]): CellCount => ({
  free: grids.reduce((sum, g) => sum + g.free, 0),
  total: grids.reduce((sum, g) => sum + g.total, 0),
})

const STASH_COLS = 10
const STASH_ROWS = 10

/** free cells of each normal tab of a shared stash, by its number, and of all of them together */
export function stashSpace(normalTabs: number, items: ItemRecord[], hidden: OccupiedCells[]) {
  const tabs = Array.from({ length: normalTabs }, (_, i) =>
    gridSpace({ key: `stash-tab-${i + 1}`, cols: STASH_COLS, rows: STASH_ROWS }, items, hidden),
  )
  return { tabs, ...together(tabs) }
}

/** `hidden`: cells taken by hidden items (miscellaneous items, not listed), counted as taken */
export function freeSpace(items: ItemRecord[], hidden: OccupiedCells[] = []): FreeSpace {
  const occs = GRIDS.map((d) => ({ d, occ: gridCells(d, items, hidden) }))
  const grids = occs.map(({ d, occ }) => ({ ...d, total: d.cols * d.rows, free: countFree(occ), taken: occ }))
  return {
    grids,
    ...together(grids),
    fits: ITEM_SIZES.map(([w, h]) => {
      const spots = occs.flatMap(({ d, occ }) => placeFits(occ, w, h).map((p) => ({ location: d.key, ...p, w, h })))
      return { w, h, n: spots.length, spots }
    }),
  }
}
