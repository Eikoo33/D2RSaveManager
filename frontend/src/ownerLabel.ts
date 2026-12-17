import type { ItemRecord } from './api'
import { t } from './i18n'

/** nom d'un propriétaire (personnage ou coffre) dans les listes de propriétaires : archivé, suivi de son dossier */
export const ownerLabel = (o: { name: string; folder: string; archived: boolean }): string =>
  o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name

/** où est un objet lu : son propriétaire (archivé, suivi de son dossier), puis sa place */
export const recordPlace = (r: ItemRecord): string =>
  `${ownerLabel({ name: r.ownerName, folder: r.folder, archived: r.archived })} · ${r.locationLabel}`
