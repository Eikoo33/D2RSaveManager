<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue'
import type { FavouriteItem, ItemRecord } from '../api'
import { favourites, followFavourites } from '../favourites'
import { useFloatingCards } from '../floatingCards'
import { followBuffer } from '../moveBuffer'
import { store } from '../store'
import FavouriteAddItems from './FavouriteAddItems.vue'
import FavouriteEntries from './FavouriteEntries.vue'
import FavouriteLists from './FavouriteLists.vue'
import ItemCardColumn from './ItemCardColumn.vue'

/**
 * Favourites sub-tab of the Transfer tab, in three windows as high as the tab, each scrolling inside its frame: the
 * lists (`FavouriteLists`), the items of the chosen list (`FavouriteEntries`) and the search "Add items"
 * (`FavouriteAddItems`). They all stay without a list. The hovering of an item (its first copy) or of a result opens
 * its floating card beside its row, as in Move: it stays when the pointer leaves the row, the next one replaces it, and
 * it can be pinned or closed; the scrolling of a list closes it, unless it is pinned. Each window runs its own
 * actions; this view keeps what they share: the chosen list, the filter on an item, the cards.
 * The chosen list is kept as long as the tab stays mounted. The lists are those of the `favourites` module, read again
 * at each change of the saves (a failure to read them is only the toast of the module); a refusal of another action is
 * shown in the window of the action (the lists, or the items), until the next action; the one of the items also goes
 * with the list it is about.
 */
const emit = defineEmits<{
  /** the Move sub-tab is asked */
  openMove: []
}>()

followFavourites()
// the button and the mark of the buffer, on the rows
followBuffer()

/**
 * id of the item asked by `openFavourites`: only the lists that hold it (one of their items has a copy with this id)
 * are shown, and its rows highlighted, until the request is cleared ("Show every list", strip of `TransferView`)
 */
const askedId = computed(() => store.openFavourites?.item?.id)
const holdsItem = (e: FavouriteItem) => e.copies.some((c) => c.id === askedId.value)
const shownLists = computed(() =>
  askedId.value === undefined ? favourites.lists : favourites.lists.filter((l) => l.entries.some(holdsItem)),
)

/** refusal of the last action on the items of the open list, cleared by a click on a list and when another one opens */
const entryRefusal = ref<string | null>(null)
/** name of the chosen list; the first one shown when it is not (or no longer) shown */
const chosenName = ref<string | null>(null)
const current = computed(() => shownLists.value.find((l) => l.name === chosenName.value) ?? shownLists.value[0])
function choose(name: string) {
  chosenName.value = name
  entryRefusal.value = null
}
// by the name: a new reading of the lists replaces their objects, and the refusal stays
watch(
  () => current.value?.name,
  () => (entryRefusal.value = null),
)
// the list asked with the lists of the item
watch(
  () => store.openFavourites,
  (request) => {
    if (request?.list) choose(request.list)
  },
  { immediate: true },
)
/** follows a list just created or renamed; a new one does not hold the asked item: every list comes back with it */
function follow(name: string) {
  chosenName.value = name
  if (!shownLists.value.some((l) => l.name === name)) store.openFavourites = null
}

/** where the item of a card was hovered: in the open list (its game id), or in the results of the search */
type Source = { favourite: string } | { result: ItemRecord }
/** item of a card: its API id, its copy that the card shows */
interface Shown {
  id: string
  record: ItemRecord
  source: Source
  /** number of its card: another reading can change the id of its item */
  key: number
}
/** the item of this source, as it is now; undefined when it has no copy any more */
function describe(source: Source, key: number): Shown | undefined {
  const record =
    'result' in source
      ? source.result
      : favourites.lists.flatMap((l) => l.entries).find((e) => e.id === source.favourite)?.copies[0]
  return record && { id: record.id, record, source, key }
}

const root = ref<HTMLElement | null>(null)
/** row that has opened the card of this item; none when its list is no longer open, or its search over */
function rowOf(id: string): HTMLElement | undefined {
  const { source } = cards.value.find((c) => c.item.id === id)!.item
  const rows = root.value!.querySelectorAll<HTMLElement>(`.${'result' in source ? 'result' : 'entry'}`)
  return [...rows].find((row) => row.dataset.itemId === id)
}
/** floating cards of the hovered items, beside their row */
const {
  cards,
  front,
  open: openCard,
  closeUnpinned,
  refresh: refreshCards,
  follow: followRows,
  bind: bindCard,
} = useFloatingCards<Shown>({
  origin: () => root.value!,
  bar: () => root.value!,
  opener: rowOf,
  anchor: (row) => row ?? root.value!,
  keep: '.entry, .result',
})
let lastKey = 0
/**
 * hovering of a row: opens its card, or brings it to the front, without the focus. An item not found has no card: the
 * one of another item closes, unless it is pinned
 */
function hover(source: Source) {
  const item = describe(source, ++lastKey)
  if (!item) return closeUnpinned()
  const already = cards.value.find((c) => c.item.id === item.id)
  if (already) bindCard(already).onMousedown()
  else openCard(item)
}
// the lists have been read again: each card shows its item as it is now, and closes when it has no copy any more
watch(
  () => favourites.lists,
  () => refreshCards(({ source, key }) => describe(source, key)),
)
// the rows move with the size of the windows, with the items of the list, and with a refusal above them
const windows = ref<HTMLElement | null>(null)
const resizes = new ResizeObserver(followRows)
onMounted(() => resizes.observe(windows.value!))
onBeforeUnmount(() => resizes.disconnect())
watch([current, entryRefusal], followRows, { flush: 'post' })
/** the sub-tab is shown: another one takes the cards away, and finds them open when it comes back */
const active = ref(true)
onActivated(() => (active.value = true))
onDeactivated(() => (active.value = false))
</script>

<template>
  <div ref="root" class="favourites-view">
    <!-- capture: a scroll does not bubble -->
    <div ref="windows" class="layout" @scroll.capture="closeUnpinned">
      <FavouriteLists
        :lists="shownLists"
        :current="current"
        :filtered-from="askedId === undefined ? undefined : favourites.lists.length"
        @choose="choose"
        @follow="follow"
      />
      <FavouriteEntries
        v-model:refusal="entryRefusal"
        :list="current"
        :asked-id="askedId"
        :shown-id="front?.item.id"
        @hover="(e) => hover({ favourite: e.id })"
        @open-move="emit('openMove')"
      />
      <FavouriteAddItems :list="current" :shown-id="front?.item.id" @hover="(r) => hover({ result: r })" />
    </div>
    <div v-if="active" class="item-cards">
      <ItemCardColumn
        v-for="card in cards"
        :key="card.item.key"
        class="item-card"
        :item="card.item.record.item"
        :item-id="card.item.id"
        :place="card.item.record"
        :copies="false"
        floating
        v-bind="bindCard(card)"
      />
    </div>
  </div>
</template>

<style scoped>
/* the tab fills the height of the window and never scrolls as a whole: the content of each window does */
.favourites-view {
  position: relative;
  container: favourites-view / inline-size;
  height: 100%;
}
/* the lists, the open list, the search of items to add. --foot-height: the feet of the first two windows, whose top
   lines are level */
.layout {
  --foot-height: 74px;
  height: 100%;
  display: grid;
  grid-template-columns: 272px minmax(0, 1fr) 348px;
  grid-template-rows: minmax(0, 1fr);
  gap: var(--window-gap);
  padding: var(--window-gap) 12px 12px;
}
/* floating cards, above the frames of the windows: an empty box in the corner of the sub-tab. The place and the order
   of each card are computed (floatingCards.ts), its width is fixed */
.item-cards {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
}
.item-card {
  position: absolute;
  width: 300px;
}
.item-card:focus {
  outline: none;
}
@container favourites-view (width <= 1300px) {
  .layout {
    grid-template-columns: 232px minmax(0, 1fr) 300px;
  }
  .item-card {
    width: 268px;
  }
}
</style>
