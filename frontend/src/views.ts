/**
 * Files of the views loaded on demand (`onDemand`): each tab of the header, and the sheet of a character. A build puts
 * each one in a file of its own. Nothing else imports a tab.
 */
export const views = {
  characters: () => import('./components/CharactersView.vue'),
  items: () => import('./components/ItemsView.vue'),
  collection: () => import('./components/CollectionView.vue'),
  transfer: () => import('./components/TransferView.vue'),
  backup: () => import('./components/BackupView.vue'),
  scans: () => import('./components/ScansView.vue'),
  characterSheet: () => import('./components/CharacterDetail.vue'),
}
