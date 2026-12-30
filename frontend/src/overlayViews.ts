import type { Against } from './cardPair'

/**
 * What tells a card of the overlay from another one: the key of a row of the search (`ItemGroup.key`), and the copy
 * found or chosen in the list of its copies (`ItemRecord.id`). Only a reference card (`referenceId`) has no `copy`. A
 * card with `with` is a pair: two copies side by side. It is not the card of its copy, which can be open beside it.
 */
export interface CardId {
  itemId: string
  copy?: string
  /** what this copy is compared with (`withOther`). The shell reads nothing in it */
  with?: string
}
export const isSameCard = (one: CardId, other: CardId) =>
  one.itemId === other.itemId && one.copy === other.copy && one.with === other.with

/**
 * Card of an item without a copy to show (OverlayReferenceCard): its `itemId` is this prefix, then the key of an entry
 * of the catalogue (`CatalogueMatch.key`). The shell reads nothing in it: such a card is a card like the others.
 */
const REFERENCE = 'reference:'
export const referenceId = (catalogueKey: string) => REFERENCE + catalogueKey
export const isReference = (itemId: string) => itemId.startsWith(REFERENCE)
/** key of the entry that a reference card describes */
export const catalogueKeyOf = (itemId: string) => itemId.slice(REFERENCE.length)

/**
 * List of the copies of a row: the key of the row (`ItemGroup.key`), `?q=`, then the text that found it. The list shows
 * the copies that this text finds, the ones that the row counts. The shell reads nothing in it. A key never holds
 * `?q=`: a row with several copies is a unique, a set item or a runeword.
 */
const SEARCH = '?q='
export const copiesId = (key: string, q: string) => key + SEARCH + q
/** key and text of a list of copies. A key alone, in an address typed by hand, has no text: every copy */
export function copiesOf(id: string): { key: string; q?: string } {
  const end = id.indexOf(SEARCH)
  return end === -1 ? { key: id } : { key: id.slice(0, end), q: id.slice(end + SEARCH.length) }
}

/** first word of `CardId.with`, by what the other copy is: the kept copy, or the worn one */
const WITH: Record<Against, string> = { kept: 'spare', worn: 'better' }
/** `CardId.with` of a copy compared with the copy `other` (`ItemRecord.id`) */
export const withOther = (against: Against, other: string) => `${WITH[against]}:${other}`
/** what `CardId.with` says, undefined when it is missing or says nothing known */
export function comparisonOf(text = ''): { against: Against; other: string } | undefined {
  const against = (Object.keys(WITH) as Against[]).find((key) => text.startsWith(`${WITH[key]}:`))
  const other = against && text.slice(WITH[against].length + 1)
  return other ? { against, other } : undefined
}

/** What a window of the overlay shows. One window shows one view, named by the hash of its address. */
export type OverlayView =
  | { name: 'band' }
  | { name: 'panel' }
  | { name: 'settings' }
  | ({ name: 'card'; pinned: boolean } & CardId)
  /** list of the copies of a row: its `itemId` is a `copiesId` */
  | { name: 'copies'; itemId: string }

/**
 * address of a card: the item id, then `/copy/<copy id>`, which only a reference card has not, then
 * `/with/<other copy>` on a pair, then `/pinned` on a pinned card. An id never holds a "/" once encoded
 */
const CARD = /^#\/card\/([^/]+)(?:\/copy\/([^/]+)(?:\/with\/([^/]*))?)?(\/pinned)?$/
const COPIES = /^#\/copies\/([^/]+)$/

/** text of a pair in an address: without it, or when it is badly encoded, the card is the one of its copy alone */
function withOf(encoded: string | undefined): Pick<CardId, 'with'> {
  try {
    return encoded ? { with: decodeURIComponent(encoded) } : {}
  } catch {
    return {}
  }
}

/** view of an address that holds ids, none when it is not one. Throws when an id is badly encoded */
function viewWithIds(hash: string): OverlayView | undefined {
  const card = CARD.exec(hash)
  if (card) {
    const [itemId, copy] = card.slice(1, 3).map((id) => id && decodeURIComponent(id))
    if (copy === undefined && !isReference(itemId)) return undefined
    return { name: 'card', itemId, copy, ...withOf(card[3]), pinned: card[4] !== undefined }
  }
  const copies = COPIES.exec(hash)
  return copies ? { name: 'copies', itemId: decodeURIComponent(copies[1]) } : undefined
}

/**
 * View of an address: `#/band`, `#/panel`, `#/settings`, `#/card/<item id>/copy/<copy id>`, with or without
 * `/with/<other copy>` (`withOther`), `#/card/<reference id>` (`referenceId`), or `#/copies/<list>` (`copiesId`). A
 * card can end with `/pinned`. Each id is through `encodeURIComponent`.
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
