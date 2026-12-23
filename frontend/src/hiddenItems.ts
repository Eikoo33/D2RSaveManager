import type { ItemRecord, OccupiedCells } from './api'

/**
 * Hidden cells (`hiddenCells` of a sheet or of a stash) that are not the ones of a served hidden item (`hiddenItems`):
 * a served hidden item is drawn like an item, its cell is not hatched as well.
 */
export function unservedCells(hidden: OccupiedCells[], served: ItemRecord[]): OccupiedCells[] {
  return hidden.filter((c) => !served.some((r) => r.location === c.location && r.x === c.x && r.y === c.y))
}
