import type { GridSize, ItemRecord, OccupiedCells } from './api'

/**
 * Place libre dans l'inventaire et le coffre personnel d'un personnage.
 * Les cases occupées tiennent compte de la taille réelle de chaque objet (largeur × hauteur en cases).
 */

export interface GridSpace {
  key: 'inventory' | 'stash'
  cols: number
  rows: number
  free: number
  total: number
}

/** emplacement libre pour un objet : grille, colonne, ligne, taille en cases */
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
  /** nombre d'objets de chaque taille qu'on peut encore ranger (chaque taille comptée seule), et où les poser */
  fits: { w: number; h: number; n: number; spots: Spot[] }[]
}

/** grilles comptées : l'inventaire (10 × 4), puis le coffre personnel, à la taille du personnage */
function countedGrids(stash: GridSize) {
  return [
    { key: 'inventory' as const, cols: 10, rows: 4 },
    { key: 'stash' as const, cols: stash.width, rows: stash.height },
  ]
}

/** tailles d'objet courantes du jeu : anneau, charme, gros charme, charme géant / baguette, ceinture, casque, armure, arme à deux mains */
export const ITEM_SIZES: [number, number][] = [
  [1, 1],
  [1, 2],
  [1, 3],
  [2, 1],
  [2, 2],
  [2, 3],
  [2, 4],
]

/** grille d'occupation : true = case prise */
function occupancy(rects: { x: number; y: number; w: number; h: number }[], cols: number, rows: number): boolean[][] {
  const g = Array.from({ length: rows }, () => Array<boolean>(cols).fill(false))
  for (const r of rects)
    for (let y = Math.max(0, r.y); y < r.y + r.h && y < rows; y++)
      for (let x = Math.max(0, r.x); x < r.x + r.w && x < cols; x++) g[y][x] = true
  return g
}

/** emplacements des objets w × h qu'on peut encore poser (rangement glouton depuis le coin en haut à gauche) */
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

/**
 * `hidden` : cases prises par des objets cachés (objets divers non listés), comptées comme occupées ; `stash` : taille du
 * coffre personnel du personnage (`CharacterDetail.personalStashSize`)
 */
export function freeSpace(items: ItemRecord[], hidden: OccupiedCells[], stash: GridSize): FreeSpace {
  const occs = countedGrids(stash).map((d) => {
    const rects = [
      ...items.filter((r) => r.location === d.key).map((r) => ({ x: r.x, y: r.y, w: r.item.invWidth ?? 1, h: r.item.invHeight ?? 1 })),
      ...hidden.filter((c) => c.location === d.key).map((c) => ({ x: c.x, y: c.y, w: c.width, h: c.height })),
    ]
    return { d, occ: occupancy(rects, d.cols, d.rows) }
  })
  const grids = occs.map(({ d, occ }) => ({
    ...d,
    total: d.cols * d.rows,
    free: occ.reduce((s, row) => s + row.filter((c) => !c).length, 0),
  }))
  return {
    grids,
    free: grids.reduce((s, g) => s + g.free, 0),
    total: grids.reduce((s, g) => s + g.total, 0),
    fits: ITEM_SIZES.map(([w, h]) => {
      const spots = occs.flatMap(({ d, occ }) => placeFits(occ, w, h).map((p) => ({ location: d.key, ...p, w, h })))
      return { w, h, n: spots.length, spots }
    }),
  }
}
