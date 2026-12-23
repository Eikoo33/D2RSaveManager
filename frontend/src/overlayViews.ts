/** What a window of the overlay shows. One window shows one view, named by the hash of its address. */
export type OverlayView = { name: 'band' } | { name: 'panel' } | { name: 'settings' } | { name: 'card'; itemId: string }

const CARD = '#/card/'

/** item id written in the address of a card, empty when it is missing or badly encoded */
function itemIdOf(hash: string): string {
  try {
    return decodeURIComponent(hash.slice(CARD.length))
  } catch {
    return ''
  }
}

/**
 * View of an address: `#/band`, `#/panel`, `#/settings` or `#/card/<item id>`, the id through `encodeURIComponent`.
 * Any other address shows the band: an empty view would be an invisible window that takes the clicks of the game.
 */
export function viewOf(hash: string): OverlayView {
  if (hash === '#/panel') return { name: 'panel' }
  if (hash === '#/settings') return { name: 'settings' }
  const itemId = hash.startsWith(CARD) ? itemIdOf(hash) : ''
  return itemId ? { name: 'card', itemId } : { name: 'band' }
}
