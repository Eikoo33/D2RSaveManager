import type { FavouriteItem, ItemRecord } from './api'
import { SLOTS } from './dollSlots'
import { t } from './i18n'

type Key = Parameters<typeof t>[0]

/** nom d'un propriétaire (personnage ou coffre) dans les listes de propriétaires : archivé, suivi de son dossier */
export const ownerLabel = (o: { name: string; folder: string; archived: boolean }): string =>
  o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name

/** nom de l'emplacement d'équipement `slot` (1 à 12) ; « (jeu d'armes 2) » pour les armes secondaires */
function slotName(slot: number): string | undefined {
  const s = SLOTS.find((d) => d.locations.includes(slot))
  if (!s) return undefined
  const name = t(`layout.slot.${s.key}` as Key)
  return s.locations.indexOf(slot) === 1 ? `${name} (${t('layout.weaponSet', { n: 2 })})` : name
}

/**
 * nom d'un emplacement d'après sa clé (`ItemRecord.location`) : groupe de la fiche d'un personnage, onglet d'un coffre
 * partagé, ou emplacement d'équipement, dont `x` est le numéro (seul l'équipement est nommé pour un numéro hors du jeu)
 */
export function locationLabel(location: string, x: number): string {
  const tab = /^stash-tab-(\d+)$/.exec(location)
  if (tab) return t('stash.tabN', { n: tab[1] })
  if (location.startsWith('stash-')) return t(`stash.${location.slice('stash-'.length)}` as Key)
  if (location !== 'equipped') return t(`group.${location}` as Key)
  const slot = slotName(x)
  return slot ? `${t('group.equipped')} — ${slot}` : t('group.equipped')
}

/** endroit d'un objet : celui d'un objet lu, ou le dernier où un favori a été vu (`FavouriteLastSeen`) */
type Place = Pick<ItemRecord, 'ownerName' | 'folder' | 'archived' | 'location' | 'x'>

/** propriétaire d'un objet (archivé, suivi de son dossier) */
export const recordOwner = (r: Place): string =>
  ownerLabel({ name: r.ownerName, folder: r.folder, archived: r.archived })

/** où est un objet : son propriétaire (archivé, suivi de son dossier), puis sa place */
export const recordPlace = (r: Place): string => `${recordOwner(r)} · ${locationLabel(r.location, r.x)}`

/** mention d'un favori introuvable : le dernier endroit où un scan l'a vu, s'il y en a un */
export const notFoundText = (e: Pick<FavouriteItem, 'lastSeen'>): string =>
  e.lastSeen ? t('favourites.notFoundLastSeen', { place: recordPlace(e.lastSeen) }) : t('favourites.notFound')
