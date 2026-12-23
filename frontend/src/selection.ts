import { shallowReactive } from 'vue'
import type { ItemRecord } from './api'

/**
 * Items picked for a move (ids of the API, `ItemRecord.id`), in the order in which they were picked. They are kept from
 * one sheet to another, to prepare a move from several sources. Each id keeps the item as it was read (owner,
 * footprint). The reloaded sheet of this owner can then tell whether one of its picked items has disappeared, and the
 * item can be moved.
 */
const picks = shallowReactive(new Map<string, ItemRecord>())

/** locations that an item can leave: not the belt, nor the Runes / Gems / Materials tabs */
const PICKABLE = /^(equipped|mercenary|inventory|stash|cube|stash-tab-\d+)$/

/** true if the item can be picked: inventory, personal stash, cube, equipment, normal tabs of the stash */
export function isPickable(r: ItemRecord): boolean {
  return PICKABLE.test(r.location)
}

/** true if the item is picked */
export function isPicked(id: string): boolean {
  return picks.has(id)
}

/** picks the item, or removes it if it was picked */
export function togglePick(r: ItemRecord): void {
  if (!picks.delete(r.id)) picks.set(r.id, r)
}

/** empties the selection */
export function clearPicks(): void {
  picks.clear()
}

/** number of picked items */
export function pickCount(): number {
  return picks.size
}

/**
 * After the items of an owner are reloaded: if a picked item of this owner has disappeared, the whole selection is
 * emptied. The id of an item comes from its identifier in the save. But the id of a compact item, or of an identifier
 * present twice in the same save, is a sequence number: after a write, it may refer to another item.
 */
export function prunePicks(ownerId: string, items: ItemRecord[]): void {
  const present = new Set(items.map((r) => r.id))
  if ([...picks.values()].some((r) => r.ownerId === ownerId && !present.has(r.id))) picks.clear()
}

/** picked items, in the order in which they were picked */
export function pickedItems(): ItemRecord[] {
  return [...picks.values()]
}

/** removes an item from the selection (moved) */
export function unpick(id: string): void {
  picks.delete(id)
}
