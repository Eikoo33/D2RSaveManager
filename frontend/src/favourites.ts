import { onMounted, onUnmounted, reactive, watch } from 'vue'
import { createAnswerOrder } from './answerOrder'
import { api, type FavouriteList, type FavouritesBufferResult, type FavouritesView, type ItemRecord } from './api'
import { t, tCount } from './i18n'
import { showBuffer } from './moveBuffer'
import { store, toast, toastError } from './store'

/**
 * Favourite lists, shared by the star of the item rows (sheets, Items tab), the Favourites sub-tab of Transfer and the
 * panel of the favourites under the buffer. API:
 * - `followFavourites()`, in the `setup` of a view: reads the lists when the first view that follows them opens, then
 *   once per change of the saves (`store.revision`) while a view is open, however many they are;
 * - `favourites.lists` (reactive), `listNames()`, `listsOf(id)`: what is read; `listsOf` also names, on the card of an
 *   item, the lists that hold it;
 * - `itemCount(list)`: the text of its number of items, wherever a list is named;
 * - `toggleFavourite(list, item, ticked)`, `createFavouriteList(name, item?)`: what the rows change; each failure is an
 *   error toast that gives the message of the backend;
 * - `changeFavourite`: the change of `toggleFavourite`, for the card of the overlay; each refusal is thrown;
 * - `createList`, `renameList`, `deleteList`, `addToList`, `putBackInList`, `removeFromList`, `favouritesToBuffer`:
 *   what the views of the favourites change; each refusal is thrown, for the view to show it in its place;
 *   `favouritesToBuffer` gives what became of the items, for the view to write it (`outcomeParts`);
 * - `addToFavouriteList(list, items, create?)`: what the selection bar changes; each refusal is an error toast.
 * Each route of the favourites returns the whole view: it replaces the lists.
 */
export const favourites = reactive({ lists: [] as FavouriteList[], loadError: null as string | null })

const order = createAnswerOrder()

/**
 * reads the lists; a failure is an error toast, and is kept until the next successful reading for a page without toasts
 * (the overlay). The lists then stay as they are. An answer or a failure older than the lists shown is dropped
 */
export async function readFavourites(): Promise<void> {
  const reading = order.ask()
  try {
    const { lists } = await api.favourites()
    if (order.isLate(reading)) return
    order.show(reading)
    favourites.lists = lists
    favourites.loadError = null
  } catch (e) {
    if (order.isLate(reading)) return
    favourites.loadError = (e as Error).message
    toastError(e)
  }
}

/** shows the lists that a change has returned */
function showLists({ lists }: FavouritesView) {
  order.show()
  favourites.lists = lists
}
/** applies the lists returned by a route of the favourites; a refusal is thrown, the lists stay as they are */
const apply = async (change: Promise<FavouritesView>): Promise<void> => showLists(await change)
export const createList = (name: string) => apply(api.createFavouriteList(name))
export const renameList = (name: string, newName: string) => apply(api.renameFavouriteList(name, newName))
export const deleteList = (name: string) => apply(api.deleteFavouriteList(name))
/** adds the item read `itemId` to the list */
export const addToList = (list: string, itemId: string) => apply(api.addFavourite(list, itemId))
/** adds the item read `itemId` to the list, at this index of its entries: the one it had before its removal */
export const putBackInList = (list: string, itemId: string, position: number) =>
  apply(api.addFavourite(list, itemId, position))
/** removes from the list the item that has the game identifier `id` (`FavouriteItem.id`) */
export const removeFromList = (list: string, id: string) => apply(api.removeFavourite(list, id))

/** what became of the chosen items of a list, put in the buffer: their names, by outcome */
export type BufferOutcome = Pick<FavouritesBufferResult, 'added' | 'alreadyInBuffer' | 'notFound' | 'firstCopyOnly'>

/**
 * Puts the items of the list that have these game identifiers (`FavouriteItem.id`) in the buffer (the list does not
 * change): shows the new buffer, applies the lists received, and gives what became of each item. A refusal is thrown.
 */
export async function favouritesToBuffer(list: string, ids: string[]): Promise<BufferOutcome> {
  const r = await api.favouritesToBuffer(list, ids)
  showLists(r.favourites)
  showBuffer(r.buffer)
  return r
}

/** the outcomes that name at least one item, in the order to write them, each with the key of its text (`{names}`) */
export function outcomeParts(outcome: BufferOutcome) {
  return (
    [
      { kind: 'added', key: 'favourites.added' },
      { kind: 'alreadyInBuffer', key: 'favourites.alreadyInBuffer' },
      { kind: 'notFound', key: 'favourites.notFoundNames' },
      { kind: 'firstCopyOnly', key: 'favourites.firstCopyOnly' },
    ] as const
  )
    .map((part) => ({ ...part, names: outcome[part.kind] }))
    .filter(({ names }) => names.length > 0)
}

/** names of the lists, in the order of the backend (by name, whatever the case) */
export function listNames(): string[] {
  return favourites.lists.map((l) => l.name)
}

/** number of items of a list, as the interface writes it: "6 items" */
export function itemCount({ entries }: FavouriteList): string {
  return tCount('count.items', entries.length, { n: entries.length })
}

/** names of the lists that hold the item: those with an item one copy of which has this id */
export function listsOf(itemId: string): string[] {
  return favourites.lists
    .filter((l) => l.entries.some((e) => e.copies.some((c) => c.id === itemId)))
    .map((l) => l.name)
}

/** what the star of an item says: the lists that hold it, or what a click does, or why it is disabled */
export function favouriteHint(inLists: string[], disabled: boolean): string {
  if (disabled) return t('favourite.cannot')
  return inLists.length ? t('favourite.in', { lists: inLists.join(', ') }) : t('favourite.add')
}

/**
 * Line of a list in the menu of the star: adds the item to the list by its id, or removes it by the game identifier of
 * the item of the list that has this copy (the line is ticked only if there is one). A refusal is thrown; the lists
 * then stay as they are.
 */
export async function changeFavourite(list: string, record: ItemRecord, on: boolean): Promise<void> {
  if (on) return addToList(list, record.id)
  const entries = favourites.lists.find((l) => l.name === list)!.entries
  await removeFromList(list, entries.find((e) => e.copies.some((c) => c.id === record.id))!.id)
}

/** `changeFavourite` for the star of a row: a refusal is an error toast, the message of the backend */
export const toggleFavourite = (list: string, record: ItemRecord, on: boolean): Promise<void> =>
  changeFavourite(list, record, on).catch(toastError)

/**
 * Creates the list, then adds the item to it if there is one (field of a new list in the menu of the star of a row). A
 * refusal (name invalid or already taken, item refused) is an error toast, the message of the backend; a refused list
 * receives nothing.
 */
export async function createFavouriteList(name: string, record?: ItemRecord): Promise<void> {
  try {
    await createList(name)
    if (record) await addToList(name, record.id)
  } catch (e) {
    toastError(e)
  }
}

/**
 * Adds several items to a list ("Add to a list…" of the selection bar), after creating it if `create`. The items are
 * added one by one; an item that is compact (without a game identifier) or already in the list (even after an addition
 * of the same series: two copies of an item) is skipped. A toast then sums up what became of each one: a success if at
 * least one item entered the list, an information otherwise. A refusal of the backend is an error toast, its message,
 * and stops the series; the lists keep what was already added.
 */
export async function addToFavouriteList(list: string, records: ItemRecord[], create = false): Promise<void> {
  const added: string[] = []
  const already: string[] = []
  const cannot: string[] = []
  try {
    if (create) await createList(list)
    for (const r of records) {
      if (r.compact) cannot.push(r.item.name)
      else if (listsOf(r.id).includes(list)) already.push(r.item.name)
      else {
        await addToList(list, r.id)
        added.push(r.item.name)
      }
    }
  } catch (e) {
    toastError(e)
    return
  }
  const parts = [
    added.length ? t('favourite.addedTo', { list, names: added.join(', ') }) : '',
    already.length ? t('favourite.alreadyInNames', { names: already.join(', ') }) : '',
    cannot.length ? t('favourite.cannotNames', { names: cannot.join(', ') }) : '',
  ]
  toast(parts.filter((p) => p).join(' '), added.length ? 'ok' : 'info')
}

/** number of open views that show the favourites */
let followers = 0
// a single new reading per change of the saves (the copies of the items may have changed), however many views are open
watch(
  () => store.revision,
  () => {
    if (followers > 0) void readFavourites()
  },
)

/**
 * view that shows the favourites: the first view open (no other one follows them) reads them, then all follow them; a
 * view opened beside another one reads nothing again
 */
export function followFavourites(): void {
  onMounted(() => {
    if (followers++ === 0) void readFavourites()
  })
  onUnmounted(() => followers--)
}
