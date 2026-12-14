import type { ItemRecord, OccupiedCells } from './api'

/**
 * Cases cachées (`hiddenCells` d'une fiche ou d'un coffre) qui ne sont pas celles d'un objet caché servi
 * (`hiddenItems`) : un objet caché servi est dessiné comme un objet, sa case n'est pas hachurée en plus.
 */
export function unservedCells(hidden: OccupiedCells[], served: ItemRecord[]): OccupiedCells[] {
  return hidden.filter((c) => !served.some((r) => r.location === c.location && r.x === c.x && r.y === c.y))
}
