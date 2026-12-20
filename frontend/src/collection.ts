import { onActivated, onDeactivated, onMounted, onUnmounted, reactive, watch } from 'vue'
import {
  api,
  type CollectionRestored,
  type CollectionStart,
  type CollectionStartChoice,
  type CollectionView,
  type CurrentCollection,
} from './api'
import { formatDate, formatNumber, t } from './i18n'
import { store } from './store'

/**
 * Collection du mode affiché, pour l'onglet Collection. API :
 * - `followCollection()`, dans le `setup` de la vue : lit la collection à chaque affichage de l'onglet, puis à chaque
 *   changement des sauvegardes (`store.revision`) ou du mode affiché tant qu'il est affiché ; chaque lecture qui
 *   apporte des nouveautés les efface (`markCollectionSeen`) ;
 * - `collection.view`, `collection.loading`, `collection.error` (réactifs) : ce que la vue montre ;
 * - `startCollection(choix)`, `restoreCollection(jour)`, `markCollectionSeen()` : ce que change l'utilisateur ; chaque
 *   refus est levé.
 */
export const collection = reactive({
  /** dernière vue lue ; null tant qu'aucune lecture n'a réussi */
  view: null as CollectionView | null,
  /** une lecture est en cours */
  loading: false,
  /** message du dernier échec de lecture (langue de l'interface), null après une lecture réussie */
  error: null as string | null,
})

/** lit la collection du mode affiché ; un échec garde son message, la vue précédente reste */
export async function loadCollection(): Promise<void> {
  collection.loading = true
  try {
    collection.view = await api.collection()
    collection.error = null
  } catch (e) {
    collection.error = (e as Error).message
  } finally {
    collection.loading = false
  }
}

/** démarre la collection du mode affiché, puis la relit ; renvoie ce qui a été repris. Un refus est levé. */
export async function startCollection(choice: CollectionStartChoice): Promise<CollectionStart> {
  const start = await api.startCollection(choice)
  await loadCollection()
  return start
}

/**
 * remplace la collection du mode affiché par sa copie du dossier daté `day`, puis la consulte (l'onglet la montre : ses
 * nouveautés sont vues) ; renvoie la restauration. Un refus est levé, sans relecture.
 */
export async function restoreCollection(day: string): Promise<CollectionRestored> {
  const restored = await api.restoreCollection(day)
  await consult()
  return restored
}

/**
 * Efface les nouveautés de la collection du mode affiché : le compteur du statut (pastille de l'onglet) passe à 0 sans
 * attendre le statut suivant. La vue lue garde les nouveautés qu'elle montre. Un refus est levé, le compteur reste.
 */
export async function markCollectionSeen(): Promise<void> {
  await api.markCollectionSeen()
  if (store.status) store.status.collectionNovelties = 0
}

/**
 * Consultation : lit la collection, puis efface ses nouveautés si la vue lue en a. Un effacement refusé est passé
 * sous silence (le compteur reste, la consultation suivante réessaie).
 */
async function consult(): Promise<void> {
  await loadCollection()
  // lecture échouée : la vue gardée est d'avant, ses nouveautés ne sont pas celles du moment
  if (!collection.error && collection.view!.novelties > 0) await markCollectionSeen().catch(() => {})
}

/**
 * vue de la collection, gardée en vie (`KeepAlive`) : consultée à chaque affichage, puis à chaque changement des
 * sauvegardes ou du mode affiché tant qu'elle est affichée
 */
export function followCollection(): void {
  let shown = false
  function show() {
    if (shown) return
    shown = true
    void consult()
  }
  const hide = () => (shown = false)
  // sous KeepAlive, le premier affichage passe par les deux : le premier venu consulte
  onMounted(show)
  onActivated(show)
  onDeactivated(hide)
  onUnmounted(hide)
  watch([() => store.revision, () => store.status?.gameMode.gameKind, () => store.status?.gameMode.hardcore], () => {
    if (shown) void consult()
  })
}

/** pourcentage trouvé, arrondi à l'entier inférieur (100 % seulement quand tout est trouvé) ; 0 si rien à trouver */
export function collectionPercent(found: number, total: number): number {
  return total === 0 ? 0 : Math.floor((found * 100) / total)
}

/** début et trouvailles d'une collection commencée */
export function collectionSummary(startedAt: number, found: number): string {
  return t('collection.restore.summary', { started: formatDate(startedAt), found: formatNumber(found) })
}

/** une collection actuelle : commencée, pas commencée ou illisible (une `CollectionView` convient aussi) */
export function currentCollectionSummary(c: CurrentCollection): string {
  if (c.state === 'started') return collectionSummary(c.startedAt!, c.found!)
  return t(c.state === 'notStarted' ? 'collection.restore.notStarted' : 'collection.restore.unreadable')
}
