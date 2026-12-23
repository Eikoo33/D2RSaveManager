<script setup lang="ts">
import type { FavouriteList, ItemRecord } from '../api'
import { toggleFavourite } from '../favourites'
import { t } from '../i18n'
import ItemSearchPicker from './ItemSearchPicker.vue'

/**
 * Window "Add items" of the Favourites sub-tab, which names the list given: a click on a result of its search adds it
 * to this list, a result already in it is marked ✓ and its click does nothing. The hovering of a result is signalled,
 * to show its card.
 */
const props = defineProps<{
  /** none when no list is open: the field is disabled */
  list?: FavouriteList
  /** API id of the item whose card is shown: its result is marked */
  shownId?: string
}>()
const emit = defineEmits<{
  /** result hovered or taken by the keyboard, then `null` when it is left or when a search starts */
  hover: [record: ItemRecord | null]
}>()

/**
 * mark of a search result already in the list shown (one of its items has a copy with this id): its click does nothing.
 * An item can be in any number of lists: an item of another list is not marked.
 */
const alreadyIn = (r: ItemRecord) =>
  props.list!.entries.some((e) => e.copies.some((c) => c.id === r.id)) ? t('favourites.alreadyInList') : null
/** adds the clicked result to the list shown; a refusal is an error toast of the module, like the + of the rows */
function addResult(r: ItemRecord) {
  void toggleFavourite(props.list!.name, r, true)
}
</script>

<template>
  <aside class="add-items window side">
    <h2 class="window-title">
      {{ t('favourites.addItems') }}
      <span v-if="list" class="to">· {{ t('favourites.addItemsTo', { list: list.name }) }}</span>
    </h2>
    <div class="window-body">
      <ItemSearchPicker
        v-if="list"
        :marked="alreadyIn"
        :shown-id="shownId"
        @pick="addResult"
        @hover="(r) => emit('hover', r)"
      />
      <template v-else>
        <ItemSearchPicker disabled />
        <p class="needs-list muted">{{ t('favourites.addNeedsList') }}</p>
      </template>
    </div>
  </aside>
</template>

<style scoped>
.window-body {
  padding: 10px 10px 12px;
}
/* name of the list, a note after the title */
.to {
  font-family: var(--body);
  font-size: 13px;
  letter-spacing: normal;
  color: var(--muted);
}
.needs-list {
  margin: 8px 0 0;
}
</style>
