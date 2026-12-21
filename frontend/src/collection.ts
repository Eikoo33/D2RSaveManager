import { onActivated, onDeactivated, onMounted, onUnmounted, reactive, watch } from 'vue'
import {
  api,
  type ApiError,
  type CollectionChoice,
  type CollectionRestored,
  type CollectionView,
  type CurrentCollection,
  type DatedCollectionDeleted,
  type DatedChoice,
  type DatedCollections,
  type DatedOutcome,
} from './api'
import { formatDate, formatNumber, t } from './i18n'
import { changed, store } from './store'

/**
 * Collection du mode affiché, pour l'onglet Collection. API :
 * - `followCollection()`, dans le `setup` de la vue : consulte la collection à chaque affichage de l'onglet, puis à
 *   chaque changement des sauvegardes (`store.revision`) ou du mode affiché tant qu'il est affiché ;
 * - `collection.view`, `collection.loading`, `collection.error` (réactifs) : ce que la vue montre ;
 * - `collection.choice`, `collection.dated` (réactifs) : la collection montrée (globale, datée ou trophée), la
 *   collection datée et les trophées du mode affiché ;
 * - `chooseCollection(choix)` : montre une autre collection ;
 * - `restoreCollection(jour)`, `markCollectionSeen()`, `startDatedCollection()`, `deleteDatedCollection()` : ce que
 *   change l'utilisateur ; chaque refus est levé.
 *
 * Une consultation lit la collection datée et les trophées, revient à la collection globale si celle choisie ne se
 * montre pas (ou plus), puis lit la collection choisie. Elle efface ensuite les nouveautés si la vue lue en a ou si le
 * statut en compte. Elle ne les efface jamais pour un trophée (en lecture seule), ni après une lecture échouée.
 */
export const collection = reactive({
  /** dernière vue lue ; null tant qu'aucune lecture n'a réussi */
  view: null as CollectionView | null,
  /** une lecture est en cours */
  loading: false,
  /** message du dernier échec de lecture (langue de l'interface), null après une lecture réussie */
  error: null as string | null,
  /** collection montrée : la globale, tant que l'utilisateur n'en choisit pas une autre */
  choice: { which: 'global' } as CollectionChoice,
  /** collection datée et trophées du mode affiché ; null tant qu'ils ne sont pas lus, ou si leur lecture a échoué */
  dated: null as DatedCollections | null,
})

const GLOBAL: CollectionChoice = { which: 'global' }

/** refus d'une collection datée ou d'un trophée disparu depuis la lecture de la collection datée */
const GONE: (string | null)[] = ['DATED_COLLECTIONS_TURNED_OFF', 'DATED_COLLECTION_NOT_FOUND', 'TROPHY_NOT_FOUND']

/** lit la collection choisie ; un échec garde son message, la vue précédente reste. Renvoie le code d'un refus. */
export async function loadCollection(): Promise<string | null> {
  collection.loading = true
  try {
    collection.view = await api.collection(collection.choice)
    collection.error = null
    return null
  } catch (e) {
    collection.error = (e as Error).message
    return (e as ApiError).code
  } finally {
    collection.loading = false
  }
}

/** la collection choisie se montre : la globale toujours, une collection datée lisible ou un trophée existant */
function showable(choice: CollectionChoice): boolean {
  if (choice.which === 'global') return true
  const d = collection.dated
  if (!d?.enabled) return false
  if (choice.which === 'dated') return ['inProgress', 'paused', 'complete'].includes(d.dated.state)
  return d.trophies.some((trophy) => trophy.startedAt === choice.started)
}

/** montre une autre collection : la consulte */
export async function chooseCollection(choice: CollectionChoice): Promise<void> {
  collection.choice = choice
  await consult()
}

/**
 * commence la collection datée du mode affiché, puis la montre. Un refus est levé, rien ne change : la collection datée
 * est relue d'abord (elle a pu changer depuis sa lecture : commencée, ou réglage coupé ailleurs).
 */
export async function startDatedCollection(): Promise<void> {
  await rereadIfRefused(api.startDatedCollection())
  collection.choice = { which: 'dated' }
  changed()
}

/**
 * supprime la collection datée du mode affiché, puis revient à la collection globale ; renvoie les trouvailles
 * perdues et le fichier mis de côté. Un refus est levé, rien ne change, après une relecture comme pour le début.
 */
export async function deleteDatedCollection(): Promise<DatedCollectionDeleted> {
  const deleted = await rereadIfRefused(api.deleteDatedCollection())
  collection.choice = GLOBAL
  changed()
  return deleted
}

/** requête d'un début ou d'une suppression : un refus est levé après une nouvelle consultation */
async function rereadIfRefused<T>(request: Promise<T>): Promise<T> {
  try {
    return await request
  } catch (e) {
    await consult()
    throw e
  }
}

/**
 * remplace la collection du mode affiché par sa copie du dossier daté `day`, puis la consulte (l'onglet la montre : ses
 * nouveautés sont vues) ; renvoie la restauration. `dated` : le choix entre la collection datée de la copie et celle en
 * cours. Un refus est levé, sans relecture.
 */
export async function restoreCollection(day: string, dated?: DatedChoice): Promise<CollectionRestored> {
  const restored = await api.restoreCollection(day, dated)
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
 * Consultation : lit la collection, puis efface les nouveautés si la vue lue en a ou si le statut en compte. Jamais
 * pour un trophée, ni après une lecture échouée. Un effacement refusé est passé sous silence (le compteur reste, la
 * consultation suivante réessaie).
 */
async function consult(): Promise<void> {
  try {
    collection.dated = await api.datedCollections()
  } catch {
    // illisibles : rien d'elles ne se montre, la collection globale reste
    collection.dated = null
  }
  if (!showable(collection.choice)) collection.choice = GLOBAL
  const refused = await loadCollection()
  // disparue depuis : relue, la collection globale prend sa place (elle n'est jamais refusée ainsi)
  if (collection.choice.which !== 'global' && GONE.includes(refused)) return chooseCollection(GLOBAL)
  // lecture échouée : la vue gardée est d'avant, ses nouveautés ne sont pas celles du moment. Le statut compte celles de
  // la collection datée en cours : la globale montrée peut ne pas en avoir, l'effacement vaut pour les deux
  if (collection.choice.which === 'trophy' || collection.error) return
  if (collection.view!.novelties > 0 || store.status?.collectionNovelties) await markCollectionSeen().catch(() => {})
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
  watch(
    () => store.revision,
    () => {
      if (shown) void consult()
    },
  )
  // un autre mode : sa collection globale
  watch([() => store.status?.gameMode.gameKind, () => store.status?.gameMode.hardcore], () => {
    collection.choice = GLOBAL
    if (shown) void consult()
  })
}

/** pourcentage trouvé, arrondi à l'entier inférieur (100 % seulement quand tout est trouvé) ; 0 si rien à trouver */
export function collectionPercent(found: number, total: number): number {
  return total === 0 ? 0 : Math.floor((found * 100) / total)
}

/**
 * pourcentage trouvé écrit dans le format de la langue (« 82% », « 82 % ») : « <1% » quand il y a des trouvailles mais
 * que l'arrondi donne 0. L'autre bout n'a pas besoin de cas : l'arrondi inférieur ne donne 100 que si tout est trouvé
 */
export function collectionPercentText(found: number, total: number): string {
  const percent = collectionPercent(found, total)
  if (found > 0 && percent === 0) return t('collection.percentBelowOne')
  return t('stats.percent', { n: formatNumber(percent) })
}

/** début et trouvailles d'une collection commencée, au singulier pour une trouvaille */
export function collectionSummary(startedAt: number, found: number): string {
  const key = found === 1 ? 'collection.restore.summaryOne' : 'collection.restore.summary'
  return t(key, { started: formatDate(startedAt), found: formatNumber(found) })
}

/** une collection actuelle : commencée, pas commencée ou illisible (une `CollectionView` convient aussi) */
export function currentCollectionSummary(c: CurrentCollection): string {
  if (c.state === 'started') return collectionSummary(c.startedAt!, c.found!)
  return t(c.state === 'notStarted' ? 'collection.restore.notStarted' : 'collection.restore.unreadable')
}

/**
 * ce qu'une restauration ou un import a fait de la collection datée apportée (`outcome`) et de celle en cours (déjà
 * gagnée : `wonAsTrophy` ; mise de côté dans `setAside`), en phrases ; aucune quand rien n'a changé
 */
export function datedOutcomeSentences(outcome: DatedOutcome, setAside: string | null, wonAsTrophy: boolean): string[] {
  const sentences = outcome === 'none' ? [] : [t(`collection.datedOutcome.${outcome}`)]
  if (wonAsTrophy) sentences.push(t('collection.datedOutcome.won'))
  if (setAside) sentences.push(t('collection.datedOutcome.setAside', { path: setAside }))
  return sentences
}
