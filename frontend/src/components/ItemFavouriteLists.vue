<script setup lang="ts">
import { computed } from 'vue'
import { listsOf } from '../favourites'
import { t } from '../i18n'

/**
 * Block of the favourite lists that hold an item read (`itemId`: `ItemRecord.id`), second block of its card
 * (`ItemCardColumn`): a single band, its title with a golden ★, then one chip per list, in the order of the lists.
 * Absent when no list holds the item; read-only. The view that shows it follows the favourites (`followFavourites()`).
 */
const props = defineProps<{ itemId: string }>()

const lists = computed(() => listsOf(props.itemId))
</script>

<template>
  <section v-if="lists.length" class="card-block item-favourite-lists">
    <div class="card-band">
      <h4 class="title"><span class="star" aria-hidden="true">★</span>{{ ' ' }}{{ t('favourite.listsTitle') }}</h4>
      <ul class="chip-list">
        <li v-for="name in lists" :key="name">{{ name }}</li>
      </ul>
    </div>
  </section>
</template>

<style scoped>
.title {
  margin: 0;
  font: inherit;
}
.star {
  font-size: 12px;
  color: var(--gold);
}
</style>
