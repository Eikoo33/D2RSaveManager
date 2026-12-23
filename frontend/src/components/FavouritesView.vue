<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FavouriteItem, FavouriteList, ItemRecord } from '../api'
import {
  favourites,
  favouritesToBuffer,
  followFavourites,
  removeFromList,
  toggleFavourite,
} from '../favourites'
import { t } from '../i18n'
import { notFoundText, recordPlace } from '../ownerLabel'
import { keepRefusal } from '../refusal'
import { qualityClass, store } from '../store'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteLists from './FavouriteLists.vue'
import ItemSearchPicker from './ItemSearchPicker.vue'
import ItemCardColumn from './ItemCardColumn.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Favourites sub-tab of the Transfer tab, in three columns: the lists (in the order of the API, with their number of
 * items), the items of the chosen list (image and name of their snapshot, copies found at the last scan, "not found"
 * greyed, with the last place where it was seen), and the card of the first copy of the hovered item.
 * Under the items, the search "Add items": a click on a result adds it to the list shown (a refusal is a toast), a
 * result already in this list is marked ✓ and its click does nothing; the hovered result shows its card in the right
 * column.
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

/** refusal of the last action on the items of the chosen list */
const entryRefusal = ref<string | null>(null)

function removeEntry(l: FavouriteList, e: FavouriteItem) {
  void keepRefusal(entryRefusal, () => removeFromList(l.name, e.id))
}

/**
 * mark of a search result already in the list shown (one of its items has a copy with this id): its click does nothing.
 * An item can be in any number of lists: an item of another list is not marked.
 */
const alreadyIn = (l: FavouriteList, r: ItemRecord) =>
  l.entries.some((e) => e.copies.some((c) => c.id === r.id)) ? t('favourites.alreadyInList') : null
/** adds the clicked result to the list shown; a refusal is an error toast of the module, like the + of the rows */
function addResult(l: FavouriteList, r: ItemRecord) {
  void toggleFavourite(l.name, r, true)
}

/**
 * puts the items found of the list into the buffer (the list does not change; offered as soon as an item is found, as
 * in the favourites panel); a refusal is shown above its items
 */
function toBuffer(l: FavouriteList) {
  void keepRefusal(entryRefusal, () => favouritesToBuffer(l.name))
}

/** game identifier of the hovered item, whose card (first copy) is shown */
const hoveredId = ref<string | null>(null)
/** search result hovered or taken by the keyboard: its card goes before the one of the hovered item */
const hoveredResult = ref<ItemRecord | null>(null)
const hovered = computed(
  () => hoveredResult.value ?? current.value?.entries.find((e) => e.id === hoveredId.value)?.copies[0],
)
function hover(e: FavouriteItem) {
  if (e.copies.length > 0) hoveredId.value = e.id
}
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
    <section v-if="current" class="entries-column window">
      <div class="entries-head title-strip">
        <h3>{{ current.name }}</h3>
        <button
          type="button"
          class="small to-buffer"
          :disabled="!current.entries.some((e) => e.copies.length > 0)"
          :title="t('favourites.toBufferHint')"
          @click="toBuffer(current)"
        >
          {{ t('buffer.put') }}
        </button>
      </div>
      <p v-if="entryRefusal" class="refused error-text">{{ entryRefusal }}</p>
      <ul v-if="current.entries.length > 0" class="entries">
        <li
          v-for="e in current.entries"
          :key="e.id"
          class="entry"
          :class="{ missing: e.copies.length === 0, target: holdsItem(e) }"
          @mouseenter="hover(e)"
        >
          <span class="icon-box">
            <ItemTypeIcon :code="e.code" :category="e.category" :quality="e.quality" :hints="e" />
            <DuplicateMark v-if="e.copies.length > 1" class="corner" />
          </span>
          <span class="text">
            <span class="title">
              <span class="name item-name" :class="qualityClass(e.quality, false, e.category)">{{ e.name }}</span>
              <span v-if="e.copies.length > 1" class="times">×{{ e.copies.length }}</span>
            </span>
            <span v-for="c in e.copies" :key="c.id" class="copy muted">{{ recordPlace(c) }}</span>
            <span v-if="e.copies.length === 0" class="not-found">{{ notFoundText(e) }}</span>
          </span>
          <button type="button" class="ghost remove" :title="t('favourites.remove')" @click="removeEntry(current, e)">
            ✕
          </button>
        </li>
      </ul>
      <p v-else class="list-empty muted">{{ t('favourites.listEmpty') }}</p>
      <div class="add-items">
        <h4>{{ t('favourites.addItems') }}</h4>
        <ItemSearchPicker
          :marked="(r) => alreadyIn(current!, r)"
          @pick="(r) => addResult(current!, r)"
          @hover="(r) => (hoveredResult = r)"
        />
      </div>
    </section>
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
h4 {
  margin: 0;
}
.entries-column {
  --window-pad: 12px;
}
/* search of items to add, under the items of the chosen list */
.add-items {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 6px;
}
p {
  margin: 0;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
/* asked item: its row is outlined in gold */
.entry.target {
  border-color: var(--gold);
}
.entries-column {
  gap: 10px;
}
/* the name of the list centred in the strip, its button at the right edge */
.entries-head {
  display: grid;
  grid-template-columns: 1fr minmax(0, auto) 1fr;
  align-items: center;
  gap: 12px;
}
.entries-head h3 {
  grid-column: 2;
}
.to-buffer {
  justify-self: end;
}
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
  border: 1px solid var(--border);
  border-radius: var(--radius-float);
}
.entry:hover {
  background: var(--panel-3);
}
/* item not found in the saves: greyed */
.entry.missing {
  opacity: 0.5;
}
/* the image, and the mark of a duplicated identifier set in its top left corner (like ItemTile) */
.icon-box {
  position: relative;
  display: flex;
  flex: none;
}
.corner {
  position: absolute;
  top: -2px;
  left: -2px;
  padding: 1px;
  border-radius: var(--radius);
  background: color-mix(in srgb, var(--bg) 80%, transparent);
}
.text {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.times {
  margin-left: 6px;
  color: var(--duplicate);
}
.copy,
.not-found {
  font-size: 12px;
  line-height: 1.3;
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
