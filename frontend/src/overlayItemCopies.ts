import { computed, ref, shallowRef, watch } from 'vue'
import { api, type ItemRecord } from './api'
import { store } from './store'

/**
 * Copies of an item for a view of the overlay: its card, or the list of its copies. `itemId` is the key of a row of the
 * search (`ItemGroup.key`). `copyId` (`ItemRecord.id`) chooses the copy that the card describes, never another one in
 * its place; without it, the first one is described. `q` keeps the copies that this text finds; without it, every copy.
 * The copies are read again at each revision.
 *
 * - `copies`: null before the first answer, empty when the saves no longer hold the item;
 * - `described`: the copy to describe, missing while there is none or after a failure;
 * - `failure`: why the last reading failed, empty when it did not.
 */
export function useItemCopies(
  itemId: () => string,
  { copyId = () => undefined, q = () => undefined }: Partial<Record<'copyId' | 'q', () => string | undefined>> = {},
) {
  const copies = shallowRef<ItemRecord[] | null>(null)
  const failure = ref('')
  const describedAmong = (read: ItemRecord[]) => {
    const chosen = copyId()
    return chosen === undefined ? read[0] : read.find(({ id }) => id === chosen)
  }
  const described = computed(() => (failure.value ? undefined : describedAmong(copies.value ?? [])))

  /** number of the last reading: the answer of an older one is out of date */
  let lastReading = 0
  /** what the first answer held for this item: undefined before it, null when the item was not there */
  let firstRead: ItemRecord | null | undefined

  /**
   * whether the copy to describe is still the same item. The id `<owner>#<number>` of a copy, and the key
   * `item:<owner>#<number>`, hold the number of the item in its file, which the next save can give to another item:
   * only the content tells it, or the code of a stack (runes, gems, materials), whose quantity changes. Eight digits
   * are not a number, but the identifier that the game gave to a duplicated item
   */
  function isSameItem(item: ItemRecord | undefined) {
    if (firstRead === undefined) firstRead = item ?? null
    if (!item || !/#\d{1,7}$/.test(copyId() ?? itemId())) return true
    if (!firstRead) return false
    const isStack = item.compact && item.item.quantity !== null
    return item.contentHash === firstRead.contentHash || (isStack && item.item.code === firstRead.item.code)
  }

  async function read() {
    const reading = ++lastReading
    try {
      // without a key, the search would answer every item
      const entries = itemId().trim() ? (await api.items({ key: itemId(), q: q() })).entries : []
      if (reading !== lastReading) return
      const found = entries.flatMap((group) => group.items)
      copies.value = isSameItem(describedAmong(found)) ? found : []
      failure.value = ''
    } catch (e) {
      if (reading === lastReading) failure.value = (e as Error).message
    }
  }

  watch(
    [itemId, copyId, q],
    () => {
      copies.value = null
      failure.value = ''
      firstRead = undefined
      void read()
    },
    { immediate: true },
  )
  watch(() => store.revision, read)
  // a failed reading is tried again at each status that the backend answers: the revision does not change when it comes
  // back with the same saves
  watch(
    () => store.status,
    () => {
      if (failure.value) void read()
    },
  )

  return { copies, described, failure }
}
