<script setup lang="ts">
import { computed } from 'vue'
import { listsOf } from '../favourites'
import { t } from '../i18n'

/**
 * Block of the favourite lists that hold an item read (`itemId`: `ItemRecord.id`), placed under its card wherever a
 * card shows an item read: a title with a golden ★, then one line per list, in the order of the lists. Absent when no
 * list holds the item; read-only. The view that shows it follows the favourites (`followFavourites()`).
 */
const props = defineProps<{ itemId: string }>()

const lists = computed(() => listsOf(props.itemId))
</script>

<template>
  <section v-if="lists.length" class="item-favourite-lists">
    <h4 class="panel-title title">
      <span class="star" aria-hidden="true">★</span>{{ ' ' }}{{ t('favourite.listsTitle') }}
    </h4>
    <ul>
      <li v-for="name in lists" :key="name">{{ name }}</li>
    </ul>
  </section>
</template>

<style scoped>
/* the frame of the card (ItemTooltip), tighter, 8 px under it; centred like it */
.item-favourite-lists {
  margin-top: 8px;
  background: color-mix(in srgb, var(--bg) 96%, transparent);
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-float);
  padding: 10px 16px;
  text-align: center;
  font-size: 13px;
  box-shadow: var(--shadow);
}
.star {
  color: var(--gold);
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
</style>
