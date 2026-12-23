<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FavouriteItem, ItemRecord } from '../api'
import { favourites, followFavourites } from '../favourites'
import { t } from '../i18n'
import { store } from '../store'
import FavouriteAddItems from './FavouriteAddItems.vue'
import FavouriteEntries from './FavouriteEntries.vue'
import FavouriteLists from './FavouriteLists.vue'
import ItemCardColumn from './ItemCardColumn.vue'

/**
 * Favourites sub-tab of the Transfer tab, in three windows as high as the tab, each scrolling inside its frame: the
 * lists (`FavouriteLists`), the items of the chosen list (`FavouriteEntries`) and the search "Add items"
 * (`FavouriteAddItems`). They all stay without a list. The card of the first copy of the hovered item, or of the
 * hovered result, is over the window of the lists. Each window runs its own actions; this view keeps what they share:
 * the chosen list, the filter on an item, what is hovered.
 * The chosen list is kept as long as the tab stays mounted. The lists are those of the `favourites` module, read again
 * at each change of the saves (a failure to read them is only the toast of the module); a refusal of another action is
 * shown in the window of the action (the lists, or the items), until the next action.
 */
followFavourites()

/**
 * item asked by `openFavourites` (★ of a row): only the lists that hold it (one of their items has a copy with this id)
 * are shown, and its rows highlighted, until ✕ shows all the lists
 */
const itemFilter = ref<string | null>(null)
watch(
  () => store.openFavourites,
  (request) => (itemFilter.value = request?.itemId ?? null),
  { immediate: true },
)
const holdsItem = (e: FavouriteItem) => e.copies.some((c) => c.id === itemFilter.value)
const shownLists = computed(() =>
  itemFilter.value === null ? favourites.lists : favourites.lists.filter((l) => l.entries.some(holdsItem)),
)

/** name of the chosen list; the first one shown when it is not (or no longer) shown */
const chosenName = ref<string | null>(null)
const current = computed(() => shownLists.value.find((l) => l.name === chosenName.value) ?? shownLists.value[0])
function choose(name: string) {
  chosenName.value = name
  entryRefusal.value = null
}

/** refusal of the last action on the items of the chosen list, cleared by a click on a list */
const entryRefusal = ref<string | null>(null)

/** game identifier of the hovered item, whose card (first copy) is shown */
const hoveredId = ref<string | null>(null)
/** search result hovered or taken by the keyboard: its card goes before the one of the hovered item */
const hoveredResult = ref<ItemRecord | null>(null)
const hovered = computed(
  () => hoveredResult.value ?? current.value?.entries.find((e) => e.id === hoveredId.value)?.copies[0],
)
</script>

<template>
  <div class="favourites-view">
    <div class="layout">
      <FavouriteLists
        :lists="shownLists"
        :current="current"
        :filtered="itemFilter !== null"
        @choose="choose"
        @follow="(name) => (chosenName = name)"
        @show-all="itemFilter = null"
      />
      <FavouriteEntries
        v-model:refusal="entryRefusal"
        :list="current"
        :asked-id="itemFilter"
        @hover="(e) => (hoveredId = e.id)"
      />
      <FavouriteAddItems :list="current" @hover="(r) => (hoveredResult = r)" />
      <aside class="item-card">
        <ItemCardColumn
          v-if="hovered"
          :item="hovered.item"
          :item-id="hovered.id"
          :place="hovered"
          :copies="false"
          floating
        />
        <p v-else class="hover-hint muted">{{ t('moveView.hoverHint') }}</p>
      </aside>
    </div>
  </div>
</template>

<style scoped>
/* the tab fills the height of the window and never scrolls as a whole: the content of each window does */
.favourites-view {
  container: favourites-view / inline-size;
  height: 100%;
}
/* the lists, the open list, the search of items to add. --foot-height: the feet of the first two windows, whose top
   lines are level */
.layout {
  --foot-height: 74px;
  position: relative;
  height: 100%;
  display: grid;
  grid-template-columns: 272px minmax(0, 1fr) 348px;
  grid-template-rows: minmax(0, 1fr);
  gap: var(--window-gap);
  padding: var(--window-gap) 12px 12px;
}
p {
  margin: 0;
}
/* the card of the hovered item, over the window of the lists: there it hides neither the ✕ of the items nor the results
   of the search, whose hovering it would end. At the bottom, above the foot; a card too high for this room keeps its
   band in view. Only the card itself takes the pointer */
.item-card {
  position: absolute;
  /* a card moved over the windows is drawn above their frames */
  z-index: 5;
  grid-area: 1 / 1;
  top: 52px;
  right: 8px;
  bottom: calc(var(--foot-height) + 12px);
  left: 8px;
  display: flex;
  flex-direction: column;
  justify-content: safe flex-end;
  pointer-events: none;
}
.item-card > .card-column {
  flex: none;
  pointer-events: auto;
}
.hover-hint {
  text-align: center;
}
@container favourites-view (width <= 1300px) {
  .layout {
    grid-template-columns: 232px minmax(0, 1fr) 300px;
  }
}
</style>
