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
import { formatDate, formatDays, formatNumber, t, tCount } from './i18n'
import { changed, store } from './store'

/**
 * Collection of the mode shown, for the Collection tab. API:
 * - `followCollection()`, in the `setup` of the view: consults the collection at each showing of the tab, then at each
 *   change of the saves (`store.revision`) or of the mode shown, as long as the tab is shown;
 * - `collection.view`, `collection.loading`, `collection.error` (reactive): what the view shows;
 * - `collection.choice`, `collection.dated` (reactive): the collection shown (global, dated or trophy), the dated
 *   collection and the trophies of the mode shown;
 * - `collectionOptions()`, `shownCollectionLabel()`: the collections that can be shown, and the label of the one shown;
 * - `chooseCollection(choice)`: shows another collection;
 * - `restoreCollection(day)`, `markCollectionSeen()`, `startDatedCollection()`, `deleteDatedCollection()`: what the
 *   user changes; each refusal is thrown.
 *
 * A consultation reads the dated collection and the trophies, goes back to the global collection when the chosen one
 * cannot be shown (or no longer), then reads the chosen collection. It then clears the new finds when the view read has
 * some or when the status counts some. It never clears them for a trophy (read-only), nor after a failed reading.
 */
export const collection = reactive({
  /** last view read; null as long as no reading has succeeded */
  view: null as CollectionView | null,
  /** a reading is in progress */
  loading: false,
  /** message of the last failed reading (language of the interface), null after a reading that succeeded */
  error: null as string | null,
  /** collection shown: the global one, as long as the user chooses no other */
  choice: { which: 'global' } as CollectionChoice,
  /** dated collection and trophies of the mode shown; null as long as they are not read, or when their reading failed */
  dated: null as DatedCollections | null,
})

const GLOBAL: CollectionChoice = { which: 'global' }

/** refusals of a dated collection or of a trophy gone since the dated collection was read */
const GONE: (string | null)[] = ['DATED_COLLECTIONS_TURNED_OFF', 'DATED_COLLECTION_NOT_FOUND', 'TROPHY_NOT_FOUND']

/** reads the chosen collection; a failure keeps its message, the previous view stays. Returns the code of a refusal. */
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

/** a line of the list of the collections: a collection that can be shown and its label */
export interface CollectionOption {
  /** unique in the list */
  key: string
  choice: CollectionChoice
  label: string
}

/** key of a collection in the list: `global`, `dated` or `trophy:<start>` */
export const collectionKey = (c: CollectionChoice) => (c.which === 'trophy' ? `trophy:${c.started}` : c.which)

/**
 * collections of the mode shown that can be shown: always the global one, then the dated one when it reads, then each
 * trophy, as long as the dated collections are read and turned on
 */
export function collectionOptions(): CollectionOption[] {
  const list: CollectionOption[] = [{ key: 'global', choice: GLOBAL, label: t('collection.choice.global') }]
  const d = collection.dated
  if (!d?.enabled) return list
  const { state, startedAt } = d.dated
  if (state === 'inProgress' || state === 'paused' || state === 'complete') {
    const label = t('collection.choice.dated', { date: formatDate(startedAt!) })
    list.push({
      key: 'dated',
      choice: { which: 'dated' },
      label: state === 'inProgress' ? label : t(`collection.choice.${state}`, { label }),
    })
  }
  for (const { startedAt: started, endedAt } of d.trophies) {
    const choice: CollectionChoice = { which: 'trophy', started }
    const label = t('collection.choice.trophy', {
      start: formatDate(started),
      end: formatDate(endedAt),
      duration: formatDays(endedAt - started),
    })
    list.push({ key: collectionKey(choice), choice, label })
  }
  return list
}

/**
 * label of the collection shown, the one of its line in the list. A dated collection just started is chosen before it
 * is read: until then the global collection is still the one on screen, and gives its label
 */
export function shownCollectionLabel(): string {
  const options = collectionOptions()
  const shown = options.find((o) => o.key === collectionKey(collection.choice)) ?? options[0]
  return shown.label
}

/** shows another collection: consults it */
export async function chooseCollection(choice: CollectionChoice): Promise<void> {
  collection.choice = choice
  await consult()
}

/**
 * starts the dated collection of the mode shown, then shows it. A refusal is thrown and nothing changes: the dated
 * collection is read again first (it may have changed since: started, or the setting turned off elsewhere).
 */
export async function startDatedCollection(): Promise<void> {
  await rereadIfRefused(api.startDatedCollection())
  collection.choice = { which: 'dated' }
  changed()
}

/**
 * deletes the dated collection of the mode shown, then goes back to the global collection; returns the finds lost and
 * the file set aside. A refusal is thrown and nothing changes, after a new reading, as for the start.
 */
export async function deleteDatedCollection(): Promise<DatedCollectionDeleted> {
  const deleted = await rereadIfRefused(api.deleteDatedCollection())
  collection.choice = GLOBAL
  changed()
  return deleted
}

/** request of a start or of a deletion: a refusal is thrown after a new consultation */
async function rereadIfRefused<T>(request: Promise<T>): Promise<T> {
  try {
    return await request
  } catch (e) {
    await consult()
    throw e
  }
}

/**
 * replaces the collection of the mode shown with its copy of the dated folder `day`, then consults it (the tab shows
 * it: its new finds are seen); returns the restoration. `dated`: the choice between the dated collection of the copy
 * and the one in progress. A refusal is thrown, without a new reading.
 */
export async function restoreCollection(day: string, dated?: DatedChoice): Promise<CollectionRestored> {
  const restored = await api.restoreCollection(day, dated)
  await consult()
  return restored
}

/**
 * Clears the new finds of the collection of the mode shown: the counter of the status (badge of the tab) goes to 0
 * without waiting for the next status. The view read keeps the new finds it shows. A refusal is thrown, the counter
 * stays.
 */
export async function markCollectionSeen(): Promise<void> {
  await api.markCollectionSeen()
  if (store.status) store.status.collectionNovelties = 0
}

/**
 * Consultation: reads the collection, then clears the new finds when the view read has some or when the status counts
 * some. Never for a trophy, nor after a failed reading. A refused clearing is silent (the counter stays, the next
 * consultation tries again).
 */
async function consult(): Promise<void> {
  try {
    collection.dated = await api.datedCollections()
  } catch {
    // not read: nothing of them is shown, the global collection stays
    collection.dated = null
  }
  const key = collectionKey(collection.choice)
  if (!collectionOptions().some((o) => o.key === key)) collection.choice = GLOBAL
  const refused = await loadCollection()
  // gone since: the global collection is read and takes its place (it is never refused this way)
  if (collection.choice.which !== 'global' && GONE.includes(refused)) return chooseCollection(GLOBAL)
  // failed reading: the view kept is an earlier one, its new finds are not the current ones. The status counts those of
  // the dated collection in progress: the global one shown may have none, the clearing covers both
  if (collection.choice.which === 'trophy' || collection.error) return
  if (collection.view!.novelties > 0 || store.status?.collectionNovelties) await markCollectionSeen().catch(() => {})
}

/**
 * view of the collection, kept alive (`KeepAlive`): consulted at each showing, then at each change of the saves or of
 * the mode shown, as long as it is shown
 */
export function followCollection(): void {
  let shown = false
  function show() {
    if (shown) return
    shown = true
    void consult()
  }
  const hide = () => (shown = false)
  // under KeepAlive, the first showing goes through both: the first one to come consults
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
  // another mode: its global collection
  watch([() => store.status?.gameMode.gameKind, () => store.status?.gameMode.hardcore], () => {
    collection.choice = GLOBAL
    if (shown) void consult()
  })
}

/** percentage found, rounded down to an integer (100 only when everything is found); 0 when there is nothing to find */
export function collectionPercent(found: number, total: number): number {
  return total === 0 ? 0 : Math.floor((found * 100) / total)
}

/**
 * percentage found, written in the format of the language ("82%" in English): "< 1%" when there are finds but the
 * rounding gives 0. The other end needs no case: rounding down gives 100 only when everything is found
 */
export function collectionPercentText(found: number, total: number): string {
  const percent = collectionPercent(found, total)
  return t('stats.percent', { n: found > 0 && percent === 0 ? '< 1' : formatNumber(percent) })
}

/** start and finds of a started collection, in the singular for one find */
export function collectionSummary(startedAt: number, found: number): string {
  return tCount('collection.restore.summary', found, { started: formatDate(startedAt), found: formatNumber(found) })
}

/** a current collection: started, not started or unreadable (a `CollectionView` fits too) */
export function currentCollectionSummary(c: CurrentCollection): string {
  if (c.state === 'started') return collectionSummary(c.startedAt!, c.found!)
  return t(c.state === 'notStarted' ? 'collection.restore.notStarted' : 'collection.restore.unreadable')
}

/**
 * what a restoration or an import did with the dated collection it brings (`outcome`) and with the one in progress
 * (already won: `wonAsTrophy`; set aside in `setAside`), in sentences; none when nothing changed
 */
export function datedOutcomeSentences(outcome: DatedOutcome, setAside: string | null, wonAsTrophy: boolean): string[] {
  const sentences = outcome === 'none' ? [] : [t(`collection.datedOutcome.${outcome}`)]
  if (wonAsTrophy) sentences.push(t('collection.datedOutcome.won'))
  if (setAside) sentences.push(t('collection.datedOutcome.setAside', { path: setAside }))
  return sentences
}
