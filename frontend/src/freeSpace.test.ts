import { describe, expect, it } from 'vitest'
import type { DescribedItem, GridSize, ItemRecord, OccupiedCells } from './api'
import { freeSpace, ITEM_SIZES } from './freeSpace'

/** objet minimal posé dans une grille ; seule la taille compte ici */
function record(location: string, x: number, y: number, w?: number, h?: number): ItemRecord {
  return { location, x, y, item: { invWidth: w, invHeight: h } as DescribedItem } as ItemRecord
}

/** coffre personnel de l'Expansion et de Reign of the Warlock */
const STASH: GridSize = { width: 10, height: 10 }

function fit(space: ReturnType<typeof freeSpace>, w: number, h: number) {
  return space.fits.find((f) => f.w === w && f.h === h)!
}

describe('freeSpace', () => {
  it('compte toute la place quand le personnage est vide', () => {
    const s = freeSpace([], [], STASH)
    expect(s.grids.map((g) => [g.key, g.free, g.total])).toEqual([
      ['inventory', 40, 40],
      ['stash', 100, 100],
    ])
    expect(s.free).toBe(140)
    expect(s.total).toBe(140)
    expect(s.fits.map((f) => [f.w, f.h])).toEqual(ITEM_SIZES)
    // 2×4 : 5 dans l'inventaire (une rangée de 4 lignes), 5 × 2 dans le coffre
    expect(fit(s, 2, 4).n).toBe(15)
    expect(fit(s, 1, 1).n).toBe(140)
  })

  it('suit la taille du coffre personnel du personnage : 6 × 4 en Classique', () => {
    const s = freeSpace([record('stash', 5, 3)], [], { width: 6, height: 4 })
    expect(s.grids.map((g) => [g.key, g.cols, g.rows, g.free, g.total])).toEqual([
      ['inventory', 10, 4, 40, 40],
      ['stash', 6, 4, 23, 24],
    ])
    // 2×4 : 5 dans l'inventaire, 2 dans le coffre (la dernière colonne est prise en bas)
    expect(fit(s, 2, 4).n).toBe(7)
  })

  it("tient compte de la taille réelle des objets, 1×1 par défaut, et des cases cachées (potions)", () => {
    const items = [record('inventory', 0, 0, 2, 3), record('inventory', 9, 3), record('stash', 0, 0, 10, 10)]
    const hidden: OccupiedCells[] = [{ location: 'inventory', x: 5, y: 0, width: 1, height: 1 }]
    const s = freeSpace(items, hidden, STASH)
    expect(s.grids[0].free).toBe(40 - 6 - 1 - 1)
    expect(s.grids[1].free).toBe(0)
    // les objets équipés ou ailleurs n'occupent aucune grille
    expect(freeSpace([record('equipped', 0, 0, 2, 4)], [], STASH).free).toBe(140)
  })

  it('ignore la partie d’un objet qui dépasse de la grille', () => {
    const s = freeSpace([record('inventory', 9, 3, 2, 2), record('inventory', -1, -1, 2, 2)], [], STASH)
    expect(s.grids[0].free).toBe(38)
  })

  it('pose les objets en glouton depuis le coin en haut à gauche, sans chevauchement', () => {
    const full = Array.from({ length: 40 }, (_, i) => record('inventory', i % 10, Math.floor(i / 10)))
    // inventaire plein sauf la case (3, 2)
    const s = freeSpace(full.filter((r) => !(r.x === 3 && r.y === 2)).concat(record('stash', 0, 0, 10, 10)), [], STASH)
    expect(fit(s, 1, 1).spots).toEqual([{ location: 'inventory', x: 3, y: 2, w: 1, h: 1 }])
    expect(fit(s, 1, 2).n).toBe(0)
    const empty = freeSpace([record('stash', 0, 0, 10, 10)], [], STASH)
    expect(fit(empty, 2, 2).spots.slice(0, 2)).toEqual([
      { location: 'inventory', x: 0, y: 0, w: 2, h: 2 },
      { location: 'inventory', x: 2, y: 0, w: 2, h: 2 },
    ])
  })
})
