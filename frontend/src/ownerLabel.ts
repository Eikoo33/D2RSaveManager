import type { FavouriteItem, ItemRecord } from './api'
import { SLOTS } from './dollSlots'
import { t } from './i18n'
import { withSet } from './weaponSets'

type Key = Parameters<typeof t>[0]

/** name of an owner (character or stash) in the lists of owners: followed by its folder when archived */
export const ownerLabel = (o: { name: string; folder: string; archived: boolean }): string =>
  o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name

/** name of the equipment slot `slot` (1 to 12); "(weapon set II)" for those of the weapon set II */
export function slotName(slot: number): string | undefined {
  const s = SLOTS.find((d) => d.locations.includes(slot))
  if (!s) return undefined
  const name = t(`layout.slot.${s.key}` as Key)
  return s.locations.indexOf(slot) === 1 ? withSet(name, 1) : name
}

/**
 * name of a location from its key (`ItemRecord.location`): group of the sheet of a character, tab of a shared stash, or
 * equipment slot, whose number is `x` (a number outside the game names the equipment only)
 */
export function locationLabel(location: string, x: number): string {
  const tab = /^stash-tab-(\d+)$/.exec(location)
  if (tab) return t('stash.tabN', { n: tab[1] })
  if (location.startsWith('stash-')) return t(`stash.${location.slice('stash-'.length)}` as Key)
  if (location !== 'equipped') return t(`group.${location}` as Key)
  const slot = slotName(x)
  return slot ? `${t('group.equipped')} — ${slot}` : t('group.equipped')
}

/** place of an item: the one of an item read, or the last one where a favourite was seen (`FavouriteLastSeen`) */
type Place = Pick<ItemRecord, 'ownerName' | 'folder' | 'archived' | 'location' | 'x'>

/** owner of an item (followed by its folder when archived) */
export const recordOwner = (r: Place): string =>
  ownerLabel({ name: r.ownerName, folder: r.folder, archived: r.archived })

/** where an item is: its owner (followed by its folder when archived), then its place */
export const recordPlace = (r: Place): string => `${recordOwner(r)} · ${locationLabel(r.location, r.x)}`

/** mention of a favourite not found: the last place where a scan has seen it, if any */
export const notFoundText = (e: Pick<FavouriteItem, 'lastSeen'>): string =>
  e.lastSeen ? t('favourites.notFoundLastSeen', { place: recordPlace(e.lastSeen) }) : t('favourites.notFound')
