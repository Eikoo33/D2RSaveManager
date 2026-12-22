<script setup lang="ts">
import { computed } from 'vue'
import { listsOf } from '../favourites'
import { t, tCount } from '../i18n'

/**
 * Block of the favourite lists that hold an item read (`itemId`: `ItemRecord.id`), second block of its card
 * (`ItemCardColumn`): the title band, with a golden ★ and the number of lists, then one chip per list, in the order of
 * the lists. Always there: the band says when no list holds the item. Read-only. The view that shows it follows the favourites (`followFavourites()`).
 */
const props = defineProps<{ itemId: string }>()

const lists = computed(() => listsOf(props.itemId))
</script>

<template>
  <section class="card-block item-favourite-lists">
    <div class="card-band">
      <h4 class="title"><span class="star" aria-hidden="true">★</span>{{ ' ' }}{{ t('favourite.listsTitle') }}</h4>
      <span v-if="lists.length" class="faint">{{ tCount('favourite.listCount', lists.length, { n: lists.length }) }}</span>
      <span v-else class="faint none">{{ t('favourite.inNoList') }}</span>
    </div>
    <ul v-if="lists.length" class="chip-list lists">
      <li v-for="name in lists" :key="name" :title="name">{{ name }}</li>
    </ul>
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
.none {
  font-style: italic;
}
/* three whole lines of chips at most, then they scroll */
.lists {
  box-sizing: content-box;
  max-height: 88px;
  padding: 8px 12px 9px;
  overflow-y: auto;
}
/* one height for every chip: a long name is shortened, and given whole on hover */
.lists > li {
  height: 26px;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
