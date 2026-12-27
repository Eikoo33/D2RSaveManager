<script setup lang="ts">
import type { ItemRecord } from '../../../api'
import { createFavouriteList, favourites, listsOf, toggleFavourite } from '../../../favourites'
import { openFavourites } from '../../../store'
import FavouriteButtons from './FavouriteButtons.vue'

/**
 * Star of an item, tied to the shared lists (`favourites.ts`): its menu adds the item to a list, removes it, or creates
 * a list for it, or opens the Favourites sub-tab on the lists of the item. Disabled on a compact item. The view that
 * shows it calls `followFavourites()` once for all its rows.
 */
defineProps<{ item: ItemRecord }>()
</script>

<template>
  <FavouriteButtons
    :in-lists="listsOf(item.id)"
    :lists="favourites.lists"
    :disabled="item.compact"
    @toggle="(list, on) => toggleFavourite(list, item, on)"
    @create="(name) => createFavouriteList(name, item)"
    @manage="openFavourites({ id: item.id, name: item.item.name })"
  />
</template>
