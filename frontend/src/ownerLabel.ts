import { t } from './i18n'

/** nom d'un propriétaire (personnage ou coffre) dans les listes de propriétaires : archivé, suivi de son dossier */
export const ownerLabel = (o: { name: string; folder: string; archived: boolean }): string =>
  o.archived ? t('itemMove.archivedOwner', { name: o.name, folder: o.folder }) : o.name
