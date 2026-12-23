<script setup lang="ts">
import type { FavouriteList, ItemRecord } from '../api'
import { toggleFavourite } from '../favourites'
import { t } from '../i18n'
import ItemSearchPicker from './ItemSearchPicker.vue'

/**
 * Search "Add items" of the Favourites sub-tab: a click on a result adds it to the list given, a result already in this
 * list is marked ✓ and its click does nothing. The hovering of a result is signalled, to show its card.
 */
const props = defineProps<{ list: FavouriteList }>()
const emit = defineEmits<{
  /** result hovered or taken by the keyboard, then `null` when it is left or when a search starts */
  hover: [record: ItemRecord | null]
}>()

/**
 * mark of a search result already in the list shown (one of its items has a copy with this id): its click does nothing.
 * An item can be in any number of lists: an item of another list is not marked.
 */
const alreadyIn = (r: ItemRecord) =>
  props.list.entries.some((e) => e.copies.some((c) => c.id === r.id)) ? t('favourites.alreadyInList') : null
/** adds the clicked result to the list shown; a refusal is an error toast of the module, like the + of the rows */
function addResult(r: ItemRecord) {
  void toggleFavourite(props.list.name, r, true)
}
</script>

<template>
  <div class="add-items">
    <h4>{{ t('favourites.addItems') }}</h4>
    <ItemSearchPicker :marked="alreadyIn" @pick="addResult" @hover="(r) => emit('hover', r)" />
  </div>
</template>

<style scoped>
h4 {
  margin: 0;
}
/* search of items to add, under the items of the chosen list */
.add-items {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 6px;
}
</style>
