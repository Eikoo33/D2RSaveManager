import { computed, ref, watch } from 'vue'
import type { FavouriteItem, FavouriteList } from './api'
import { type BufferOutcome, favouritesToBuffer } from './favourites'
import { t, tCount } from './i18n'

/**
 * Items ticked in the favourite list that a place shows, to put them in the buffer: the Favourites sub-tab and the
 * panel of Move. Each place has its own ticks, apart from the items picked for a move (`selection.ts`): the bar of the
 * selection ignores them. Only an item found in the saves can be ticked. Nothing is ticked at the opening, nor in
 * another list, even the same one renamed. An item that leaves the list, or is no longer found, loses its tick for good.
 * `list` gives the list shown.
 */
export function useFavouriteTicks(list: () => FavouriteList | undefined) {
  /** game identifiers (`FavouriteItem.id`) of the ticked items, always among those found of the list */
  const ticks = ref(new Set<string>())
  const isTicked = (e: FavouriteItem) => ticks.value.has(e.id)
  const count = computed(() => ticks.value.size)

  /** ids of the items found of the list, in its order */
  const found = computed(() => (list()?.entries ?? []).filter((e) => e.copies.length > 0).map((e) => e.id))
  /** ids of the ticked items, in the order of the list */
  const tickedIds = () => found.value.filter((id) => ticks.value.has(id))
  /** no item is left to tick */
  const allTicked = computed(() => count.value === found.value.length)

  function toggle(e: FavouriteItem) {
    if (!ticks.value.delete(e.id)) ticks.value.add(e.id)
  }
  function tickAll() {
    ticks.value = new Set(found.value)
  }
  function untickAll() {
    ticks.value = new Set()
  }

  // by the name: a new reading of the lists replaces their objects
  watch(list, (now, before) => {
    if (now?.name === before?.name) ticks.value = new Set(tickedIds())
    else untickAll()
  })

  /**
   * puts the ticked items in the buffer, then unticks everything, unless another list has been opened meanwhile. A
   * refusal is thrown, and the ticks stay
   */
  async function toBuffer(): Promise<BufferOutcome> {
    const { name } = list()!
    const outcome = await favouritesToBuffer(name, tickedIds())
    if (list()?.name === name) untickAll()
    return outcome
  }

  /** text of the button "Put in the buffer": it says how many items go */
  const label = computed(() =>
    count.value > 0 ? t('favourites.toBufferCount', { n: count.value }) : t('buffer.put'),
  )
  /** what the button does, or why it is disabled */
  const help = computed(() => {
    if (found.value.length === 0) return t('favourites.noneFound')
    if (count.value === 0) return t('favourites.toBufferNone')
    return tCount('favourites.toBufferHelp', count.value, { n: count.value })
  })

  return { isTicked, count, allTicked, toggle, tickAll, untickAll, toBuffer, label, help }
}
