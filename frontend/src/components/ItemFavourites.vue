<script setup lang="ts">
import type { ItemRecord } from '../api'
import { createFavouriteList, listNames, listsOf, toggleFavourite } from '../favourites'
import { openFavourites } from '../store'
import FavouriteButtons from './FavouriteButtons.vue'

/**
 * Boutons des favoris (★ et +) d'un objet, reliés aux listes partagées (`favourites.ts`) : ★ ouvre Transfert › Favoris
 * sur les listes de l'objet, + l'ajoute, le retire ou crée une liste pour lui. Désactivés sur un objet compact.
 * La vue qui les montre appelle `followFavourites()` une fois pour toutes ses lignes.
 */
defineProps<{ item: ItemRecord }>()
</script>

<template>
  <FavouriteButtons
    :in-lists="listsOf(item.id)"
    :lists="listNames()"
    :disabled="item.compact"
    @open="openFavourites(item.id)"
    @toggle="(list, on) => toggleFavourite(list, item, on)"
    @create="(name) => createFavouriteList(name, item)"
  />
</template>
