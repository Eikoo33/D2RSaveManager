/** What a window of the overlay shows. One window shows one view, named by the hash of its address. */
export type OverlayView =
  | { name: 'band' }
  | { name: 'panel' }
  | { name: 'settings' }
  | { name: 'card'; itemId: string; pinned: boolean }

/** address of a card: the item id, which never holds a "/" once encoded, then `/pinned` on a pinned card */
const CARD = /^#\/card\/([^/]+)(\/pinned)?$/

/** view of the address of a card, the band when its item id is badly encoded */
function cardOf([, encodedId, pin]: RegExpExecArray): OverlayView {
  try {
    return { name: 'card', itemId: decodeURIComponent(encodedId), pinned: pin !== undefined }
  } catch {
    return { name: 'band' }
  }
}

/**
 * View of an address: `#/band`, `#/panel`, `#/settings`, `#/card/<item id>` or `#/card/<item id>/pinned`, the id through
 * `encodeURIComponent`.
 * Any other address shows the band: an empty view would be an invisible window that takes the clicks of the game.
 */
export function viewOf(hash: string): OverlayView {
  if (hash === '#/panel') return { name: 'panel' }
  if (hash === '#/settings') return { name: 'settings' }
  const card = CARD.exec(hash)
  return card ? cardOf(card) : { name: 'band' }
}
