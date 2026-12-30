import { computed, ref, shallowRef, watch } from 'vue'
import { api, type ItemRecord } from './api'
import { store } from './store'

/**
 * Copies of an item for a view of the overlay: its card, or the list of its copies. `itemId` is the key of a row of the
 * search (`ItemGroup.key`). `copyId` (`ItemRecord.id`) is the copy that the card describes, never another one in its
 * place. `otherId` is a second copy of the same item, to compare it with. `q` keeps the copies that this text finds;
 * without it, every copy. The copies are read again at each revision.
 *
 * - `copies`: null before the first answer, empty when the saves no longer hold the item;
 * - `other`: the second copy, missing when it is no longer there;
 * - `described`: the copy to describe, missing while there is none, after a failure or without `copyId`;
 * - `failure`: why the last reading failed, empty when it did not.
 */
export function useItemCopies(
  itemId: () => string,
  {
    copyId = () => undefined,
    otherId = () => undefined,
    q = () => undefined,
  }: Partial<Record<'copyId' | 'otherId' | 'q', () => string | undefined>> = {},
) {
  const copies = shallowRef<ItemRecord[] | null>(null)
  const failure = ref('')
  const copy = shallowRef<ItemRecord>()
  const other = shallowRef<ItemRecord>()
  const described = computed(() => (failure.value ? undefined : copy.value))

  /** number of the last reading: the answer of an older one is out of date */
  let lastReading = 0
  /** what the first answer held for each of the two copies, by its id: null when it was not there */
  const firstRead = new Map<string, ItemRecord | null>()

  /**
   * The copy `id`, unless it is no longer the same item. The id `<owner>#<number>` of a copy holds the number of the
   * item in its file, which the next save can give to another item: only the content tells it, or the code of a stack
   * (runes, gems, materials), whose quantity changes. Eight digits are not a number, but the identifier that the game
   * gave to a duplicated item
   */
  function sameCopy(id: string | undefined, found: ItemRecord[]) {
    if (id === undefined) return undefined
    const item = found.find((copy) => copy.id === id)
    if (!firstRead.has(id)) firstRead.set(id, item ?? null)
    if (!item || !/#\d{1,7}$/.test(id)) return item
    const first = firstRead.get(id)
    if (!first) return undefined
    const isStack = item.compact && item.item.quantity !== null
    const isSame = item.contentHash === first.contentHash || (isStack && item.item.code === first.item.code)
    return isSame ? item : undefined
  }

  async function read() {
    const reading = ++lastReading
    try {
      // without a key, the search would answer every item
      const entries = itemId().trim() ? (await api.items({ key: itemId(), q: q() })).entries : []
      if (reading !== lastReading) return
      const found = entries.flatMap((group) => group.items)
      copies.value = found
      copy.value = sameCopy(copyId(), found)
      other.value = sameCopy(otherId(), found)
      failure.value = ''
    } catch (e) {
      if (reading === lastReading) failure.value = (e as Error).message
    }
  }

  watch(
    [itemId, copyId, otherId, q],
    () => {
      copies.value = null
      copy.value = other.value = undefined
      failure.value = ''
      firstRead.clear()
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

  return { copies, described, other, failure }
}
