/**
 * Files of the views loaded on demand (`onDemand`): each tab of the header, and the sheet of a character. A build puts
 * each one in a file of its own. Nothing else imports a tab.
 */
export const views = {
  characters: () => import('./components/characters/CharactersView.vue'),
  items: () => import('./components/items/ItemsView.vue'),
  collection: () => import('./components/collection/CollectionView.vue'),
  transfer: () => import('./components/transfer/TransferView.vue'),
  backup: () => import('./components/backups/BackupView.vue'),
  scans: () => import('./components/scans/ScansView.vue'),
  characterSheet: () => import('./components/character-sheet/CharacterDetail.vue'),
}
