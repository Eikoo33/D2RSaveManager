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
 * Favourites sub-tab of the Transfer tab, in three columns: the lists (`FavouriteLists`), the items of the chosen list
 * (`FavouriteEntries`) with the search "Add items" under them (`FavouriteAddItems`), and the card of the first copy of
 * the hovered item, or of the hovered result. Each window runs its own actions; this view keeps what they share: the
 * chosen list, the filter on an item, what is hovered.
 * The chosen list is kept as long as the tab stays mounted. The lists are those of the `favourites` module, read again
 * at each change of the saves (a failure to read them is only the toast of the module); a refusal of another action is
 * shown in the column of the action (the lists, or the items), until the next action.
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
  <div class="favourites-view centred-page">
    <FavouriteLists
      :lists="shownLists"
      :current="current"
      :filtered="itemFilter !== null"
      @choose="choose"
      @follow="(name) => (chosenName = name)"
      @show-all="itemFilter = null"
    />
    <FavouriteEntries
      v-if="current"
      v-model:refusal="entryRefusal"
      :list="current"
      :asked-id="itemFilter"
      @hover="(e) => (hoveredId = e.id)"
    >
      <FavouriteAddItems :list="current" @hover="(r) => (hoveredResult = r)" />
    </FavouriteEntries>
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
</template>

<style scoped>
/* the tab scrolls as a whole: the lists, the items of the chosen list, then the column of the card; content centred on
   the width of the pages (.centred-page of style.css) */
.favourites-view {
  height: 100%;
  overflow: auto;
  padding-top: 14px;
  padding-bottom: 14px;
  display: grid;
  grid-template-columns: 240px minmax(0, 1fr) calc(360px + var(--panel-frame));
  gap: 16px;
  align-items: start;
}
p {
  margin: 0;
}
/* the column of the card stops under its content and stays in view, at the top, while the tab scrolls */
.item-card {
  align-self: start;
  position: sticky;
  top: 0;
  /* a card moved over the windows is drawn above their frames */
  z-index: 5;
}
</style>
