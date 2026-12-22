import type { ItemRecord } from './api'

/**
 * Item `previous` in a new read of its owner, undefined when it is no longer there.
 *
 * An id without `#` is the identifier that the game gave to the item: it follows the item wherever it goes. The other
 * ids are not enough. The number of a compact item changes when the save is written, and then names another item; an
 * identifier gets or loses its owner when a copy of the item comes or goes elsewhere. Such an item is the one that has
 * the same content at the same place.
 */
export function rereadItem(previous: ItemRecord, items: ItemRecord[]): ItemRecord | undefined {
  const own = items.filter((r) => r.ownerId === previous.ownerId)
  const identified = previous.id.includes('#') ? undefined : own.find((r) => r.id === previous.id)
  return (
    identified ??
    own.find(
      (r) =>
        r.location === previous.location &&
        r.x === previous.x &&
        r.y === previous.y &&
        r.contentHash === previous.contentHash,
    )
  )
}
