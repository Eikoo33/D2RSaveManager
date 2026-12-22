<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { FavouriteItem, FavouriteList, ItemRecord } from '../api'
import { confirmDialog } from '../dialogs'
import {
  createList,
  deleteList,
  favourites,
  favouritesToBuffer,
  followFavourites,
  removeFromList,
  renameList,
  toggleFavourite,
} from '../favourites'
import { t } from '../i18n'
import { notFoundText, recordPlace } from '../ownerLabel'
import { qualityClass, store } from '../store'
import DuplicateMark from './DuplicateMark.vue'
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
function choose(l: FavouriteList) {
  chosenName.value = l.name
  entryRefusal.value = null
}

/** refusal of the last action on the lists (create, rename, delete), then on the items of the chosen list */
const listRefusal = ref<string | null>(null)
const entryRefusal = ref<string | null>(null)

/** runs an action of the module; true if it succeeded, otherwise its refusal is kept */
async function run(refusal: typeof listRefusal, action: () => Promise<void>): Promise<boolean> {
  refusal.value = null
  try {
    await action()
    return true
  } catch (e) {
    refusal.value = (e as Error).message
    return false
  }
}

/** name of the new list being typed */
const draft = ref('')
async function create() {
  const name = draft.value.trim()
  if (!name) return
  if (await run(listRefusal, () => createList(name))) {
    chosenName.value = name
    draft.value = ''
  }
}

/** list being renamed, and the name typed */
const editing = ref<string | null>(null)
const renameText = ref('')
function startRename(l: FavouriteList) {
  editing.value = l.name
  renameText.value = l.name
}
/** an empty or unchanged name gives up the renaming; a refusal keeps the field open */
async function submitRename(l: FavouriteList) {
  const name = renameText.value.trim()
  const wasCurrent = l === current.value
  if (name && name !== l.name && !(await run(listRefusal, () => renameList(l.name, name)))) return
  editing.value = null
  if (wasCurrent && name) chosenName.value = name
}

async function remove(l: FavouriteList) {
  const ok = await confirmDialog(
    t('favourites.deleteTitle'),
    t('favourites.deleteText', { name: l.name }),
    t('favourites.delete'),
    true,
  )
  if (ok) await run(listRefusal, () => deleteList(l.name))
}

function removeEntry(l: FavouriteList, e: FavouriteItem) {
  void run(entryRefusal, () => removeFromList(l.name, e.id))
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
  void run(entryRefusal, () => favouritesToBuffer(l.name))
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
    <aside class="lists-column window side">
      <h2 class="window-title">{{ t('favourites.title') }}</h2>
      <div v-if="itemFilter !== null" class="item-filter">
        {{ t('favourites.itemFilter') }}
        <button type="button" class="ghost small" :title="t('favourites.itemFilterClear')" @click="itemFilter = null">
          ✕
        </button>
      </div>
      <ul v-if="shownLists.length > 0" class="lists">
        <li v-for="l in shownLists" :key="l.name" :class="{ on: l === current }" @click="choose(l)">
          <input
            v-if="editing === l.name"
            v-model="renameText"
            type="text"
            class="rename-input"
            @click.stop
            @keydown.enter="submitRename(l)"
            @keydown.esc="editing = null"
          />
          <template v-else>
            <span class="list-name">{{ l.name }}</span>
            <span class="count">{{ l.entries.length }}</span>
            <span class="tools" @click.stop>
              <button type="button" class="ghost small rename" :title="t('favourites.rename')" @click="startRename(l)">
                ✎
              </button>
              <button type="button" class="ghost small delete" :title="t('favourites.deleteHint')" @click="remove(l)">
                <svg
                  class="bin"
                  viewBox="0 0 16 16"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.5"
                  stroke-linecap="round"
                  aria-hidden="true"
                >
                  <path d="M2.5 4h11M6 4V2.5h4V4M4 4l.8 9.5h6.4L12 4M6.8 6.5v4.5M9.2 6.5v4.5" />
                </svg>
              </button>
            </span>
          </template>
        </li>
      </ul>
      <p v-else-if="itemFilter !== null" class="no-list muted">{{ t('favourites.itemInNoList') }}</p>
      <p v-else class="empty muted">{{ t('favourites.empty') }}</p>
      <p v-if="listRefusal" class="refused error-text">{{ listRefusal }}</p>
      <form class="new-list" @submit.prevent="create">
        <input v-model="draft" type="text" :placeholder="t('favourites.newPlaceholder')" />
        <button type="submit" class="small" :disabled="!draft.trim()">{{ t('favourites.create') }}</button>
      </form>
    </aside>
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
.lists-column,
.entries-column {
  --window-pad: 12px;
}
.lists-column .window-title {
  margin-bottom: 12px;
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
.lists li {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px 8px;
  border: 1px solid transparent;
  border-radius: var(--radius);
  cursor: pointer;
}
.lists li:hover {
  background: var(--panel-3);
}
.lists li.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
}
.list-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.count {
  color: var(--faint);
  font-size: 12px;
}
.rename-input {
  flex: 1;
  min-width: 0;
}
.tools {
  display: flex;
  gap: 2px;
}
/* ✎ and the bin at the same size, readable in the colour of the icon buttons */
.tools button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 14px;
  line-height: 1;
  padding: 3px 6px;
}
.bin {
  width: 14px;
  height: 14px;
}
/* new list: the field, then its button, at the height of the field */
.new-list {
  display: flex;
  flex-wrap: wrap;
  align-items: stretch;
  gap: 6px;
  margin-top: 10px;
}
.new-list button {
  white-space: nowrap;
}
.new-list input {
  flex: 1 1 140px;
  min-width: 0;
}
/* filter of the lists of the asked item: a small box, closed by ✕ */
.item-filter {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-bottom: 8px;
  padding: 2px 4px 2px 10px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius);
  color: var(--gold);
  font-size: 12px;
}
/* asked item: its row is outlined in gold */
.entry.target {
  border-color: var(--gold);
}
.lists-column .refused {
  margin-top: 8px;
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
