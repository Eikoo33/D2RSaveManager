import { reactive } from 'vue'
import type { ItemRecord } from './api'

/**
 * Current drag of an item (Transfer tab, preview of "Move to…"), shared by all the grids and dolls. It holds the item
 * taken, its size and the equipment slots that accept it, and the zone hovered (a grid or a doll), where its footprint
 * is shown. One zone at a time: one footprint. The browser enters the next cell before it leaves the previous one, and
 * a slot also receives the entries of the item it holds: a counter of entries and exits tells when the zone is really
 * left.
 */
export const itemDrag = reactive({
  /** `stayIn`: owner of a compact item, which does not leave its file; null for another item */
  item: null as { id: string; width: number; height: number; equipSlots: number[]; stayIn: string | null } | null,
  /** zone hovered, and its number of entries not followed by an exit */
  zone: null as symbol | null,
  depth: 0,
})

/**
 * Start of the drag of an item: its id in the data of the drag, which Firefox requires to start the drag, and a move as
 * the only effect allowed. Its inventory size gives its footprint; one cell when it is unknown. Its equipment slots
 * (`equipSlots`) tell which ones of a doll accept it. `stayIn`: the owner of a compact item, the only one that can
 * receive it.
 */
export function startItemDrag(
  e: DragEvent,
  id: string,
  width: number | null,
  height: number | null,
  equipSlots: number[],
  stayIn: string | null = null,
): void {
  e.dataTransfer!.setData('text/plain', id)
  e.dataTransfer!.effectAllowed = 'move'
  itemDrag.item = { id, width: width ?? 1, height: height ?? 1, equipSlots, stayIn }
}

/**
 * start of the drag of a read item (grid or doll): its id, its inventory size, its slots, and its owner if it is
 * compact
 */
export function startRecordDrag(e: DragEvent, r: ItemRecord): void {
  startItemDrag(e, r.id, r.item.invWidth, r.item.invHeight, r.item.equipSlots, r.compact ? r.ownerId : null)
}

/** true if the dragged item is a compact item of another owner than `owner`: it would not fit there */
export function outOfFile(owner?: string): boolean {
  const { stayIn } = itemDrag.item!
  return stayIn !== null && stayIn !== owner
}

/** end of the drag (drop or cancel): no more item taken nor footprint */
export function endItemDrag(): void {
  itemDrag.item = null
  itemDrag.zone = null
  itemDrag.depth = 0
}

/** entry into a part of a zone; true if it counts (an item is taken): the zone then shows the footprint */
export function enterDropZone(zone: symbol): boolean {
  if (!itemDrag.item) return false
  if (itemDrag.zone !== zone) {
    itemDrag.zone = zone
    itemDrag.depth = 0
  }
  itemDrag.depth++
  return true
}

/** exit from a part of a zone: the last one erases the footprint */
export function leaveDropZone(zone: symbol): void {
  if (itemDrag.zone !== zone) return
  itemDrag.depth--
  if (itemDrag.depth === 0) itemDrag.zone = null
}

/**
 * The target of a drop (a cell, or an equipment slot) is the current place `at` of the item: its cell (x, y), or its
 * slot (x is the slot number of an equipped item). The drop then changes nothing.
 */
export const isOwnSpot = (target: { cell?: { x: number; y: number }; slot?: number }, at: { x: number; y: number }) =>
  target.slot === at.x || (target.cell?.x === at.x && target.cell.y === at.y)
