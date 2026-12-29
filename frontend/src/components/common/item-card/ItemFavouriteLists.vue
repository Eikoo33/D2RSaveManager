<script setup lang="ts">
import { computed } from 'vue'
import type { FavouriteList } from '../../../api'
import { favourites, listsOf } from '../../../favourites'
import { t, tCount } from '../../../i18n'
import { openFavourites } from '../../../store'
import BandCount from './BandCount.vue'

/**
 * Block of the favourite lists that hold an item read (`itemId`: `ItemRecord.id`), second block of its card
 * (`ItemCardColumn`): the header, with the number of lists, then one line per list, in the order of the lists, with its
 * number of items. A click on a name opens its list in the Favourites sub-tab of Transfer, among the lists of the item,
 * which is named there (`name`). Nothing is rendered while no list holds the item. The view that shows it follows the
 * favourites (`followFavourites()`).
 */
const props = defineProps<{ itemId: string; name: string }>()

const lists = computed(() => {
  const names = listsOf(props.itemId)
  return favourites.lists.filter((list) => names.includes(list.name))
})

const size = ({ entries }: FavouriteList) => tCount('count.items', entries.length, { n: entries.length })
</script>

<template>
  <section v-if="lists.length" class="card-block item-favourite-lists">
    <div class="card-band">
      <h4 class="title">{{ t('favourite.listsTitle') }}</h4>
      <BandCount :n="lists.length" :label="tCount('favourite.listCount', lists.length, { n: lists.length })" />
    </div>
    <ul class="lists">
      <li v-for="list in lists" :key="list.name" :title="list.name">
        <span class="star" aria-hidden="true">★</span>
        <button type="button" class="link" @click="openFavourites({ id: itemId, name }, list.name)">
          {{ list.name }}
        </button>
        <span class="size">{{ size(list) }}</span>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.title {
  margin: 0;
  font: inherit;
}
/* behind the same gold line as the copies (CopyList). Four whole lines at most, then they scroll */
.lists {
  max-height: 88px;
  margin: 8px 12px 9px;
  padding: 0 0 0 9px;
  overflow-y: auto;
  border-left: 2px solid var(--gold-deep);
  font-size: 13px;
  list-style: none;
}
/* one height for every line: a long name is shortened, and given whole on hover */
.lists > li {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 22px;
  white-space: nowrap;
}
.star {
  flex: none;
  font-size: 12px;
  color: var(--gold);
}
/* underlined at rest, like the owner of a copy, so that it reads as a link */
.link {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  text-decoration-color: var(--gold-deep);
  text-underline-offset: 3px;
}
.size {
  flex: none;
  margin-left: auto;
  font-size: 12.5px;
  color: var(--muted);
}
</style>
