import { computed } from 'vue'
import { store } from './store'

export type Lang = 'en' | 'fr'

const en = {
  // en-tête
  'tab.characters': 'Characters',
  'tab.items': 'Items',
  'stats': '{active} active · {archived} archived · {items} items',
  'game.running': '● Game running',
  'game.runningHint': 'Close the game before moving characters',
  'rescan': 'Reload saves',
  'rescan.done': 'Saves reloaded',
  'scan.last': 'Last scan: {date}',
  'scan.next': 'next automatic scan: {date}',
  'scan.off': 'automatic scan disabled',
  'settings': 'Settings',
  'banner.offline': 'The Java backend is not responding. Start it (<code>./start.sh</code>) and reload the page.',
  'banner.noSaves': 'Saves folder not found:',
  'change': 'Change',
  'offline': 'Backend unreachable: is it running?',

  // dialogues
  'cancel': 'Cancel',
  'confirm': 'Confirm',
  'ok': 'OK',
  'activeCharacters': 'Active characters',
  'folder.quoted': '“{name}”',
  'move.restored': '{names} restored to {folder}',
  'move.archived': '{names} archived in {folder}',
  'move.gameTitle': 'Diablo II: Resurrected is running',
  'move.gameText':
    'The game may overwrite the files of a loaded character. Only move characters that are not currently in a game, then go back to the character selection screen so the game picks up the new list.',
  'move.force': 'Move anyway',
  'folder.newTitle': 'New archive folder',
  'folder.newText': 'Characters stored in a subfolder are no longer visible in the game.',
  'folder.create': 'Create',
  'folder.placeholder': 'e.g. Rune mules',
  'folder.created': 'Folder “{name}” created',
  'folder.renameTitle': 'Rename folder',
  'folder.rename': 'Rename',
  'folder.renamed': 'Folder renamed to “{name}”',
  'folder.deleteTitle': 'Delete folder',
  'folder.deleteText': 'Delete the empty folder “{name}”?',
  'folder.delete': 'Delete',
  'folder.deleted': 'Folder “{name}” deleted',
  'folder.deleteOnlyEmpty': 'Only an empty folder can be deleted',

  // réglages
  'settings.title': 'Settings',
  'settings.savesDir': 'Saves folder',
  'settings.you': 'you',
  'settings.language': 'Language (interface and items)',
  'settings.scanInterval': 'Automatic scan of the saves',
  'settings.scanEvery': 'every',
  'settings.minutes': 'minutes',
  'settings.scanHint': '0 = disabled. Each scan is recorded in the database; you can always reload by hand with ⟳.',
  'settings.save': 'Save',
  'settings.saved': 'Settings saved',

  // barre latérale
  'sidebar.title': 'Locations',
  'sidebar.new': '+ New folder',
  'sidebar.hint':
    'Drag characters onto a folder to archive them, or onto <b>Active characters</b> to give them back to the game.',

  // personnages
  'chars.title': 'Characters',
  'chars.invisible': 'hidden from the game',
  'chars.invisibleHint': 'The game does not see these characters',
  'chars.filter': 'Filter by name…',
  'chars.sort': 'Sort',
  'chars.classFilter': 'Filter by class',
  'chars.allClasses': 'All classes',
  'sort.name': 'Name',
  'sort.level': 'Level',
  'sort.date': 'Last played',
  'chars.selectAll': 'Select all',
  'chars.unselectAll': 'Unselect all',
  'chars.selected': '{n} selected',
  'loading': 'Loading…',
  'chars.noMatch': 'No character matches.',
  'chars.empty': 'No character in this folder.',
  'chars.dropHint': 'Drag characters here from “Active characters”.',
  'chars.level': 'lvl {n}',
  'dead': 'Dead',
  'partial': '⚠ partial read',
  'chars.items': '{n} items',

  // menu déplacer
  'move.to': 'Move to…',
  'move.archiveTo': 'Archive to…',
  'move.restoreOption': '↩ Active characters (restore)',
  'move.folderOption': 'Folder: {name}',
  'move.newFolder': '+ New folder…',

  // détail personnage
  'detail.levelLine': '{cls} level {n}',
  'detail.archived': 'Archived: {folder}',
  'detail.gold': 'Gold: {gold} / stash {stash}',
  'close': 'Close',
  'detail.restore': 'Restore to the game',
  'detail.filter': 'Filter items…',
  'detail.partial': '⚠ Partial read: {error}',
  'detail.files': 'Files: {files} · modified {date}',
  'detail.noItems': 'No items',
  'detail.pick': 'Click an item to see its properties.',
  'group.equipped': 'Equipment',
  'group.mercenary': 'Mercenary',
  'group.inventory': 'Inventory',
  'group.belt': 'Belt',
  'group.cube': 'Horadric Cube',
  'group.stash': 'Personal stash',
  'group.corpse': 'Corpse',
  'group.golem': 'Iron Golem',
  'group.cursor': 'Cursor',
  'group.other': 'Other',

  // objets
  'items.search': 'Search an item, a property…',
  'items.searchLabel': 'Search',
  'items.help':
    'Words = AND · <kbd>|</kbd> = OR · <kbd>-word</kbd> excludes · <kbd>"…"</kbd> exact phrase. Accents ignored.',
  'items.location': 'Location',
  'items.all': 'All',
  'items.active': 'Active',
  'items.archived': 'Archived',
  'items.quality': 'Quality',
  'items.type': 'Type',
  'items.options': 'Options',
  'items.etherealOnly': 'Ethereal only',
  'items.minSockets': 'Min. sockets',
  'items.owner': 'Owner',
  'items.reset': 'Reset filters',
  'items.count': 'item(s)',
  'items.searching': 'searching…',
  'items.sortBy': 'Sort by',
  'sort.quality': 'Quality',
  'sort.owner': 'Owner',
  'sort.levelReq': 'Required level',
  'items.none': 'No item matches the search.',
  'ethereal': 'ethereal',
  'items.sockets': '{used}/{total} sockets',
  'items.more': 'Show more ({n} remaining)',
  'items.ownerLabel': 'Owner:',
  'items.locationLabel': 'Location:',
  'items.archivedIn': 'Archived in “{folder}”',
  'items.pick': 'Select an item to see its full description.<br />Arrow keys ↑ ↓ to navigate.',

  // infobulle
  'tier.normal': 'Normal',
  'tier.exceptional': 'Exceptional',
  'tier.elite': 'Elite',
  'tip.defense': 'Defense: {n}',
  'tip.durability': 'Durability: {n} of {max}',
  'tip.quantity': 'Quantity: {n}',
  'tip.levelReq': 'Required Level: {n}',
  'tip.unidentified': 'Unidentified',
  'tip.ethSocketed': 'Ethereal (Cannot be Repaired), Socketed ({n})',
  'tip.ethereal': 'Ethereal (Cannot be Repaired)',
  'tip.socketed': 'Socketed ({n})',
  'tip.setBonuses': 'Set bonuses',
  'tip.socketedItems': 'Socketed',
}

type Key = keyof typeof en

const fr: Record<Key, string> = {
  'tab.characters': 'Personnages',
  'tab.items': 'Objets',
  'stats': '{active} actifs · {archived} archivés · {items} objets',
  'game.running': '● Jeu lancé',
  'game.runningHint': 'Fermez le jeu avant de déplacer des personnages',
  'rescan': 'Relire les sauvegardes',
  'rescan.done': 'Sauvegardes relues',
  'scan.last': 'Dernier scan : {date}',
  'scan.next': 'prochain scan automatique : {date}',
  'scan.off': 'scan automatique désactivé',
  'settings': 'Réglages',
  'banner.offline': 'Le backend Java ne répond pas. Lancez-le (<code>./start.sh</code>) puis rechargez la page.',
  'banner.noSaves': 'Dossier des sauvegardes introuvable :',
  'change': 'Changer',
  'offline': 'Backend injoignable : est-il démarré ?',

  'cancel': 'Annuler',
  'confirm': 'Confirmer',
  'ok': 'Valider',
  'activeCharacters': 'Personnages actifs',
  'folder.quoted': '« {name} »',
  'move.restored': '{names} restauré(s) dans {folder}',
  'move.archived': '{names} archivé(s) dans {folder}',
  'move.gameTitle': 'Diablo II: Resurrected est lancé',
  'move.gameText':
    "Le jeu risque de réécrire les fichiers d'un personnage chargé. Déplacez uniquement des personnages qui ne sont pas en cours de partie, puis revenez à l'écran de sélection pour que le jeu voie la nouvelle liste.",
  'move.force': 'Déplacer quand même',
  'folder.newTitle': 'Nouveau dossier d’archive',
  'folder.newText': 'Les personnages rangés dans un sous-dossier ne sont plus visibles dans le jeu.',
  'folder.create': 'Créer',
  'folder.placeholder': 'ex. Mules runes',
  'folder.created': 'Dossier « {name} » créé',
  'folder.renameTitle': 'Renommer le dossier',
  'folder.rename': 'Renommer',
  'folder.renamed': 'Dossier renommé en « {name} »',
  'folder.deleteTitle': 'Supprimer le dossier',
  'folder.deleteText': 'Supprimer le dossier vide « {name} » ?',
  'folder.delete': 'Supprimer',
  'folder.deleted': 'Dossier « {name} » supprimé',
  'folder.deleteOnlyEmpty': 'Seul un dossier vide peut être supprimé',

  'settings.title': 'Réglages',
  'settings.savesDir': 'Dossier des sauvegardes',
  'settings.you': 'vous',
  'settings.language': 'Langue (interface et objets)',
  'settings.scanInterval': 'Scan automatique des sauvegardes',
  'settings.scanEvery': 'toutes les',
  'settings.minutes': 'minutes',
  'settings.scanHint': '0 = désactivé. Chaque scan est enregistré en base de données ; ⟳ relit les sauvegardes à tout moment.',
  'settings.save': 'Enregistrer',
  'settings.saved': 'Réglages enregistrés',

  'sidebar.title': 'Emplacements',
  'sidebar.new': '+ Nouveau dossier',
  'sidebar.hint':
    'Glissez des personnages sur un dossier pour les archiver, ou sur <b>Personnages actifs</b> pour les rendre au jeu.',

  'chars.title': 'Personnages',
  'chars.invisible': 'invisible dans le jeu',
  'chars.invisibleHint': 'Le jeu ne voit pas ces personnages',
  'chars.filter': 'Filtrer par nom…',
  'chars.sort': 'Trier',
  'chars.classFilter': 'Filtrer par classe',
  'chars.allClasses': 'Toutes les classes',
  'sort.name': 'Nom',
  'sort.level': 'Niveau',
  'sort.date': 'Dernière partie',
  'chars.selectAll': 'Tout sélectionner',
  'chars.unselectAll': 'Tout désélectionner',
  'chars.selected': '{n} sélectionné(s)',
  'loading': 'Chargement…',
  'chars.noMatch': 'Aucun personnage ne correspond.',
  'chars.empty': 'Aucun personnage dans ce dossier.',
  'chars.dropHint': 'Glissez des personnages ici depuis « Personnages actifs ».',
  'chars.level': 'niv. {n}',
  'dead': 'Mort',
  'partial': '⚠ lecture partielle',
  'chars.items': '{n} objets',

  'move.to': 'Déplacer vers…',
  'move.archiveTo': 'Archiver vers…',
  'move.restoreOption': '↩ Personnages actifs (restaurer)',
  'move.folderOption': 'Dossier : {name}',
  'move.newFolder': '+ Nouveau dossier…',

  'detail.levelLine': '{cls} niveau {n}',
  'detail.archived': 'Archivé : {folder}',
  'detail.gold': 'Or : {gold} / coffre {stash}',
  'close': 'Fermer',
  'detail.restore': 'Restaurer dans le jeu',
  'detail.filter': 'Filtrer les objets…',
  'detail.partial': '⚠ Lecture partielle : {error}',
  'detail.files': 'Fichiers : {files} · modifié le {date}',
  'detail.noItems': 'Aucun objet',
  'detail.pick': 'Cliquez sur un objet pour voir ses propriétés.',
  'group.equipped': 'Équipement',
  'group.mercenary': 'Mercenaire',
  'group.inventory': 'Inventaire',
  'group.belt': 'Ceinture',
  'group.cube': 'Cube horadrique',
  'group.stash': 'Coffre personnel',
  'group.corpse': 'Cadavre',
  'group.golem': 'Golem de fer',
  'group.cursor': 'Curseur',
  'group.other': 'Autre',

  'items.search': 'Rechercher un objet, une propriété…',
  'items.searchLabel': 'Recherche',
  'items.help':
    'Mots = ET · <kbd>|</kbd> = OU · <kbd>-mot</kbd> exclut · <kbd>"…"</kbd> expression exacte. Accents ignorés.',
  'items.location': 'Emplacement',
  'items.all': 'Tous',
  'items.active': 'Actifs',
  'items.archived': 'Archivés',
  'items.quality': 'Qualité',
  'items.type': 'Type',
  'items.options': 'Options',
  'items.etherealOnly': 'Éthérés uniquement',
  'items.minSockets': 'Châsses min.',
  'items.owner': 'Propriétaire',
  'items.reset': 'Réinitialiser les filtres',
  'items.count': 'objet(s)',
  'items.searching': 'recherche…',
  'items.sortBy': 'Trier par',
  'sort.quality': 'Qualité',
  'sort.owner': 'Propriétaire',
  'sort.levelReq': 'Niveau requis',
  'items.none': 'Aucun objet ne correspond à la recherche.',
  'ethereal': 'éthéré',
  'items.sockets': '{used}/{total} châsses',
  'items.more': 'Afficher plus ({n} restants)',
  'items.ownerLabel': 'Propriétaire :',
  'items.locationLabel': 'Emplacement :',
  'items.archivedIn': 'Archivé dans « {folder} »',
  'items.pick': 'Sélectionnez un objet pour afficher sa description complète.<br />Flèches ↑ ↓ pour naviguer.',

  'tier.normal': 'Normal',
  'tier.exceptional': 'Exceptionnel',
  'tier.elite': 'Élite',
  'tip.defense': 'Défense : {n}',
  'tip.durability': 'Durabilité : {n} sur {max}',
  'tip.quantity': 'Quantité : {n}',
  'tip.levelReq': 'Niveau requis : {n}',
  'tip.unidentified': 'Non identifié',
  'tip.ethSocketed': 'Éthéré (ne peut pas être réparé), serti ({n})',
  'tip.ethereal': 'Éthéré (ne peut pas être réparé)',
  'tip.socketed': 'Serti ({n})',
  'tip.setBonuses': "Bonus d'ensemble",
  'tip.socketedItems': 'Enchâssé',
}

const DICTS: Record<Lang, Record<Key, string>> = { en, fr }

/** Exemples de recherche proposés dans l'onglet Objets. */
export const SEARCH_EXAMPLES: Record<Lang, string[]> = {
  en: ['shako', 'ber|jah', '"all resistances"', 'grand charm life', 'ethereal socketed', '-normal rune'],
  fr: ['shako', 'ber|jah', '"toutes les résistances"', 'charme majeur vie', 'éthéré serti', '-normal rune'],
}

/** Langue courante : celle des réglages du backend, l'anglais par défaut. */
export const lang = computed<Lang>(() => {
  const l = store.status?.language ?? localStorage.getItem('lang')
  return l === 'fr' ? 'fr' : 'en'
})

export const locale = computed(() => (lang.value === 'fr' ? 'fr-FR' : 'en-US'))

export function t(key: Key, params?: Record<string, string | number | null>): string {
  let s = DICTS[lang.value][key] ?? en[key] ?? key
  if (params) for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v ?? ''))
  return s
}

export function formatNumber(n: number): string {
  return n.toLocaleString(locale.value)
}

export function formatDate(ms: number): string {
  if (!ms) return ''
  return new Date(ms).toLocaleString(locale.value, {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}
