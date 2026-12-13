import type { ItemRecord, OccupiedCells } from './api'

/**
 * Cases cachées (`CharacterDetail.hiddenCells`) qui ne sont pas celles d'une potion servie (`potions`) : une potion
 * servie est dessinée comme un objet, sa case n'est pas hachurée en plus.
 */
export function unservedCells(hidden: OccupiedCells[], potions: ItemRecord[]): OccupiedCells[] {
  return hidden.filter((c) => !potions.some((r) => r.location === c.location && r.x === c.x && r.y === c.y))
}
