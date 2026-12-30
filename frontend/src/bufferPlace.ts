import type { BufferedItem, CharacterInfo, ItemRecord, StashInfo } from './api'

/** where an item is, as its card shows it: its owner, its place, and its id to open the sheet of the owner on it */
export type ItemPlace = Pick<
  ItemRecord,
  'id' | 'ownerType' | 'ownerId' | 'ownerName' | 'ownerClass' | 'ownerClassId' | 'folder' | 'archived' | 'locationLabel'
>

/**
 * Where an item of the buffer is, for its tile and for its card. The buffer gives the id of the owner only: its name and
 * its class come from the characters and the shared stashes read by the page; the id stands for the name until then.
 */
export function bufferPlace(entry: BufferedItem, characters: CharacterInfo[], stashes: StashInfo[]): ItemPlace {
  const character = characters.find((c) => c.id === entry.ownerId)
  const owner = character ?? stashes.find((s) => s.id === entry.ownerId)
  return {
    id: entry.itemId,
    // the places of a shared stash are its tabs (`stash-…`); the personal stash of a character is `stash`
    ownerType: entry.location.startsWith('stash-') ? 'stash' : 'character',
    ownerId: entry.ownerId,
    ownerName: owner?.name ?? entry.ownerId,
    ownerClass: character?.className ?? null,
    ownerClassId: character?.classId ?? null,
    folder: entry.folder,
    archived: character?.archived ?? false,
    locationLabel: entry.locationLabel,
  }
}
