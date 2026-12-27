/**
 * What tells a card of the overlay from another one: the key of a row of the search (`ItemGroup.key`), and the copy
 * chosen in the list of its copies (`ItemRecord.id`). Without a copy, it is the card of the whole row.
 */
export interface CardId {
  itemId: string
  copy?: string
}

/** What a window of the overlay shows. One window shows one view, named by the hash of its address. */
export type OverlayView =
  | { name: 'band' }
  | { name: 'panel' }
  | { name: 'settings' }
  | ({ name: 'card'; pinned: boolean } & CardId)
  /** list of the copies of an item */
  | { name: 'copies'; itemId: string }

/**
 * address of a card: the item id, then `/copy/<copy id>` on the card of a copy, then `/pinned` on a pinned card. An id
 * never holds a "/" once encoded
 */
const CARD = /^#\/card\/([^/]+)(?:\/copy\/([^/]+))?(\/pinned)?$/
const COPIES = /^#\/copies\/([^/]+)$/

/** view of an address that holds ids, none when it is not one. Throws when an id is badly encoded */
function viewWithIds(hash: string): OverlayView | undefined {
  const card = CARD.exec(hash)
  if (card) {
    const [itemId, copy] = card.slice(1, 3).map((id) => id && decodeURIComponent(id))
    return { name: 'card', itemId, copy, pinned: card[3] !== undefined }
  }
  const copies = COPIES.exec(hash)
  return copies ? { name: 'copies', itemId: decodeURIComponent(copies[1]) } : undefined
}

/**
 * View of an address: `#/band`, `#/panel`, `#/settings`, `#/card/<item id>`, `#/card/<item id>/copy/<copy id>`, each
 * card with or without `/pinned` at its end, or `#/copies/<item id>`, the ids through `encodeURIComponent`.
 * Any other address shows the band: an empty view would be an invisible window that takes the clicks of the game.
 */
export function viewOf(hash: string): OverlayView {
  if (hash === '#/panel') return { name: 'panel' }
  if (hash === '#/settings') return { name: 'settings' }
  try {
    return viewWithIds(hash) ?? { name: 'band' }
  } catch {
    return { name: 'band' }
  }
}
